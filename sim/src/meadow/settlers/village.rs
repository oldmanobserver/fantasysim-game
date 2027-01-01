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
}
impl Camp {
    pub fn trade_summary(&self) -> String {
        let v = &self.village;
        format!(
            "{} orders / {} grain paid / {} horse loans / {}",
            v.orders,
            v.wages,
            v.loans,
            if v.bench { "workbench" } else { "home craft" }
        )
    }
    pub(super) fn crop_shares(&mut self, grain: u32) {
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
        if self.stores.timber < 2 || v.barn_beams >= 8 && day < v.last_order + 45 {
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
            return Some(Duty::FitBench);
        }
        if self.stores.horses > 0 && self.tethered && v.loan.is_none() {
            self.stores.horses -= 1;
            v.loan = Some(id);
            v.loans += 1;
        }
        self.stores.timber -= 2;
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
