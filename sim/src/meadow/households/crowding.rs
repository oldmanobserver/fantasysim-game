//! A night of hospitality is free. Persistent shortages affect the household
//! and the adults taking the floor, even after a room has been furnished.
use super::*;

const BED_PRICE: i64 = 45;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Crowding {
    nights: u32,
    penalty: u32,
    covered: u32,
    #[serde(default)]
    last: Option<u64>,
}

impl Crowding {
    pub(super) fn fresh(&self, day: u64) -> bool {
        self.last != Some(day)
    }
    pub(super) fn review(&mut self, day: u64, short: u32, beds: u32, covered: u32) {
        if self.last == Some(day) {
            return;
        }
        self.last = Some(day);
        self.covered = covered;
        self.nights = if short == 0 {
            0
        } else {
            self.nights.saturating_add(1)
        };
        let severity = match self.nights {
            0..=3 => 0,
            4..=7 => 2,
            8..=14 => 5,
            15..=30 => 10,
            _ => 16,
        };
        let target = (severity + (severity * short * 2).div_ceil(beds.max(1))).min(45);
        self.penalty = target.max(self.penalty.saturating_sub(3));
    }
    pub(super) fn valid(&self, day: u64) -> bool {
        self.penalty <= 45
            && self.covered <= u32::from(u16::MAX)
            && self.last.is_none_or(|d| d <= day)
    }
    pub(super) fn penalty(&self) -> u32 {
        self.penalty
    }
}

impl City {
    /// Stable order shared by the bed meshes, route destinations and roster.
    pub fn sleeping_order(&self, home: Id) -> Vec<u64> {
        let mut ids: Vec<_> = self
            .world
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| (r.home == home).then_some(id))
            .collect();
        if ids.len() > self.room(home) as usize {
            ids.sort_by_key(|&id| {
                (
                    self.resident_stage(id) == "Adult",
                    self.family_summary(id).1 > 0,
                )
            });
        }
        ids
    }

    /// Consecutive unrelieved nights, household loss, joy and sheltered sleepers.
    pub fn crowding(&self, home: Id) -> (u32, u32, u32, u32) {
        self.world
            .society
            .needs
            .get(&home)
            .map_or((0, 0, 0, 0), |n| {
                let s = &n.crowding;
                (s.nights, s.penalty, n.joy, s.covered)
            })
    }
    pub fn sleep_report(&self, id: u64) -> (&'static str, u32) {
        let Some(person) = self.world.economy.residents.get(&id) else {
            return ("Away", 0);
        };
        let home = person.home;
        let index = self
            .sleeping_order(home)
            .iter()
            .position(|&i| i == id)
            .unwrap_or_default();
        self.sleep_report_at(id, index)
    }
    pub fn sleep_report_at(&self, id: u64, index: usize) -> (&'static str, u32) {
        let Some(person) = self.world.economy.residents.get(&id) else {
            return ("Away", 0);
        };
        let home = person.home;
        let (_, loss, joy, shelter) = self.crowding(home);
        let beds = self.room(home) as usize;
        if index < beds {
            return ("Bed", joy);
        }
        if index < beds + shelter as usize {
            return ("Shelter", joy);
        }
        let adult = self.resident_stage(id) == "Adult";
        let kin = self.family_links(id);
        let privacy = u32::from(adult && kin.is_empty());
        let expectations = u32::from(
            self.world
                .finance
                .households
                .get(&home)
                .is_some_and(|a| a.cash >= 1000),
        );
        let comfort = u32::from(self.world.cultures.joy(home) > 0);
        let extra = loss * (2 + u32::from(adult) + privacy + expectations - comfort) / 4;
        ("Mat", joy.saturating_sub(extra))
    }

    pub fn sleeping_plan(&self, home: Id) -> String {
        let (nights, loss, _, covered) = self.crowding(home);
        if self.family(home).0 <= self.room(home) {
            return if loss > 0 {
                "Recovering after crowding".into()
            } else if self.extra_beds(home) > 0 {
                format!("Added {} permanent bed(s)", self.extra_beds(home))
            } else {
                "Everyone has a bed".into()
            };
        }
        if nights == 0 && covered > 0 {
            return format!("Shelter covers {covered}");
        }
        if nights < 4 {
            return "Making room for family".into();
        }
        if !self.can_furnish(home) {
            return "Seeking a larger home".into();
        }
        let cash = self
            .world
            .finance
            .households
            .get(&home)
            .map_or(0, |a| a.cash);
        let goal = self.bed_budget(home);
        if cash < goal {
            format!("Saving for bed  {cash} / {goal}")
        } else {
            "Preparing a permanent bed".into()
        }
    }
    fn bed_budget(&self, home: Id) -> i64 {
        BED_PRICE + 30 + 6 * i64::from(self.family(home).0)
    }
    fn can_furnish(&self, home: Id) -> bool {
        let (_, spare) = self.sleeping_layout(home);
        self.extra_beds(home) < spare.div_ceil(2)
            && self.world.plots.get(&home).is_some_and(|p| p.width >= 2)
    }
    pub(super) fn adapt_bedding(&mut self, home: Id) {
        let nights = self.crowding(home).0;
        if nights < 7 || !nights.is_multiple_of(7) || !self.can_furnish(home) {
            return;
        }
        let goal = self.bed_budget(home);
        let f = &mut self.world.finance;
        if let Some(a) = f.households.get_mut(&home).filter(|a| a.cash >= goal) {
            a.cash -= BED_PRICE;
            f.outside += BED_PRICE;
            self.world.society.needs.entry(home).or_default().furnished += 1;
        }
    }
}

#[test]
fn grace_proportional_loss_and_recovery() {
    let mut mild = Crowding::default();
    let mut heavy = Crowding::default();
    for day in 1..=31 {
        mild.review(day, 1, 6, 0);
        heavy.review(day, 2, 3, 0);
        heavy.review(day, 2, 3, 0);
        assert_eq!(heavy.nights, day as u32);
        if day <= 3 {
            assert_eq!(heavy.penalty, 0);
        } else {
            assert!(heavy.penalty > mild.penalty);
        }
    }
    let peak = heavy.penalty;
    heavy.review(32, 0, 3, 2);
    assert_eq!((heavy.nights, heavy.penalty), (0, peak - 3));
    for day in 33..=50 {
        heavy.review(day, 0, 5, 0);
    }
    assert_eq!(heavy.penalty, 0);
}
