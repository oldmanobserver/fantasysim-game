//! Regional ledger. One shipment represents a small fleet on a navigable
//! underground river. Its manifest locks the signed revision at departure.
//! The outlying mining polity can fail even when Alder Vale thrives.
use serde::{Deserialize, Serialize};

const YEAR: u64 = 360;
const TERM: u64 = YEAR * 20;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Treaty {
    pub day: u64,
    pub signers: [u64; 2],
    pub aid: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Governor {
    pub day: u64,
    pub town: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Era {
    pub years: u64,
    pub estimated_population: u64,
    pub flooded: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Voyage {
    departed: u64,
    due: u64,
    revision: usize,
    crates: u64,
    shallow: bool,
}

/// One unit of flow is a day's discharge through the shallow reach.
/// Rain and groundwater enter upstream, then storage, irrigation and outflow.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct River {
    pub setting: Option<i8>,
    pub store: u64,
    pub snow: u64,
    pub inflow: u64,
    pub flow: u64,
    pub irrigation: u64,
    received: u64,
    consumed: u64,
    discharged: u64,
}
impl River {
    fn advance(&mut self, (season, weather, _): (&str, &str, u64)) {
        let input = match weather {
            "Drought" => 5,
            "Heavy rain" | "Storm" => 13,
            "Snow" | "Hard frost" => 10,
            _ => 9,
        };
        self.received += input;
        let frozen = u64::from(season == "Winter") * 2;
        let melt = if season == "Spring" {
            self.snow.min(3)
        } else {
            0
        };
        self.snow = self.snow + frozen - melt;
        self.inflow = input - frozen + melt;
        let setting = self.setting.unwrap_or(0);
        let capture = if setting > 0 {
            (setting as u64).min(60 - self.store).min(self.inflow - 1)
        } else {
            0
        };
        let release = if setting < 0 { self.store.min(4) } else { 0 };
        self.store = self.store + capture - release;
        let water = self.inflow + release - capture;
        self.irrigation = (water - 1).min(3);
        self.flow = water - self.irrigation;
        self.consumed += self.irrigation;
        self.discharged += self.flow;
    }
    fn valid(&self, days: u64) -> bool {
        matches!(self.setting, None | Some(-4 | 0 | 1 | 5))
            && (self.setting.is_some() || self.store == 0)
            && self.store <= 60
            && self.snow <= 180
            && (5..=16).contains(&self.inflow)
            && (1..=17).contains(&self.flow)
            && self.irrigation <= 3
            && self.consumed <= days.saturating_mul(3)
            && self.discharged >= days
            && self.received <= days.saturating_mul(13)
            && u128::from(self.received)
                == u128::from(self.discharged)
                    + u128::from(self.consumed)
                    + u128::from(self.store + self.snow)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Realms {
    pub river: River,
    pub eras: Vec<Era>,
    pub founded: Option<u64>,
    pub governors: Vec<Governor>,
    pub treaties: Vec<Treaty>,
    office: [u64; 2],
    pub ruin: Option<u64>,
    pub successor: Option<u64>,
    pub visit: Option<u64>,
    pub reclaimed: Option<u64>,
    pub mine_population: u64,
    pub haven_population: u64,
    ore: u64,
    pub border: u64,
    pub delivered: u64,
    pub relief: u64,
    fleet: Option<Voyage>,
    // The same keel carries every Haven cargo. Keep its four latest landfalls.
    arrivals: std::collections::VecDeque<Voyage>,
}

impl Realms {
    /// One era per step. Once the region is settled estimates are immutable.
    pub fn generate(&mut self, seed: u64) -> bool {
        if self.founded.is_some() || self.eras.len() >= 6 {
            return false;
        }
        let n = self.eras.len() as u64;
        let roll = seed
            .wrapping_add(n)
            .wrapping_mul(0x9e3779b97f4a7c15)
            .rotate_left(9);
        let flooded = roll % 5 == 1;
        let before = self.eras.last().map_or(48, |e| e.estimated_population);
        let estimated_population = if flooded {
            before / 2 + 8
        } else {
            before + roll % 41 + 2
        };
        self.eras.push(Era {
            years: 20 + (roll >> 16) % 80,
            estimated_population,
            flooded,
        });
        true
    }

    fn install(&mut self, day: u64, town: usize) {
        self.governors.push(Governor { day, town });
        self.office[town] = self.governors.len() as u64;
    }

    pub fn appoint(&mut self, day: u64) -> bool {
        if !self.active(day) || self.governors[self.office[0] as usize - 1].day >= day {
            return false;
        }
        self.install(day, 0);
        true
    }

    fn active(&self, day: u64) -> bool {
        self.founded.is_some_and(|d| d <= day)
    }

    pub fn negotiate(&mut self, day: u64) -> bool {
        if !self.active(day) || self.treaties.last().is_some_and(|t| t.day >= day) {
            return false;
        }
        let aid = self.treaties.last().is_some_and(|t| !t.aid);
        self.treaties.push(Treaty {
            day,
            signers: self.office,
            aid,
        });
        true
    }

    pub fn reclaim(&mut self, day: u64) -> bool {
        if self.reclaimed.is_some() || !self.visit.is_some_and(|d| d <= day) {
            return false;
        }
        self.reclaimed = Some(day);
        self.border = 5;
        true
    }

    pub fn day(&mut self, day: u64, seed: u64, population: usize) {
        if self.founded.is_none() {
            if population == 0 {
                return;
            }
            self.founded = Some(day);
            self.haven_population = self.eras.last().map_or(64, |e| e.estimated_population);
            self.ore = 2 + seed % 4;
            self.mine_population = self.ore * 16;
            self.border = 4;
            self.install(day, 0);
            self.install(day, 1);
            self.negotiate(day);
        }
        let age = day - self.founded.unwrap();
        self.river
            .advance(super::seasons::climate(day, seed as u32));
        if let Some(ship) = &mut self.fleet {
            // Wait on the same reach without changing cargo or pact.
            if ship.crates > 4 && self.river.flow < 5 {
                ship.due += 1;
            }
        }
        for town in 0..2 {
            if day - self.governors[self.office[town] as usize - 1].day >= TERM {
                self.install(day, town);
            }
        }
        if self.fleet.as_ref().is_some_and(|f| f.due == day) {
            let ship = self.fleet.take().unwrap();
            let aid = self.treaties[ship.revision].aid;
            let gift = if aid { ship.crates / 2 } else { 0 };
            if self.arrivals.len() == 4 {
                self.arrivals.pop_front();
            }
            self.arrivals.push_back(ship.clone());
            self.relief += gift;
            self.delivered += ship.crates - gift;
            self.haven_population = (self.haven_population + gift).min(600);
        }
        if age.is_multiple_of(30) && population > 0 && self.fleet.is_none() {
            // The shallow summer channel limits the load at departure, not
            // the agreed split. Existing cargo survives a change in weather.
            let shallow = self.river.flow < 5;
            self.fleet = Some(Voyage {
                shallow,
                departed: day,
                due: day + 12,
                revision: self.treaties.len() - 1,
                crates: 2 + (population as u64 / 10).min(if shallow { 2 } else { 8 }),
            });
        }
        // A dry diversion can push a farm family away from Haven.
        if self.river.irrigation < 3 && age.is_multiple_of(5) && self.haven_population > 24 {
            self.haven_population -= 1;
        }
        if age > 0 && age.is_multiple_of(YEAR) {
            // Exhausted shafts send displaced households downriver to Haven.
            if self.ore > 0 {
                self.ore -= 1;
                self.mine_population -= 16;
                self.haven_population = (self.haven_population + 16).min(600);
                if self.ore == 0 {
                    self.ruin = Some(day);
                    self.border = 2;
                }
            } else if self.successor.is_none() {
                self.haven_population -= 12;
                self.mine_population = 12;
                self.successor = Some(day);
                self.border = 3;
            } else if self.reclaimed.is_some() && self.mine_population < 180 {
                let settlers = if self.treaties.last().unwrap().aid {
                    4
                } else {
                    1
                };
                self.mine_population += settlers;
            }
        }
        if self.successor.is_some_and(|d| day - d == 30) {
            self.visit = Some(day);
        }
        if self.visit.is_some_and(|d| day - d == YEAR) {
            self.reclaim(day);
        }
    }

    pub fn waiting(&self) -> bool {
        self.fleet
            .as_ref()
            .is_some_and(|s| s.crates > 4 && self.river.flow < 5)
    }
    pub fn sailing(&self, day: u64) -> Option<(u64, u64, bool)> {
        self.fleet
            .as_ref()
            .map(|v| (v.due.saturating_sub(day), v.crates, v.shallow))
    }
    pub fn landfalls(&self) -> impl Iterator<Item = (u64, u64, u64, bool)> + '_ {
        self.arrivals.iter().rev().map(|v| {
            let aid = if self.treaties[v.revision].aid {
                v.crates / 2
            } else {
                0
            };
            (v.due, v.crates - aid, aid, v.shallow)
        })
    }
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![self.eras.last().map_or_else(
            || "Prehistory: none".to_string(),
            |e| {
                format!(
                    "Era {} {} {}y ~{} Haven",
                    self.eras.len(),
                    if e.flooded { "flood" } else { "growth" },
                    e.years,
                    e.estimated_population
                )
            },
        )];
        let Some(first) = self.treaties.first() else {
            out.push("Awaiting first households".to_string());
            return out;
        };
        let terms = self.treaties.last().unwrap();
        out.push(format!(
            "Haven {} | {} {}",
            self.haven_population,
            if self.successor.is_some() {
                "New Tor"
            } else {
                "Tor"
            },
            self.mine_population
        ));
        out.push(format!(
            "Gov #{} | 20y | Border {}",
            self.office[0], self.border
        ));
        out.push(format!(
            "First pact #{} + #{}",
            first.signers[0], first.signers[1]
        ));
        out.push(format!(
            "Pact {} | {}",
            self.treaties.len(),
            if terms.aid {
                "Half to relief"
            } else {
                "All to trade"
            }
        ));
        out.push(format!("Trade {} | Aid {}", self.delivered, self.relief));
        out.push(self.fleet.as_ref().map_or_else(
            || "Fleet docked".into(),
            |f| {
                format!(
                    "{} crates due Day {} pact {}",
                    f.crates,
                    f.due,
                    f.revision + 1
                )
            },
        ));
        out.push(if let Some(d) = self.reclaimed {
            format!("Tor castle reclaimed Day {d}")
        } else if let Some(d) = self.visit {
            format!("Heirs visited ruins Day {d}")
        } else if let Some(d) = self.successor {
            format!("New Tor founded Day {d}")
        } else if let Some(d) = self.ruin {
            format!("Ore exhausted | Tor fell Day {d}")
        } else {
            format!("Tor ore: {} years left", self.ore)
        });
        out
    }

    pub fn valid(&self, day: u64) -> bool {
        if self.eras.len() > 6
            || self.eras.iter().any(|e| {
                !(20..100).contains(&e.years) || !(8..=300).contains(&e.estimated_population)
            })
        {
            return false;
        }
        let Some(start) = self.founded else {
            return *self
                == Self {
                    eras: self.eras.clone(),
                    ..Default::default()
                };
        };
        if start > day
            || start == 0
            || !self.river.valid(day - start + 1)
            || self.ore > 5
            || self.mine_population < self.ore * 16
            || (self.successor.is_none() && self.haven_population < 12)
            || self.mine_population > 183
            || !(8..=600).contains(&self.haven_population)
            || self.treaties.first().map(|t| t.day) != Some(start)
            || self.governors.len() < 2
            || self.office.contains(&0)
            || self.delivered > day.saturating_add(1)
            || self.relief > self.delivered
        {
            return false;
        }
        let mut office = [0; 2];
        let mut prev = start;
        for (i, g) in self.governors.iter().enumerate() {
            if g.town > 1 || g.day < prev || g.day > day {
                return false;
            }
            prev = g.day;
            office[g.town] = i as u64 + 1;
        }
        if self.office != office {
            return false;
        }
        for (i, t) in self.treaties.iter().enumerate() {
            if t.day > day || (i > 0 && t.day <= self.treaties[i - 1].day) || t.aid != (i % 2 == 1)
            {
                return false;
            }
            for (town, &id) in t.signers.iter().enumerate() {
                if id == 0 || id > self.governors.len() as u64 {
                    return false;
                }
                let g = &self.governors[id as usize - 1];
                if g.day > t.day || g.town != town {
                    return false;
                }
            }
        }
        if self.arrivals.len() > 4 {
            return false;
        }
        let mut last = None;
        let (mut sold, mut given) = (0, 0);
        for v in &self.arrivals {
            let Some(pact) = self.treaties.get(v.revision) else {
                return false;
            };
            if !(2..=if v.shallow { 4 } else { 10 }).contains(&v.crates)
                || v.due > day
                || v.departed < pact.day
                || !(v.departed - start).is_multiple_of(30)
                || v.due.saturating_sub(v.departed) < 12
                || last.is_some_and(|prev| v.departed < prev)
            {
                return false;
            }
            last = Some(v.due);
            let gift = if pact.aid { v.crates / 2 } else { 0 };
            sold += v.crates - gift;
            given += gift;
        }
        if sold > self.delivered || given > self.relief {
            return false;
        }
        if let Some(f) = &self.fleet {
            if !(2..=if f.shallow { 4 } else { 10 }).contains(&f.crates)
                || f.revision >= self.treaties.len()
                || f.departed < self.treaties[f.revision].day
                || f.departed > day
                || !(f.departed - start).is_multiple_of(30)
                || f.due.saturating_sub(f.departed) < 12
                || last.is_some_and(|prev| f.departed < prev)
                || f.due <= day
                || f.due - day > 12
            {
                return false;
            }
        }
        if self.ruin.is_some() != (self.ore == 0) {
            return false;
        }
        let mut prior = Some(start);
        for next in [self.ruin, self.successor, self.visit, self.reclaimed] {
            if next.is_some_and(|d| d > day || prior.is_none_or(|p| p > d)) {
                return false;
            }
            prior = next;
        }
        self.border
            == if self.reclaimed.is_some() {
                5
            } else if self.successor.is_some() {
                3
            } else if self.ruin.is_some() {
                2
            } else {
                4
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifests_keep_the_signed_revision() {
        let mut r = Realms::default();
        r.day(1, 7, 40);
        let founders = r.treaties[0].signers;
        r.day(2, 7, 40);
        assert!(r.appoint(2));
        assert!(r.negotiate(2));
        assert_ne!(founders, r.treaties[1].signers);
        for day in 3..=13 {
            r.day(day, 7, 40);
        }
        assert_eq!((r.delivered, r.relief), (6, 0));
        for day in 14..=43 {
            r.day(day, 7, 40);
        }
        assert_eq!((r.delivered, r.relief), (9, 3));
        assert!(r.valid(43));
        r.treaties[1].signers[0] = 0;
        assert!(!r.valid(43));
    }

    #[test]
    fn haven_survives_the_mine_and_pacts_survive_the_office() {
        let mut r = Realms::default();
        for _ in 0..6 {
            assert!(r.generate(19));
        }
        assert!(!r.generate(19));
        r.day(1, 19, 0);
        assert!(r.valid(1));
        r.day(2, 19, 5);
        assert_eq!(r.haven_population, r.eras[5].estimated_population);
        assert!(!r.generate(19));
        let founders = r.treaties[0].clone();
        for day in 3..=360001 {
            r.day(day, 19, 5);
            if r.ruin == Some(day) {
                assert_eq!(r.mine_population, 0);
                assert!(r.haven_population > 0);
            }
            if r.visit == Some(day) {
                assert!(r.reclaim(day));
                assert!(!r.reclaim(day));
            }
            if day % YEAR == 0 {
                assert!(r.valid(day));
            }
        }
        assert_eq!(r.treaties[0], founders);
        assert_ne!(r.office, founders.signers);
        assert!(r.reclaimed.is_some());
        assert!(r.valid(360001));
        assert!(!r.valid(3));
    }
}

#[test]
fn drought_limits_new_cargo() {
    let mut r = Realms::default();
    let seed = (0..200)
        .find(|&n| super::seasons::climate(91, n).1 == "Drought")
        .unwrap();
    for day in 1..=91 {
        r.day(day, u64::from(seed), 100);
    }
    assert_eq!(r.sailing(91), Some((12, 4, true)));
    for day in 92..=103 {
        r.day(day, u64::from(seed), 100);
    }
    let (_, sold, aid, shallow) = r.landfalls().next().unwrap();
    assert!(shallow && sold + aid == 4);
}
