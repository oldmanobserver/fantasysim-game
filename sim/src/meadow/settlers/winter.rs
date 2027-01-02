use super::*;
use crate::meadow::{seasons::climate, survey::scout};
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Winter {
    pub late_days: u32,
    pub rationed: u32,
    #[serde(default)]
    pub seed_eaten: u32,
    pub short_days: u32,
    pub abandoned: bool,
    #[serde(default)]
    pub rescues: u32,
    pub animals_lost: u32,
    unfed: u32,
    pub cold_nights: u32,
    #[serde(default)]
    hay_cut: u32,
}
impl Camp {
    pub fn calendar_day(&self) -> u32 {
        self.winter.late_days + 1 + self.hours / 24
    }
    pub fn food_days(&self) -> u32 {
        (self.home.dried + self.stores.food + self.cargo.food + self.cooked)
            / self.people.len().max(1) as u32
    }
    fn heating(city: &City, day: u32) -> u32 {
        match climate(day.into(), city.landscape_seed()) {
            ("Winter", "Hard frost", _) => 4,
            ("Winter", _, _) => 2,
            _ => 0,
        }
    }
    pub fn outlook(&self) -> String {
        let days = 270u32.saturating_sub((self.calendar_day() - 1) % 360);
        if self.winter.abandoned {
            return "Awaiting aid / need relief funds and open market nearby".into();
        }
        if self.winter.short_days > 0 {
            return format!(
                "Shortages {}/7 days / {}d food / {} fuel / {} beds short / {} without clothes",
                self.winter.short_days,
                self.food_days(),
                self.stores.fuel,
                (self.people.len() as u32).saturating_sub(self.cabins() * 3),
                self.people.values().filter(|p| !p.clothing).count()
            );
        }
        format!(
            "{}d food / {} to frost / {} seed ({} eaten) / {} hay / {} cold / {} rescues",
            self.food_days(),
            days,
            self.stores.seed,
            self.winter.seed_eaten,
            self.stores.fodder,
            self.winter.cold_nights,
            self.winter.rescues
        )
    }
    pub(super) fn prepare(&mut self, city: &City, day: u32, id: u64) -> Option<Duty> {
        if self.cooked < self.people.len() as u32 && self.stores.food == 0 && self.home.dried > 0 {
            let portions = self.home.dried.min(self.people.len() as u32 - self.cooked);
            self.home.dried -= portions;
            self.cooked += portions;
            return Some(Duty::Share);
        }
        // Only sacrifice spring planting after a missed meal when all
        // ordinary reserves, including family stocks, are exhausted.
        if self.hungry > 0
            && self.stores.food == 0
            && self.cargo.food == 0
            && self.cooked < self.people.len() as u32
            && self.stores.seed > 0
            && self.stores.fuel > 0
            && self.village.grain.values().all(|n| *n == 0)
        {
            let portions = self.stores.seed.min(self.people.len() as u32 - self.cooked);
            self.stores.seed -= portions;
            self.stores.fuel -= 1;
            self.cooked += portions;
            self.winter.seed_eaten = self.winter.seed_eaten.saturating_add(portions);
            return Some(Duty::Cook);
        }
        // When stores run out a worker may sacrifice the construction reserve.
        if self.stores.fuel < Self::heating(city, day) && self.stores.timber > 0 {
            self.stores.timber -= 1;
            self.stores.fuel += 4;
            return Some(Duty::SplitLogs);
        }
        if self.stores.cloth > 0 && !self.people[&id].clothing {
            self.stores.cloth -= 1;
            self.people.get_mut(&id).unwrap().clothing = true;
            return Some(Duty::Mend);
        }
        if self.hours < 22 {
            return None;
        }
        let stock = self.stores.horses + self.stores.livestock.div_ceil(4);
        let reserve = if (day - 1) % 360 >= 180 { 95 } else { 4 };
        if self.stores.fodder < stock * reserve
            && (day - 1) % 360 < 270
            && scout(city, self.site, self.site, day).is_some_and(|s| {
                s.pasture > 10 && self.winter.hay_cut.saturating_add(2) <= u32::from(s.pasture) * 2
            })
        {
            self.winter.hay_cut += 2;
            self.stores.fodder += 2;
            return Some(Duty::CutHay);
        }
        if self.stores.fuel < 10 && self.stores.timber > 5 && (day - 1) % 360 >= 220 {
            self.stores.timber -= 1;
            self.stores.fuel += 4;
            return Some(Duty::SplitLogs);
        }
        None
    }
    pub(super) fn finish_day(&mut self, city: &City, day: u32) {
        self.weather_barn(day);
        // A full cut takes a growing month to recover. Frost arrests growth.
        if (day - 1) % 360 < 270 {
            if let Some(s) = scout(city, self.site, self.site, day) {
                let capacity = u32::from(s.pasture) * 2;
                let elapsed = (day - 1) % 360;
                let regrowth = (elapsed + 1) * capacity / 30 - elapsed * capacity / 30;
                self.winter.hay_cut = self.winter.hay_cut.saturating_sub(regrowth);
            }
        }
        let stock = self.stores.horses + self.stores.livestock.div_ceil(4);
        if self.stores.fodder < stock {
            self.winter.unfed += 1;
            if self.winter.unfed >= 4 {
                if self.stores.livestock > 0 {
                    self.stores.livestock -= 1;
                } else {
                    self.stores.horses -= 1;
                }
                self.winter.animals_lost += 1;
                self.winter.unfed = 0;
            }
        } else {
            self.winter.unfed = 0;
        }
        self.stores.fodder = self.stores.fodder.saturating_sub(stock);
        let heat = Self::heating(city, day);
        let mut cold = false;
        if heat > 0 {
            cold = self.stores.fuel < heat
                || self.cabins() * 3 < self.people.len() as u32
                || self.people.values().any(|p| !p.clothing);
            self.stores.fuel = self.stores.fuel.saturating_sub(heat);
            self.winter.cold_nights += u32::from(cold);
        }
        if self.hungry > 0 || self.dry > 0 || cold {
            if self.hungry > 0 {
                self.winter.rationed += 1;
            }
            self.winter.short_days += 1;
            if self.winter.short_days >= 7 {
                self.winter.abandoned = true;
                for p in self.people.values_mut() {
                    p.duty = Duty::AwaitRescue;
                }
            }
        } else {
            self.winter.short_days = 0;
        }
    }
}
#[test]
fn exhausted_meadow_rests_through_frost() {
    let (city, mut c) = tests::camp(Scenario::Homesteaders);
    c.hours = 24;
    c.stores.fodder = 0;
    c.stores.horses = 1;
    c.stores.cloth = 0;
    c.stores.food = 15;
    let id = *c.people.keys().next().unwrap();
    c.site = (0..crate::meadow::PLANE)
        .find(|&s| scout(&city, s, s, 1).is_some_and(|p| p.pasture >= 40))
        .unwrap();
    let cap = u32::from(scout(&city, c.site, c.site, 1).unwrap().pasture) * 2;
    assert!(cap > 20);
    c.winter.hay_cut = cap;
    assert_ne!(c.prepare(&city, 1, id), Some(Duty::CutHay));
    c.finish_day(&city, 271);
    assert_eq!(c.winter.hay_cut, cap);
    for day in 1..=30 {
        c.finish_day(&city, day);
    }
    c.stores.horses = 1;
    assert_eq!(c.prepare(&city, 32, id), Some(Duty::CutHay));
    assert_eq!(c.stores.fodder, 2);
}
#[test]
fn winter_emergency_sacrifices_one_real_log() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.timber = 1;
    c.stores.fuel = 0;
    c.stores.food = 20;
    c.winter.short_days = 2;
    assert!(c.outlook().contains("2/7"));
    assert_eq!(c.prepare(&city, 271, 1), Some(Duty::SplitLogs));
    assert_eq!((c.stores.timber, c.stores.fuel), (0, 4));
    c.stores.fuel = 0;
    assert_ne!(c.prepare(&city, 271, 1), Some(Duty::SplitLogs));
}
#[test]
fn spring_and_failed_late_landing() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    for _ in 0..(360 * 24) {
        c.advance_hour(&city);
    }
    assert!(!c.winter.abandoned, "{}", c.outlook());
    assert!(c.stores.seed > 0 && c.cabins() == 2);
    let (_, mut late) = tests::camp(Scenario::Refugees);
    late.winter.late_days = 275;
    late.stores.seed = 0;
    late.cargo.seed = 0;
    late.cargo.cloth = 0;
    for _ in 0..(9 * 24) {
        late.advance_hour(&city);
    }
    assert!(late.winter.abandoned && late.winter.cold_nights >= 7);
    assert_eq!(late.people.len(), 6);
}

#[test]
fn seed_grain_is_last_resort_and_reduces_planting() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.cargo = Stores::default();
    c.stores.seed = 8;
    c.stores.fuel = 1;
    assert_eq!(c.prepare(&city, 271, 1), None);
    c.hungry = 6;
    c.village.grain.insert(1, 2);
    assert_eq!(c.prepare(&city, 271, 1), None);
    c.village.grain.clear();
    assert_eq!(c.prepare(&city, 271, 1), Some(Duty::Cook));
    assert_eq!((c.cooked, c.stores.fuel, c.winter.seed_eaten), (6, 0, 6));
    let mut restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    restored.stores.food = 20;
    restored.home.beams = 24;
    restored.home.fenced = true;
    assert_eq!(restored.build(&city, 361, 1), Some(Duty::Sow));
    assert_eq!(restored.home.planted + restored.stores.seed, 2);
}

impl Camp {
    /// Conservative winter endurance. Do not count packed stock, unsplit
    /// logs, seed or living animals as immediately usable provisions.
    pub fn winter_days(&self) -> (Option<u32>, Option<u32>, Option<u32>) {
        let mouths = self.people.len() as u32;
        let herd = self.stores.horses + self.stores.livestock.div_ceil(4);
        (
            (self.stores.food + self.cooked + self.home.dried).checked_div(mouths),
            (mouths > 0).then_some(self.stores.fuel / 4),
            self.stores.fodder.checked_div(herd),
        )
    }
}
