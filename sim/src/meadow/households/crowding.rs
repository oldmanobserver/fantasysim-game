//! A night of hospitality is free. Persistent shortages affect the household
//! and the adults taking the floor, even after a room has been furnished.
use super::*;

const BED_PRICE: i64 = 45;
const ADAPT_AFTER: u32 = 7;
const RECOVERY_PER_NIGHT: u32 = 3;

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
        self.penalty = target.max(self.penalty.saturating_sub(RECOVERY_PER_NIGHT));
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
                let remaining = loss.div_ceil(RECOVERY_PER_NIGHT);
                format!(
                    "Recovering / {remaining} clear night{} left",
                    if remaining == 1 { "" } else { "s" }
                )
            } else if self.extra_beds(home) > 0 {
                if self.nursery_members(home).next().is_some() {
                    "Nursery fitted".into()
                } else if self.family(home).0 < self.room(home) {
                    "Guest bed available".into()
                } else {
                    format!("Added {} permanent bed(s)", self.extra_beds(home))
                }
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
            if self.bed_supplier(home).is_none() {
                format!("Waiting for a local bed / {BED_PRICE} crowns")
            } else {
                let wait = ADAPT_AFTER.saturating_sub(nights).max(1);
                format!(
                    "Bed review in {wait} night{} / {BED_PRICE} crowns",
                    if wait == 1 { "" } else { "s" }
                )
            }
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
    pub fn nursery_members(&self, home: Id) -> impl Iterator<Item = u64> + '_ {
        self.world
            .economy
            .residents
            .iter()
            .filter_map(move |(&key, r)| {
                (r.home == home && self.live_age(key).is_some_and(|age| age < 4 * lives::YEAR))
                    .then_some(key)
            })
    }
    // A prosperous family may convert one spare alcove before the next
    // arrival. The converted place cannot also hold a temporary mat.
    pub(super) fn prepare_annex(&mut self, home: Id) {
        if self.extra_beds(home) > 0
            || self.home_storeys(home) < 2
            || !self.can_furnish(home)
            || self.family(home).0 < self.room(home)
        {
            return;
        }
        let nursery = self.nursery_members(home).next().is_some();
        if nursery || self.home_storeys(home) >= 3 {
            self.furnish_bed(home, if nursery { 0 } else { BED_PRICE * 4 });
        }
    }
    pub(super) fn adapt_bedding(&mut self, home: Id) {
        let nights = self.crowding(home).0;
        // A blocked purchase is reconsidered at each nightly household review.
        // Check the current shortage again after moves, shelter and deliveries.
        let short = self.family(home).0.saturating_sub(self.room(home));
        if nights < ADAPT_AFTER || short <= self.crowding(home).3 || !self.can_furnish(home) {
            return;
        }
        self.furnish_bed(home, 0)
    }
    fn bed_supplier(&self, home: Id) -> Option<Id> {
        let district = self.freight_district(home)?;
        let p = &self.world.economy.production;
        p.lots
            .values()
            .filter(|lot| lot.good == economy::production::Good::Bed)
            .map(|lot| lot.place)
            .find(|&site| {
                self.freight_district(site) == Some(district)
                    && self.world.enterprises.open(site)
                    && self.staffed(site)
                    && p.available(site, economy::production::Good::Bed) > 0
                    && self
                        .world
                        .finance
                        .firms
                        .get(&site)
                        .is_some_and(|a| a.cash <= finance::LIMIT - BED_PRICE)
            })
    }
    fn furnish_bed(&mut self, home: Id, reserve: i64) {
        let Some(site) = self.bed_supplier(home) else {
            return;
        };
        let goal = self.bed_budget(home) + reserve;
        let f = &mut self.world.finance;
        if let Some(a) = f.households.get_mut(&home).filter(|a| a.cash >= goal) {
            if !self
                .world
                .economy
                .production
                .take_goods(site, economy::production::Good::Bed, 1)
            {
                return;
            }
            a.cash -= BED_PRICE;
            let seller = f.firms.get_mut(&site).unwrap();
            seller.cash += BED_PRICE;
            seller.sales += BED_PRICE;
            self.world.society.needs.entry(home).or_default().furnished += 1;
        }
    }
}

#[test]
fn urban_annex_respects_available_floor_and_savings() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let home = tile(43, 45).unwrap();
    let limit = c.household_limit(home);
    let before = c.sleeping_spaces(home);
    let cash = c.world.finance.households[&home].cash;
    let site = c.bed_supplier(home).ok_or("Missing supplier")?;
    let stock = c
        .world
        .economy
        .production
        .available(site, economy::production::Good::Bed);
    let balance = c.world.finance.firms[&site].cash;
    c.furnish_bed(home, cash.max(0));
    assert_eq!(c.sleeping_spaces(home), before);
    c.furnish_bed(home, 0);
    assert_eq!(c.sleeping_spaces(home), (before.0 + 1, before.1 - 1));
    assert_eq!(c.world.finance.households[&home].cash, cash - BED_PRICE);
    assert_eq!(c.household_limit(home), limit);
    assert_eq!(c.world.finance.firms[&site].cash, balance + BED_PRICE);
    assert_eq!(
        c.world
            .economy
            .production
            .available(site, economy::production::Good::Bed),
        stock - 1
    );
    c.restore(&c.encode()?)?;
    Ok(())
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

#[test]
fn house_walk_retries_a_missed_bed_and_restores_the_same_sleeper() -> Result<(), String> {
    let mut city = City::house_walk([36, 12, 16, 30, 24])?;
    let home = tile(61, 47).unwrap();
    let id = city
        .sleeping_order(home)
        .into_iter()
        .find(|&who| city.sleep_report(who).0 == "Mat")
        .ok_or("No displaced sleeper")?;
    let before = city.crowding(home);
    assert_eq!(before.0, 6);
    assert!(before.1 > 0);
    assert!(city.sleeping_plan(home).contains("1 night"));
    let funds = city.world.finance.households[&home].cash;
    let day = city.day();
    city.world.finance.households.get_mut(&home).unwrap().cash = 0;
    city.world.finance.outside += funds;
    for _ in 0..720 {
        city.step();
    }
    assert_eq!(city.crowding(home).0, 7);
    assert_eq!(city.sleep_report(id).0, "Mat");
    city.restore(&city.encode()?)?;
    city.world.finance.households.get_mut(&home).unwrap().cash += funds;
    city.world.finance.outside -= funds;
    let supplier = city.bed_supplier(home).ok_or("No local bed")?;
    let stock = city
        .world
        .economy
        .production
        .available(supplier, economy::production::Good::Bed);
    for _ in 0..720 {
        city.step();
    }
    assert_eq!(city.day(), day + 2);
    assert_eq!(city.sleep_report(id).0, "Bed");
    assert_eq!(city.extra_beds(home), 1);
    assert!(city.sleeping_plan(home).contains("Recovering"));
    assert_eq!(
        city.world
            .economy
            .production
            .available(supplier, economy::production::Good::Bed),
        stock - 1
    );
    let nights = city.crowding(home).1.div_ceil(RECOVERY_PER_NIGHT);
    city.restore(&city.encode()?)?;
    for _ in 0..nights * 720 {
        city.step();
    }
    assert_eq!(city.crowding(home).1, 0);
    assert_eq!(city.sleep_report(id), ("Bed", city.crowding(home).2));
    assert_eq!(city.extra_beds(home), 1);
    city.restore(&city.encode()?)
}
