use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Village {
    /// Grain outside the common pantry. Keyed by family.
    pub grain: BTreeMap<u64, u32>,
    pub barn_beams: u32,
    pub orders: u32,
    pub wages: u32,
    pub worker: Option<u64>,
    pub loan: Option<u64>,
    pub loans: u32,
    pub bench: bool,
    last_order: u32,
    #[serde(default)]
    repairs: u32,
}
impl Camp {
    pub fn trade_summary(&self) -> String {
        let v = &self.village;
        let stage = if self.winter.abandoned {
            "Stranded"
        } else if self.cabins() == 0 {
            "Camp"
        } else if v.bench && v.barn_beams > 0 && self.cabins() > 1 {
            "Hamlet"
        } else {
            "Homestead"
        };
        format!(
            "{stage} / {} orders / {} grain / {} loans / {} / barn {}/8",
            v.orders,
            v.wages,
            v.loans,
            if v.bench { "workbench" } else { "home craft" },
            v.barn_beams
        )
    }
    pub(super) fn crop_shares(&mut self, grain: u32) {
        // Faith communities agree at departure to pool their harvest.
        // This is a share of the actual crop, never a bonus ration.
        if self.scenario == Scenario::Religious {
            self.stores.food += grain;
            return;
        }
        if let Some(grower) = self.people.values().find(|p| p.skill == Skill::Gardening) {
            let share = grain / 4;
            *self.village.grain.entry(grower.family).or_default() += share;
            self.stores.food += grain - share;
        } else {
            self.stores.food += grain;
        }
    }
    pub(super) fn return_horse(&mut self) {
        if self.village.loan.take().is_some() {
            self.stores.horses += 1;
        }
    }
    pub(super) fn weather_barn(&mut self, day: u32) {
        let v = &mut self.village;
        // Two seasons without customers release the bench and reclaim
        // half of the four boards. Reopening still costs four boards.
        if v.bench && day.saturating_sub(v.last_order) >= 180 {
            v.bench = false;
            v.worker = None;
            self.stores.timber += 2;
        }
        // Missing planks reduce protection until the grower can fund a repair.
        if v.barn_beams > 0
            && day.saturating_sub(v.last_order) >= 45
            && (day - v.last_order).is_multiple_of(45)
        {
            v.barn_beams = v.barn_beams.saturating_sub(2);
        }
    }
    pub(super) fn commission(&mut self, id: u64, day: u32) -> Option<Duty> {
        let worker = &self.people[&id];
        if self.stores.food == 0 && self.cooked < self.people.len() as u32 {
            if let Some(stock) = self
                .village
                .grain
                .get_mut(&worker.family)
                .filter(|n| **n > 0)
            {
                let gift = (*stock).min(3);
                self.stores.food += gift;
                *stock -= gift;
                return Some(Duty::Share);
            }
        }
        if worker.skill != Skill::Carpentry || self.stores.food < 12 || self.stores.tools == 0 {
            return None;
        }
        let v = &mut self.village;
        let repair = v.orders >= 4;
        let boards = if repair && v.bench { 1 } else { 2 };
        if self.stores.timber < boards || v.barn_beams >= 8 {
            return None;
        }
        let (buyer, grain) = v
            .grain
            .iter_mut()
            .find(|(family, stock)| **family != worker.family && **stock > 0)?;
        if !self.people.values().any(|p| p.family == *buyer) {
            return None;
        }
        if v.orders >= 3 && !v.bench && self.stores.timber >= 4 {
            self.stores.timber -= 4;
            v.bench = true;
            v.last_order = day;
            return Some(Duty::FitBench);
        }
        if self.stores.horses > 0 && self.tethered && v.loan.is_none() {
            self.stores.horses -= 1;
            v.loan = Some(id);
            v.loans += 1;
        }
        self.stores.timber -= boards;
        if repair {
            v.repairs += 1;
        }
        v.barn_beams = (v.barn_beams + 2).min(8);
        v.last_order = day;
        v.worker = Some(id);
        v.orders += 1;
        *grain -= 1;
        *v.grain.entry(worker.family).or_default() += 1;
        v.wages += 1;
        Some(if v.orders > 4 {
            Duty::Repair
        } else {
            Duty::RaiseBarn
        })
    }
}
#[test]
fn damaged_barn_waits_for_a_paying_customer() {
    let (_, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.food = 18;
    c.stores.tools = 1;
    c.stores.timber = 1;
    c.village.orders = 4;
    c.village.wages = 4;
    c.village.barn_beams = 8;
    c.village.bench = true;
    c.weather_barn(45);
    assert_eq!(c.village.barn_beams, 6);
    assert_eq!(c.commission(2, 45), None);
    let mut c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    c.village.grain.insert(4, 1);
    assert_eq!(c.commission(2, 46), Some(Duty::Repair));
    assert_eq!(c.village.barn_beams, 8);
    assert_eq!(c.village.grain[&1], 1);
    assert_eq!(c.village.grain[&4], 0);
    assert_eq!(c.stores.timber, 0);
    assert_eq!(c.village.repairs, 1);
}
#[test]
fn recurring_work_and_no_demand() {
    let (city, mut c) = tests::camp(Scenario::Homesteaders);
    for _ in 0..(64 * 24) {
        c.advance_hour(&city);
    }
    assert!(
        c.village.bench && c.village.loans > 0,
        "{}",
        c.trade_summary()
    );
    assert_eq!(c.village.wages, c.village.orders);
    assert_eq!(c.village.barn_beams, 8);
    assert_eq!(c.stores.horses, 2);
    let mut withdrawn = c.clone();
    withdrawn.village.grain.clear();
    let timber = withdrawn.stores.timber;
    assert_eq!(withdrawn.commission(2, 170), None);
    assert_eq!(withdrawn.stores.timber, timber);
    let bytes = serde_json::to_vec(&c).unwrap();
    assert_eq!(c, serde_json::from_slice(&bytes).unwrap());
}

#[test]
fn harvest_obligations_only_divide_real_food() {
    for scenario in Scenario::ALL {
        let (_, mut c) = tests::camp(scenario);
        let before = c.cargo;
        c.crop_shares(0);
        assert_eq!(c.stores.food, 0);
        c.crop_shares(20);
        let held = c.village.grain.values().sum::<u32>();
        assert_eq!(c.stores.food + held, 20);
        assert_eq!(
            held,
            if scenario == Scenario::Religious {
                0
            } else {
                5
            }
        );
        assert_eq!(before, c.cargo);
        let restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(restored, c);
    }
}

#[test]
fn dormant_trade_salvages_once_then_needs_paying_customer() {
    let (_, mut c) = tests::camp(Scenario::Homesteaders);
    c.home.beams = 24;
    c.village.bench = true;
    c.village.orders = 4;
    c.village.wages = 4;
    c.village.barn_beams = 6;
    c.village.worker = Some(2);
    assert!(c.trade_summary().starts_with("Hamlet"));
    c.weather_barn(180);
    assert_eq!(c.stores.timber, 2);
    assert!(c.trade_summary().starts_with("Homestead"));
    let mut c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    c.weather_barn(181);
    assert_eq!(c.stores.timber, 2);
    c.stores.timber += 2;
    c.stores.tools = 1;
    c.stores.food = 18;
    assert_eq!(c.commission(2, 181), None);
    c.village.grain.insert(4, 1);
    assert_eq!(c.commission(2, 181), Some(Duty::FitBench));
    c.weather_barn(182);
    assert!(c.village.bench);
    assert_eq!(c.stores.timber, 0);
}
