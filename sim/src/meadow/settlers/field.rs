use super::*;
use crate::meadow::{adjacent, river_tile, survey::scout};
use std::collections::{BTreeSet, VecDeque};

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    taken: BTreeMap<Id, [u32; 4]>,
    #[serde(default)]
    brush: BTreeMap<Id, u32>,
    #[serde(default)]
    pub(super) surveyed: BTreeSet<Id>,
    #[serde(default)]
    last_scout_day: u32,
    #[serde(default)]
    pub routes: BTreeMap<u64, Vec<Id>>,
    pub gear: bool,
    pub spoiled: u32,
    pub journeys: u32,
    pub last: Option<Id>,
    pub harvested: u32,
}
impl Camp {
    // Quantities in the same units and order as gathering, after local depletion.
    fn yields_at(&self, site: Id, s: &crate::meadow::survey::Survey) -> [u32; 4] {
        let wood = if self.stores.tools == 0 {
            s.timber / 25
        } else {
            s.timber / 5
        };
        let used = self.field.taken.get(&site).copied().unwrap_or_default();
        let caps = [s.forage / 3, s.fish / 3, s.game / 4, wood];
        std::array::from_fn(|k| u32::from(caps[k]).saturating_sub(used[k]))
    }
    pub fn harvest_estimate(&self, city: &City, site: Id) -> Option<[u32; 4]> {
        if !self.knows_land(site) || river_tile(site) || city.world.lots.contains_key(&site) {
            return None;
        }
        self.return_minutes(city, site)?;
        let survey = scout(city, self.site, site, self.calendar_day())?;
        if survey.slope > 55 || survey.minutes > 25 {
            return None;
        }
        let mut yields = self.yields_at(site, &survey);
        if !self.field.gear {
            yields[1] = 0;
        }
        if self.stores.tools == 0 {
            yields[2] = 0;
        }
        Some(yields)
    }
    pub fn knows_land(&self, site: Id) -> bool {
        self.site == site || self.field.surveyed.contains(&site)
    }
    /// Walking time only through revealed, still passable land. Re-evaluate
    /// after construction so a scout's old estimate cannot promise access.
    pub fn return_minutes(&self, city: &City, dest: Id) -> Option<u16> {
        let mut seen = BTreeSet::from([self.site]);
        let mut queue = VecDeque::from([(self.site, 0u32)]);
        while let Some((site, seconds)) = queue.pop_front() {
            if site == dest {
                return u16::try_from((seconds * 2).div_ceil(60)).ok();
            }
            for next in adjacent(site) {
                if !self.knows_land(next)
                    || city.world.lots.contains_key(&next)
                    || !seen.insert(next)
                {
                    continue;
                }
                let Some(s) = scout(city, self.site, next, self.calendar_day()) else {
                    continue;
                };
                if s.slope <= 55 {
                    queue.push_back((next, seconds + 4 + u32::from(s.slope) / 5));
                }
            }
        }
        None
    }
    pub(super) fn light_fire(&mut self, city: &City, id: u64, day: u32) -> Option<Duty> {
        if self.stores.fuel >= 4 {
            return None;
        }
        if self.stores.timber > 0 {
            self.stores.timber -= 1;
            self.stores.fuel += 4;
            return Some(Duty::SplitLogs);
        }
        // Fallen branches and dry grasses regrow much faster than trees.
        // Charge the trip against an accessible patch, even on the first night.
        for site in std::iter::once(self.site).chain(adjacent(self.site)) {
            if city.world.lots.contains_key(&site) {
                continue;
            }
            let Some(s) = scout(city, self.site, site, day) else {
                continue;
            };
            if s.slope > 55 {
                continue;
            }
            let cap = u32::from(s.timber) / 4 + u32::from(s.forage) / 3;
            let used = self.field.brush.get(&site).copied().unwrap_or_default();
            let load = cap.saturating_sub(used).min(2);
            if load > 0 {
                self.field.brush.insert(site, used + load);
                self.stores.fuel += load;
                if site != self.site {
                    self.record_trip(id, site, &BTreeMap::from([(site, self.site)]));
                }
                return Some(Duty::Fuel);
            }
        }
        None
    }
    pub(super) fn gather(&mut self, city: &City, id: u64, day: u32) -> Duty {
        let worker = &self.people[&id];
        let wood = self.stores.timber < 24 && self.stores.food >= 12;
        let exploring = !wood && self.stores.food >= 30;
        if exploring && self.field.last_scout_day == day {
            return Duty::Rest;
        }
        if !self.field.gear && self.stores.cloth > 0 && self.stores.tools > 0 {
            self.stores.cloth -= 1;
            self.field.gear = true;
            return Duty::MakeNet;
        }
        if exploring {
            self.field.last_scout_day = day;
        }
        let mut queue = VecDeque::from([(self.site, 0)]);
        let mut seen = BTreeSet::from([self.site]);
        let mut previous = BTreeMap::new();
        while let Some((site, depth)) = queue.pop_front() {
            if city.world.lots.contains_key(&site) || river_tile(site) {
                continue;
            }
            let Some(s) = scout(city, self.site, site, day) else {
                continue;
            };
            if s.slope > 55 || s.minutes > 25 {
                continue;
            }
            if depth < 12 {
                for next in adjacent(site) {
                    if next < PLANE && seen.insert(next) {
                        previous.insert(next, site);
                        queue.push_back((next, depth + 1));
                    }
                }
            }
            if exploring {
                if self.knows_land(site) {
                    continue;
                }
                self.record_trip(id, site, &previous);
                return Duty::Survey;
            }
            // Windfall on the forest floor is accessible without an axe.
            // Standing timber must wait for a cutting tool.
            let cap = self.yields_at(site, &s);
            let preference = worker.tradition.food_order();
            let kind = if wood {
                3
            } else {
                let Some(k)=preference.into_iter().find(|&k|match k{
                    1=>self.field.gear,2=>self.stores.tools>0,_=>true,
                }&&cap[k]>0) else{continue};
                k
            };
            let remaining = cap[kind];
            if remaining == 0 {
                continue;
            }
            let skill = worker.skill;
            self.record_trip(id, site, &previous);
            let roll =
                (self.hours as u64 * 43 + u64::from(city.world.seed) + id * 7 + u64::from(site))
                    % 100;
            let skilled = matches!(
                (kind, skill),
                (3, Skill::Carpentry) | (0..=2, Skill::Foraging)
            );
            if roll < if skilled { 5 } else { 15 } {
                if roll == 0 {
                    self.people.get_mut(&id).unwrap().injured_until = self.hours + 12;
                }
                return Duty::Search;
            }
            let load = if wood {
                if self.stores.tools > 0 {
                    3
                } else {
                    1
                }
            } else {
                4
            };
            let carried = remaining.min(
                (load + u32::from(skilled))
                    .saturating_sub(u32::from(s.minutes) / 8)
                    .max(1),
            );
            self.field.taken.entry(site).or_default()[kind] += carried;
            if wood {
                self.stores.timber += carried;
            } else {
                self.stores.food += carried;
                self.field.harvested += carried;
            }
            return [
                Duty::Gather,
                Duty::Fish,
                if self.field.gear {
                    Duty::Trap
                } else {
                    Duty::Hunt
                },
                Duty::Timber,
            ][kind];
        }
        Duty::Search
    }
    pub(super) fn record_trip(&mut self, id: u64, site: Id, previous: &BTreeMap<Id, Id>) {
        let mut path = vec![site];
        let mut at = site;
        while let Some(&next) = previous.get(&at) {
            path.push(next);
            at = next;
        }
        path.reverse();
        self.field.surveyed.extend(path.iter().copied());
        self.field.routes.insert(id, path);
        self.field.last = Some(site);
        self.field.journeys += 1;
    }
    pub(super) fn age_stores(&mut self) {
        if self.hours > 24 {
            let loss = self.stores.food / if self.village.barn_beams >= 8 { 28 } else { 14 };
            self.field.spoiled += loss;
            self.stores.food -= loss;
            // Dry goods still age. Unprotected stock (including legacy saves)
            // spoils six times faster. Carry fractions through a save.
            let dry = self.home.dried;
            let outside = dry.saturating_sub(self.rack_capacity());
            let exposure = dry + 5 * outside + u32::from(self.home.dry_loss);
            let lost = (exposure / 180).min(dry);
            self.home.dry_loss = (exposure % 180) as u16;
            self.home.dried -= lost;
            self.field.spoiled += lost;
        }
        if (self.hours / 24).is_multiple_of(7) {
            for used in self.field.brush.values_mut() {
                *used = used.saturating_sub(2);
            }
        }
        let elapsed = self.hours / 24;
        let growing = (self.calendar_day() - 1) % 360 < 270;
        for taken in self.field.taken.values_mut() {
            // Plants regrow during the growing season. Fish and game
            // repopulate more slowly. Coppiced timber takes several years.
            for (i, interval) in [7, 14, 28, 1080].into_iter().enumerate() {
                if elapsed > 0 && elapsed.is_multiple_of(interval) && (i != 0 || growing) {
                    taken[i] = taken[i].saturating_sub(1);
                }
            }
        }
    }
}
#[test]
fn harvest_estimate_respects_gear_knowledge_and_depletion() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.tools = 0;
    let site = c.site;
    let available = c.harvest_estimate(&city, site).unwrap();
    assert_eq!(&available[1..3], &[0, 0]);
    assert!(c.harvest_estimate(&city, site + 1).is_none());
    c.field.taken.insert(site, available);
    assert_eq!(c.harvest_estimate(&city, site), Some([0; 4]));
}
#[test]
fn scouting_uses_a_worker_and_an_accessible_route() {
    let (mut city, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.timber = 24;
    c.stores.food = 30;
    let before = c.stores;
    let parcel = adjacent(c.site).next().unwrap();
    assert!(!c.knows_land(parcel));
    for i in adjacent(c.site) {
        city.world.lots.insert(
            i,
            crate::meadow::Lot {
                kind: crate::meadow::Use::Homes,
                progress: 6,
            },
        );
    }
    assert_eq!(c.gather(&city, 1, 1), Duty::Search);
    assert!(!c.knows_land(parcel));
    city.world.lots.remove(&parcel);
    assert_eq!(c.gather(&city, 1, 2), Duty::Survey);
    assert_eq!(c.gather(&city, 2, 2), Duty::Rest);
    assert_eq!(c.stores, before);
    assert_eq!(c.field.routes[&1], [c.site, parcel]);
    let restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert!(restored.knows_land(parcel));
    assert!(restored.return_minutes(&city, parcel).unwrap() > 0);
    city.world.lots.insert(
        parcel,
        crate::meadow::Lot {
            kind: crate::meadow::Use::Homes,
            progress: 6,
        },
    );
    assert_eq!(restored.return_minutes(&city, parcel), None);
    city.world.lots.remove(&parcel);
    assert!(restored.return_minutes(&city, parcel).is_some());
}
#[test]
fn fuel_needs_real_brush_or_logs() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    for site in std::iter::once(c.site).chain(adjacent(c.site)) {
        c.field.brush.insert(site, 100);
    }
    assert_eq!(c.light_fire(&city, 1, 1), None);
    assert_eq!(c.stores.fuel, 0);
    c.stores.timber = 1;
    assert_eq!(c.light_fire(&city, 1, 1), Some(Duty::SplitLogs));
    assert_eq!((c.stores.fuel, c.stores.timber), (4, 0));
    c.hours = 24 * 7;
    c.age_stores();
    assert_eq!(c.field.brush[&c.site], 98);
    let reloaded: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert_eq!(reloaded, c);
}
#[test]
fn field_access() {
    let (mut city, mut c) = tests::camp(Scenario::Wilderness);
    for _ in 0..168 {
        c.advance_hour(&city);
    }
    c.stores.food = 0;
    c.field.taken.insert(c.site, [100; 4]);
    c.gather(&city, 1, 8);
    let path = &c.field.routes[&1];
    assert!(
        path.len() > 1
            && path[0] == c.site
            && path
                .windows(2)
                .all(|ab| adjacent(ab[0]).any(|i| i == ab[1]))
    );
    assert!(c.field.harvested > 0 && c.field.taken.len() > 1);
    assert!(c.field.gear && c.field.spoiled > 0);
    c.stores.food = 0;
    for id in adjacent(c.site) {
        city.world.lots.insert(
            id,
            crate::meadow::Lot {
                kind: crate::meadow::Use::Homes,
                progress: 6,
            },
        );
    }
    c.field.taken.insert(c.site, [100; 4]);
    assert_eq!(c.gather(&city, 1, 8), Duty::Search);
    assert_eq!(c.stores.food, 0);
}

#[test]
fn regeneration_has_distinct_intervals_and_stops_for_frozen_plants() {
    let (_, mut c) = tests::camp(Scenario::Wilderness);
    c.field.taken.insert(c.site, [4; 4]);
    c.hours = 7 * 24;
    c.age_stores();
    assert_eq!(c.field.taken[&c.site], [3, 4, 4, 4]);
    c.winter.late_days = 270;
    c.hours = 28 * 24;
    c.age_stores();
    assert_eq!(c.field.taken[&c.site], [3, 3, 3, 4]);
    let mut restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    restored.hours = 1080 * 24;
    restored.age_stores();
    assert_eq!(restored.field.taken[&c.site][3], 3);
}

impl Camp {
    /// A builder can pick up windfalls or fell timber on a reachable patch.
    /// Debit the same patches as the subsistence gatherers.
    pub(in crate::meadow) fn cut_for_works(&mut self, city: &City, origin: Id) -> u32 {
        let origin = origin % PLANE;
        let mut seen = BTreeSet::from([origin]);
        let mut q = VecDeque::from([(origin, 0u16)]);
        while let Some((site, distance)) = q.pop_front() {
            let road = city
                .world
                .lots
                .get(&site)
                .is_some_and(|l| l.kind.road() && l.built());
            let Some(land) = scout(city, origin, site, self.calendar_day()) else {
                continue;
            };
            if distance > 0 && !road && (city.world.lots.contains_key(&site) || land.slope > 55) {
                continue;
            }
            if !city.world.lots.contains_key(&site) && land.slope <= 55 {
                let load = self.yields_at(site, &land)[3]
                    .min(Self::carry_wood(distance, self.stores.tools > 0));
                if load > 0 {
                    self.field.taken.entry(site).or_default()[3] += load;
                    self.stores.timber += load;
                    self.field.last = Some(site);
                    self.field.surveyed.insert(site);
                    return load;
                }
            }
            if distance < 12 {
                for n in adjacent(site).filter(|n| seen.insert(*n)) {
                    q.push_back((n, distance + 1));
                }
            }
        }
        0
    }
}

impl Camp {
    /// One round trip from the front door. Share depletion with the camp.
    pub(in crate::meadow) fn forage_home(&mut self, city: &City, origin: Id, need: u32) -> u32 {
        if need == 0 || origin >= PLANE {
            return 0;
        }
        let mut seen = BTreeSet::from([origin]);
        let mut q = VecDeque::from([(origin, 0u16)]);
        let day = self.calendar_day();
        while let Some((site, d)) = q.pop_front() {
            let Some(s) = scout(city, origin, site, day) else {
                continue;
            };
            if d > 0
                && (s.slope > 55
                    || river_tile(site)
                    || city
                        .world
                        .lots
                        .get(&site)
                        .is_some_and(|l| !l.kind.road() || !l.built()))
            {
                continue;
            }
            if !city.world.lots.contains_key(&site) && s.minutes <= 25 {
                let yields = self.yields_at(site, &s);
                for (k, ok) in [
                    (0, (day - 1) % 360 < 270),
                    (1, self.field.gear),
                    (2, self.stores.tools > 0),
                ] {
                    if ok && yields[k] > 0 {
                        let n = yields[k]
                            .min(need)
                            .min(4u32.saturating_sub(u32::from(d) / 3).max(1));
                        self.field.taken.entry(site).or_default()[k] += n;
                        self.field.harvested += n;
                        self.field.surveyed.insert(site);
                        return n;
                    }
                }
            }
            if d < 6 {
                for n in adjacent(site).filter(|n| seen.insert(*n)) {
                    q.push_back((n, d + 1));
                }
            }
        }
        0
    }
}

impl Camp {
    // Five units of standing timber yield one construction bundle.
    pub(in crate::meadow) fn standing_wood(&self, site: Id, potential: u8) -> u8 {
        let taken = self.field.taken.get(&site).map_or(0, |v| v[3]);
        potential.saturating_sub(taken.saturating_mul(5).min(255) as u8)
    }
    fn carry_wood(distance: u16, tools: bool) -> u32 {
        if tools {
            match distance {
                0..=4 => 3,
                5..=8 => 2,
                _ => 1,
            }
        } else {
            1
        }
    }
}
#[test]
fn phase397_felling_before_occupation_reduces_the_next_cut() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut camp = Camp::new(Scenario::Homesteaders, &mut city, 4500, 1).unwrap();
    camp.field.taken.entry(4500).or_default()[3] = 3;
    assert_eq!(camp.standing_wood(4500, 18), 3);
    assert_eq!(camp.standing_wood(4500, 14), 0);
    assert_eq!(camp.standing_wood(4501, 18), 18);
    assert!(Camp::carry_wood(10, true) < Camp::carry_wood(1, true));
}
