use super::*;
use settlers::{Camp, Scenario, Settler};
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Origin {
    // Unversioned founding ledgers already had this representation.
    #[serde(default = "pacing_schema")]
    schema: u16,
    waiting: VecDeque<Household>,
    #[serde(default)]
    road: Option<(Household, Id, u32)>,
    pub arrived: u32,
}
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
struct Household {
    members: BTreeMap<u64, Settler>,
    meals: u32,
    water: u32,
    distance: u32,
}
impl Origin {
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
    pub(in crate::meadow) fn valid(&self, w: &World) -> bool {
        let mut ids = BTreeSet::new();
        self.schema == pacing_schema()
            && self.arrived.is_multiple_of(3)
            && self.arrived <= 360
            && self.waiting.len() + usize::from(self.road.is_some()) + self.arrived as usize / 3
                <= 120
            && self
                .road
                .as_ref()
                .is_none_or(|(h, i, t)| *i < PLANE && *t <= h.distance.saturating_mul(24))
            && self
                .waiting
                .iter()
                .chain(self.road.iter().map(|v| &v.0))
                .all(|h| {
                    let Some((&first, _)) = h.members.first_key_value() else {
                        return false;
                    };
                    h.members.len() == 3
                        && (1..=7).contains(&h.distance)
                        && h.meals <= 24
                        && h.water <= 24
                        && h.members.iter().enumerate().all(|(i, (&id, p))| {
                            first > 0
                                && id <= w.economy.next_id
                                && id < u64::MAX / 16
                                && id == first + i as u64
                                && p.family == first
                                && ids.insert(id)
                                && p.ancestry != 0
                                && p.age_days < u32::MAX / 2
                                && p.name.len() <= 48
                                && !w.economy.residents.contains_key(&id)
                                && !w.camp.as_ref().is_some_and(|c| {
                                    c.people.contains_key(&id) || c.home.moved.contains_key(&id)
                                })
                        })
                })
    }
}
impl City {
    /// One initial regional roster. Zero families selects an isolated settlement.
    pub fn begin_frontier(&mut self, families: u32) -> Result<(), String> {
        if self.world.settlement_source.is_some() || families > 120 || self.world.ticks != 0 {
            return Err("Choose the source once at founding".into());
        }
        let mut waiting = VecDeque::new();
        let mut next = self.world.economy.next_id;
        let mut source = City::new(self.world.seed, self.capacity);
        for n in 0..families {
            source.world.economy.next_id = 0;
            let kinds = if self.world.economy.all_peoples { 8 } else { 3 };
            let roots = 1u8 << ((n as usize + self.world.seed as usize) % kinds);
            let party = Camp::assemble(Scenario::Wilderness, &mut source, 5380, roots, 1, false)?;
            let first = next.checked_add(1).ok_or("No identity available")?;
            let mut members = BTreeMap::new();
            for mut p in party.people.into_values() {
                next = next.checked_add(1).ok_or("No identity available")?;
                p.family = first;
                let surname = [
                    "Brook", "Fern", "Moss", "Pine", "Oak", "Hill", "Dale", "Lake", "Vale", "Ford",
                    "Rose", "Elm",
                ][(n % 12) as usize];
                p.name = format!(
                    "{} {surname}",
                    p.name.split_whitespace().next().unwrap_or("Traveler")
                );
                members.insert(next, p);
            }
            waiting.push_back(Household {
                members,
                meals: 12,
                water: 12,
                distance: 1 + n % 3,
            });
        }
        self.world.economy.next_id = next;
        self.enable_works();
        self.world.settlement_source = Some(Origin {
            schema: pacing_schema(),
            waiting,
            road: None,
            arrived: 0,
        });
        Ok(())
    }
}
#[test]
fn finite_source() {
    for n in [0, 3, 120] {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.begin_frontier(n).unwrap();
        assert!(c.begin_frontier(1).is_err());
        assert_eq!(c.world.economy.next_id, 3 * u64::from(n));
        assert!(c.register().present().is_empty());
        let data = c.encode().unwrap();
        c.restore(&data).unwrap();
        assert_eq!(c.world.settlement_source.unwrap().waiting(), n as usize);
    }
}
impl City {
    fn invitation(&self, h: &Household, nearby: bool) -> Result<Id, &'static str> {
        if self.world.trade.closed {
            return Err("Trade route closed");
        }
        let c = self.world.camp.as_ref().ok_or("No receiving camp")?;
        if !c.people.is_empty() {
            return Err("Settle waiting families first");
        }
        let household = h.members.values().next().ok_or("Empty household")?;
        if self.total.people > 0 {
            if self.world.finance.arrears > 0 {
                return Err("Town in arrears");
            }
            // A staffed farm and a backlog of street work can support two
            // additional builders from the nearest household. Keep the same
            // fiscal, border and plot checks as a permanent job offer.
            let crew = nearby
                && h.distance == 1
                && self.total.staffed[0] > 0
                && self.world.works.as_ref().is_some_and(|w| {
                    w.sites
                        .iter()
                        .filter(|(id, p)| {
                            p.kind.road()
                                && !p.paused
                                && p.minutes < p.required
                                && !self.castle_blocked(**id)
                        })
                        .take(4)
                        .count()
                        == 4
                });
            // Neighbours bring provisions while they help connect the first street.
            if (self.world.economy.relief.missed > 0 || self.total.needs[0] > 0)
                && !(crew && h.meals >= 12 && h.water >= 12)
            {
                return Err(if self.world.economy.relief.missed > 0 {
                    "Residents missed meals"
                } else {
                    "More farm capacity needed for arrivals"
                });
            }
            let jobs = self.vacancies().values().copied().sum::<u32>() + 2 * u32::from(crew);
            let kin = self
                .world
                .origins
                .values()
                .any(|x| *x == household.ancestry);
            let services = self.total.staffed[3..].iter().filter(|n| **n > 0).count() as u32;
            let appeal = self.opportunity() / 10 + services + 2 * u32::from(kin) + jobs.min(4) * 2;
            if jobs == 0 && self.world.enterprises.hiring {
                return Err("No work offered");
            }
            if appeal < 3 + h.distance {
                return Err("Prospects do not cover travel");
            }
        }
        self.world
            .lots
            .iter()
            .find_map(|(&id, l)| {
                if l.kind != Homes
                    || l.progress != 0
                    || !self.zone_rule(id).eligible(household.ancestry)
                {
                    return None;
                }
                let p = self.placement(id, Homes)?;
                (p.sleeping_bays(self.world.family_plots) >= h.members.len() as u32)
                    .then_some(p.front)
            })
            .ok_or("No suitable roadside plot")
    }
    pub fn migration_outlook(&self) -> Result<Id, &'static str> {
        let origin = self
            .world
            .settlement_source
            .as_ref()
            .ok_or("No regional roster")?;
        let mut reason = "No families left at origin";
        for h in &origin.waiting {
            match self.invitation(h, self.founding_phase() && origin.arrived == 0) {
                Ok(front) => return Ok(front),
                Err(e) => reason = e,
            }
        }
        Err(reason)
    }
}
#[test]
fn invitation_needs_receiver() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.begin_frontier(1).unwrap();
    assert_eq!(c.migration_outlook(), Err("No receiving camp"));
    c.world.trade.closed = true;
    assert_eq!(c.migration_outlook(), Err("Trade route closed"));
}
impl Origin {
    pub fn traveling(&self) -> usize {
        self.road.as_ref().map_or(0, |v| v.0.members.len())
    }
}
impl City {
    pub(in crate::meadow) fn advance_arrivals(&mut self) {
        let opening = self.founding_phase()
            && self
                .world
                .settlement_source
                .as_ref()
                .is_some_and(|o| o.arrived == 0);
        let Some(mut o) = self.world.settlement_source.take() else {
            return;
        };
        if let Some((mut h, front, mut hours)) = o.road.take() {
            let clear = !self.world.trade.closed
                && self
                    .world
                    .lots
                    .get(&front)
                    .is_some_and(|l| l.kind.road() && l.built());
            if clear && hours > 0 {
                hours -= 1;
                if hours.is_multiple_of(24) {
                    h.meals = h.meals.saturating_sub(3);
                    h.water = h.water.saturating_sub(3);
                }
            }
            if let Some(c) = self
                .world
                .camp
                .as_mut()
                .filter(|c| clear && hours == 0 && c.people.is_empty())
            {
                c.people = h.members;
                c.stores.food += h.meals;
                c.stores.water += h.water;
                o.arrived += c.people.len() as u32;
            } else {
                o.road = Some((h, front, hours));
            }
        } else if opening || self.world.ticks.is_multiple_of(720) {
            let choice = o
                .waiting
                .iter()
                .enumerate()
                .find_map(|(i, h)| self.invitation(h, opening).ok().map(|front| (i, front)));
            if let Some((i, front)) = choice {
                let h = o.waiting.remove(i).unwrap();
                // The first willing neighbours travel from a nearby staging camp.
                let hours = h.distance * if opening { 2 } else { 24 };
                o.road = Some((h, front, hours));
            }
        }
        self.world.settlement_source = Some(o);
    }
}
#[test]
fn road_closure_preserves_people() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut camp = Camp::assemble(Scenario::Homesteaders, &mut c, 5380, 1, 2, false).unwrap();
    for _ in 0..24 {
        camp.advance_hour(&c);
    }
    c.world.camp = Some(camp);
    c.begin_frontier(1).unwrap();
    c.edit(5747, 5762, Road);
    for _ in 0..1440 {
        c.step();
        if c.world.lots[&5747].built() {
            break;
        }
    }
    assert!(c.world.lots[&5747].built());
    let o = c.world.settlement_source.as_mut().unwrap();
    o.road = Some((o.waiting.pop_front().unwrap(), 5747, 1));
    c.world.trade.closed = true;
    c.advance_arrivals();
    let data = c.encode().unwrap();
    c.restore(&data).unwrap();
    assert_eq!(c.world.settlement_source.as_ref().unwrap().traveling(), 3);
    c.world.trade.closed = false;
    c.advance_arrivals();
    assert_eq!(
        c.world
            .settlement_source
            .as_ref()
            .unwrap()
            .road
            .as_ref()
            .unwrap()
            .2,
        0
    );
    assert_eq!(c.register().camping.len(), 6);
}
impl City {
    pub fn start_frontier(&mut self) -> Result<(), String> {
        let count = match self.world.camp.as_ref().map(|c| c.scenario) {
            Some(Scenario::Wilderness | Scenario::Sponsored) => 0,
            _ => 120,
        };
        self.begin_frontier(count)
    }
    pub(in crate::meadow) fn receive_founders(&mut self) {
        if self.world.settlement_source.is_none()
            || self.world.camp.is_some()
            || !self.world.economy.residents.is_empty()
        {
            return;
        }
        let Some(site) = self
            .world
            .lots
            .iter()
            .filter(|(i, l)| **i < PLANE && l.kind.road())
            .flat_map(|(&i, _)| adjacent(i))
            .find(|i| !river_tile(*i) && !self.world.lots.contains_key(i))
        else {
            return;
        };
        let mut town = Self::new(self.world.seed, self.capacity);
        if let Ok(mut c) = Camp::assemble(Scenario::Homesteaders, &mut town, site, 1, 2, false) {
            let base = self.world.economy.next_id;
            c.people = std::mem::take(&mut c.people)
                .into_iter()
                .map(|(id, mut p)| {
                    p.family += base;
                    (id + base, p)
                })
                .collect();
            self.world.economy.next_id += 6;
            self.world.camp = Some(c);
        }
    }
    pub(in crate::meadow) fn can_settle(&self, id: Id, p: Plot, completion: bool) -> bool {
        if self.world.settlement_source.is_none() {
            return true;
        }
        let Some(c) = self.world.camp.as_ref() else {
            return false;
        };
        if c.people.is_empty() {
            if !self.world.society.awaiting() {
                return false;
            }
            if let Some(site) = self.displaced_site() {
                return completion && site == id;
            }
            return !completion
                && self
                    .world
                    .society
                    .displaced_fit(self.zone_rule(id), p.sleeping_bays(self.world.family_plots));
        }
        let reserved = self.planned_families(c);
        if completion {
            let Some(&f) = reserved.get(&id) else {
                return false;
            };
            return c.village.loan.is_none()
                && (c.people.values().any(|p| p.family != f) || c.cargo == Default::default());
        }
        Self::families_at(c).into_iter().any(|family| {
            !reserved.values().any(|&f| f == family) && self.family_fits(c, family, id, p)
        })
    }
}
#[test]
fn founding_sources() {
    for scenario in Scenario::ALL {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.world.camp = Some(Camp::assemble(scenario, &mut c, 5380, 1, 2, false).unwrap());
        c.start_frontier().unwrap();
        assert_eq!(
            c.world.settlement_source.as_ref().unwrap().waiting() == 0,
            scenario == Scenario::Wilderness
        );
        let bytes = c.encode().unwrap();
        c.restore(&bytes).unwrap();
    }
}
#[test]
fn first_street_control() {
    for wide in [false, true] {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.world.family_plots = true;
        c.start_residential_growth();
        c.start_frontier().unwrap();
        c.edit(5747, 5762, Road);
        c.edit(5871, if wide { 6134 } else { 6120 }, Homes);
        c.step();
        let party = c.register();
        assert_eq!(party.camping.len(), 6);
        for _ in 1..332 {
            c.step();
        }
        let after = c.register();
        println!(
            "wide={wide} housed={} camp={} pupils={}",
            after.housed.len(),
            after.camping.len(),
            c.total.pupils
        );
        assert_eq!(after.changes_since(&party), (vec![], vec![]));
        assert!(c.total.households <= 2);
        let data = c.encode().unwrap();
        c.restore(&data).unwrap();
        assert_eq!(after, c.register());
    }
}

impl Origin {
    pub fn incoming_people(&self) -> usize {
        self.road
            .as_ref()
            .map_or(0, |(party, _, _)| party.members.len())
    }
}

impl City {
    // A charter transfers a real party into a district with its own local clock.
    // Never allocate another starting party or copy the sponsor's applicants.
    pub(in crate::meadow) fn accept_sponsorship(&mut self) {
        self.enable_works();
        self.world.settlement_source = Some(Origin {
            schema: pacing_schema(),
            waiting: VecDeque::new(),
            road: None,
            arrived: 0,
        });
    }
}

impl City {
    /// Report elapsed travel and the actual obstacle rather than an ETA.
    pub fn arrival_timeline(&self) -> Option<String> {
        let origin = self.world.settlement_source.as_ref()?;
        if let Some((h, front, left)) = &origin.road {
            let lead = &h.members.values().next()?.name;
            let state = if self.world.trade.closed {
                "border closed"
            } else if self
                .world
                .lots
                .get(front)
                .is_none_or(|l| !l.built() || !l.kind.road())
            {
                "repair crossing"
            } else if *left == 0 {
                "waiting for camp"
            } else {
                "travelling"
            };
            return Some(format!("{lead} / {left} h left / {state}"));
        }
        let family = origin.waiting.front()?;
        let lead = &family.members.values().next()?.name;
        let state = match self.invitation(family, self.founding_phase() && origin.arrived == 0) {
            Ok(_) if self.founding_phase() && origin.arrived == 0 => "next hourly review",
            Ok(_) => "next daily review",
            Err(reason) => reason,
        };
        Some(format!(
            "{lead} / {state} / {} regional families",
            origin.waiting.len()
        ))
    }
}

fn pacing_schema() -> u16 {
    1
}
impl Origin {
    pub(in crate::meadow) fn supported(&self) -> bool {
        self.schema == pacing_schema()
    }
}
#[test]
fn phase433_migrate_and_refuse_without_mutation() -> Result<(), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.world.camp = Some(Camp::new(Scenario::Homesteaders, &mut city, 5380, 1)?);
    city.begin_frontier(2)?;
    let old = city.world.settlement_source.as_ref().unwrap();
    let mut unversioned = serde_json::to_value(old).unwrap();
    unversioned.as_object_mut().unwrap().remove("schema");
    let migrated: Origin = serde_json::from_value(unversioned).unwrap();
    assert_eq!(&migrated, old);
    let before = city.encode()?;
    let mut future = city.clone();
    future.world.settlement_source.as_mut().unwrap().schema = 2;
    assert!(city.restore(&future.encode()?).is_err());
    assert!(city.encode()? == before);
    let mut duplicate = migrated;
    duplicate.arrived = 360;
    assert!(!duplicate.valid(&city.world));
    let mut replay = city.clone();
    city.edit(5747, 5762, Road);
    for _ in 0..31 {
        city.step();
    }
    replay.restore(&city.encode()?)?;
    for _ in 0..12 {
        for _ in 0..12 {
            city.step();
        }
        for _ in 0..3 {
            for _ in 0..4 {
                replay.step();
            }
        }
    }
    assert_eq!(city.register(), replay.register());
    assert!(city.encode()? == replay.encode()?);
    Ok(())
}
