use super::*;
use crate::meadow::{adjacent, river_tile, survey::scout};
use std::collections::{BTreeSet, VecDeque};

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    taken: BTreeMap<Id, [u32; 4]>,
    #[serde(default)]
    pub routes: BTreeMap<u64, Vec<Id>>,
    pub gear: bool,
    pub spoiled: u32,
    pub journeys: u32,
    pub last: Option<Id>,
    pub harvested: u32,
}
impl Camp {
    pub(super) fn gather(&mut self, city: &City, id: u64, day: u32) -> Duty {
        let worker = &self.people[&id];
        let wood = self.stores.timber < 24 && self.stores.food >= 12;
        if !wood && self.stores.food >= 30 {
            return Duty::Rest;
        }
        if !self.field.gear && self.stores.cloth > 0 && self.stores.tools > 0 {
            self.stores.cloth -= 1;
            self.field.gear = true;
            return Duty::MakeNet;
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
            let cap = [s.forage / 3, s.fish / 3, s.game / 4, s.timber / 5];
            let used = self.field.taken.get(&site).copied().unwrap_or_default();
            let preference = worker.tradition.food_order();
            let kind = if wood {
                3
            } else {
                let Some(k)=preference.into_iter().find(|&k|match k{
                    1=>self.field.gear,2=>self.stores.tools>0,_=>true,
                }&&u32::from(cap[k])>used[k]) else{continue};
                k
            };
            let remaining = u32::from(cap[kind]).saturating_sub(used[kind]);
            if remaining == 0 {
                continue;
            }
            let mut path = vec![site];
            let mut at = site;
            while let Some(&next) = previous.get(&at) {
                path.push(next);
                at = next;
            }
            path.reverse();
            self.field.routes.insert(id, path);
            self.field.last = Some(site);
            self.field.journeys += 1;
            let roll =
                (self.hours as u64 * 43 + u64::from(city.world.seed) + id * 7 + u64::from(site))
                    % 100;
            let skilled = matches!(
                (kind, worker.skill),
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
    pub(super) fn age_stores(&mut self) {
        if self.hours > 24 {
            let loss = self.stores.food / if self.village.barn_beams >= 8 { 28 } else { 14 };
            self.field.spoiled += loss;
            self.stores.food -= loss;
        }
        if (self.hours / 24).is_multiple_of(7) {
            for taken in self.field.taken.values_mut() {
                for n in &mut taken[..3] {
                    *n = n.saturating_sub(1);
                }
            }
        }
    }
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
