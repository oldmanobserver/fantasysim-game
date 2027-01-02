//! A household needs one suitable address. Temporary lodging is counted separately.
use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HousingPressure {
    pub campers: usize,
    pub exposed: u32,
    pub displaced: usize,
    pub independent_districts: usize,
    pub pending: usize,
    pub overcrowded_beds: u32,
    pub outside_region: usize,
    pub traveling: usize,
}
impl HousingPressure {
    pub fn unplaced(self) -> usize {
        (self.displaced + self.campers).saturating_sub(self.pending)
    }
}
impl City {
    pub fn housing_pressure(&self) -> HousingPressure {
        let mut r = HousingPressure {
            displaced: self.world.society.waiting_families(),
            independent_districts: self.lease_demand().len(),
            traveling: self
                .world
                .settlement_source
                .as_ref()
                .map_or(0, Origin::incoming_people),
            outside_region: self
                .world
                .settlement_source
                .as_ref()
                .map_or(0, Origin::waiting),
            ..Default::default()
        };
        if let Some(c) = &self.world.camp {
            r.campers = c
                .people
                .values()
                .map(|p| p.family)
                .collect::<BTreeSet<_>>()
                .len();
            r.exposed = c.exposed();
            r.pending = self.planned_families(c).len();
            if c.people.is_empty() && r.displaced > 0 && self.displaced_site().is_some() {
                r.pending += 1;
            }
        }
        for &id in self.world.plots.keys() {
            let l = self.world.lots[&id];
            if l.kind != Homes {
                continue;
            }
            if l.built() {
                r.overcrowded_beds += self.family(id).0.saturating_sub(self.household_room(id));
            } else if l.progress > 0 && self.district(id).is_some() && self.world.camp.is_none() {
                r.pending += 1;
            }
        }
        r
    }
}
#[cfg(test)]
fn founding() -> City {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.family_plots = true;
    c.world.camp = Some(
        settlers::Camp::assemble(settlers::Scenario::Homesteaders, &mut c, 5380, 1, 2, false)
            .unwrap(),
    );
    c.begin_frontier(3).unwrap();
    c
}
#[test]
fn phase373_regional_interest_does_not_count_as_local_need() {
    let c = founding();
    let r = c.housing_pressure();
    assert_eq!(
        (r.campers, r.exposed, r.unplaced(), r.outside_region),
        (2, 6, 2, 3)
    );
    assert!(c.city_needs()[0].reason.contains("2"));
    assert_eq!(HousingPressure { pending: 2, ..r }.unplaced(), 0);
}

impl City {
    /// A plot must house every family member without emergency beds.
    pub(super) fn family_fits(
        &self,
        camp: &settlers::Camp,
        family: u64,
        id: Id,
        plot: Plot,
    ) -> bool {
        let rule = self.zone_rule(id);
        let mut count = 0;
        for p in camp.people.values().filter(|p| p.family == family) {
            if !rule.eligible(p.ancestry) {
                return false;
            }
            count += 1;
        }
        count > 0 && count <= plot.sleeping_bays(self.world.family_plots)
    }
    pub(super) fn families_at(camp: &settlers::Camp) -> BTreeSet<u64> {
        camp.people.values().map(|p| p.family).collect()
    }
    /// Give each unplaced family one feasible entrance before extending other streets.
    /// During work assignment the camp and projects are temporarily outside World.
    pub(in crate::meadow) fn founding_gates(
        &self,
        camp: &settlers::Camp,
        works: &works::Works,
        owners: &BTreeMap<Id, u64>,
    ) -> BTreeSet<Id> {
        let mut gates = BTreeSet::new();
        if self.world.settlement_source.is_none() || camp.people.is_empty() {
            return gates;
        }
        let mut waiting = Self::families_at(camp);
        for family in owners.values() {
            waiting.remove(family);
        }
        if waiting.is_empty() {
            return gates;
        }
        let mut roads = works
            .sites
            .iter()
            .filter_map(|(&id, p)| {
                if !p.kind.road() || p.paused || self.castle_blocked(id) {
                    return None;
                }
                let distance =
                    (camp.site % SIDE).abs_diff(id % SIDE) + (camp.site / SIDE).abs_diff(id / SIDE);
                Some((p.minutes == 0, distance, id))
            })
            .collect::<Vec<_>>();
        roads.sort_unstable();
        let mut reserved = BTreeSet::new();
        for (_, _, road) in roads {
            if waiting.is_empty() {
                break;
            }
            for root in adjacent(road) {
                if !self
                    .world
                    .lots
                    .get(&root)
                    .is_some_and(|l| l.kind == Homes && l.progress == 0)
                {
                    continue;
                }
                let Some(plot) = self.founding_plot(root, road) else {
                    continue;
                };
                let cells = plot.cells(root);
                if cells.iter().any(|id| reserved.contains(id)) {
                    continue;
                }
                if let Some(family) = waiting
                    .iter()
                    .copied()
                    .find(|&f| self.family_fits(camp, f, root, plot))
                {
                    gates.insert(road);
                    reserved.extend(cells);
                    waiting.remove(&family);
                    break;
                }
            }
        }
        gates
    }
    pub(in crate::meadow) fn planned_families(&self, camp: &settlers::Camp) -> BTreeMap<Id, u64> {
        let mut assignments = BTreeMap::new();
        let mut free = Self::families_at(camp);
        if free.is_empty() {
            return assignments;
        }
        // Preserve work already invested if another, lower-numbered plot opens.
        let mut plans: Vec<_> = self
            .world
            .plots
            .iter()
            .filter(|(id, _)| {
                let l = self.world.lots[id];
                l.kind == Homes && !l.built()
            })
            .collect();
        plans.sort_by_key(|(id, _)| std::cmp::Reverse(self.world.lots[id].progress));
        for (&id, &p) in plans {
            if free.is_empty() {
                break;
            }
            if self.district(id).is_none() {
                continue;
            }
            if let Some(family) = free
                .iter()
                .copied()
                .find(|&f| self.family_fits(camp, f, id, p))
            {
                free.remove(&family);
                assignments.insert(id, family);
            }
        }
        assignments
    }
}
#[test]
fn phase374_beds_and_zoning_must_fit_every_member() {
    let mut c = founding();
    let rule = ZoneRule {
        mode: 2,
        mask: 1,
        ..Default::default()
    };
    c.edit(5747, 5762, Road);
    c.edit_zone(5871, 6120, Homes, rule);
    let mut camp = c.world.camp.take().unwrap();
    let mut p = Plot {
        front: 5747,
        width: 1,
        depth: 1,
        reverse: false,
    };
    assert!(!c.family_fits(&camp, 1, 5871, p));
    p.depth = 2;
    assert!(c.family_fits(&camp, 1, 5871, p));
    camp.people.get_mut(&3).unwrap().ancestry = 2;
    assert!(!c.family_fits(&camp, 1, 5871, p));
}

#[test]
fn phase375_cottages_may_finish_in_reverse_order() {
    let mut c = founding();
    let mut camp = c.world.camp.take().unwrap();
    for _ in 0..24 {
        camp.advance_hour(&c);
    }
    let rule = ZoneRule::default();
    assert!(camp.move_reserved(3, rule, Some(9)).is_none());
    let (first, _) = camp.move_reserved(3, rule, Some(4)).unwrap();
    assert_eq!(first.iter().map(|p| p.0).collect::<Vec<_>>(), [4, 5, 6]);
    assert!(camp.move_reserved(3, rule, Some(4)).is_none());
    let (last, _) = camp.move_reserved(3, rule, Some(1)).unwrap();
    assert_eq!(last.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(camp.people.is_empty());
}

impl City {
    /// Offer empty, accessible dwellings before commissioning a replacement.
    /// Release one address at a time so the next tick sees the smaller queue.
    pub(super) fn displaced_site(&self) -> Option<Id> {
        self.world
            .plots
            .keys()
            .copied()
            .filter(|&id| {
                let l = self.world.lots[&id];
                l.kind == Homes
                    && !l.built()
                    && self.district(id).is_some()
                    && self
                        .world
                        .society
                        .displaced_fit(self.zone_rule(id), self.room(id))
            })
            .max_by_key(|&id| {
                (
                    self.world
                        .finance
                        .housing
                        .as_ref()
                        .is_some_and(|m| m.vacancy(id, self.world.ticks).is_some()),
                    self.world.lots[&id].progress,
                    self.appeal(id),
                )
            })
    }
}

#[test]
fn phase378_displaced_take_the_next_suitable_address() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(5747, 5762, Road);
    c.edit(5871, 6119, Homes);
    for _ in 0..10 {
        c.step();
    }
    let people = c.world.economy.residents.len();
    assert!(people > 0);
    c.edit(5871, 5871, Erase);
    assert!(c.world.society.awaiting());
    c.edit(5874, 6122, Homes);
    c.step();
    let site = c.displaced_site().unwrap();
    assert_eq!(site, 5874);
    for _ in 0..10 {
        c.step();
    }
    assert!(!c.world.society.awaiting());
    assert_eq!(c.world.economy.residents.len(), people);
    assert_eq!(c.displaced_site(), None);
}

impl City {
    pub fn home_proposal(&self, id: Id) -> Option<Vec<String>> {
        self.world.settlement_source.as_ref()?;
        let l = self.world.lots.get(&id)?;
        if l.kind != Homes || l.built() {
            return None;
        }
        let r = self.housing_pressure();
        let plot = self
            .world
            .plots
            .get(&id)
            .copied()
            .or_else(|| self.placement(id, Homes));
        let owner = self.world.camp.as_ref().and_then(|c| {
            let assignments = self.planned_families(c);
            let f = *assignments.get(&id)?;
            c.people.values().find(|p| p.family == f)
        });
        let title = if let Some(p) = owner {
            format!("{} / owner build", p.name)
        } else if self.displaced_site() == Some(id) {
            "Reserved for relocation".into()
        } else {
            "Unclaimed home zone".into()
        };
        let status = if self.district(id).is_none() {
            "Connect a road to this plot".into()
        } else if plot.is_none() {
            "Needs open frontage and depth".into()
        } else if r.unplaced() == 0 && owner.is_none() && self.displaced_site() != Some(id) {
            "No household waiting here".into()
        } else if l.progress == 5 && !self.can_settle(id, plot.unwrap(), true) {
            "Awaiting eligible move-in".into()
        } else {
            self.construction_status(id)
                .unwrap_or_else(|| "Reviewing access and family fit".into())
        };
        let beds = plot.map_or(0, |p| p.sleeping_bays(self.world.family_plots));
        let fees = if owner.is_some() {
            "Cooperative labor / no rent".into()
        } else if let Some(price) = self
            .world
            .finance
            .housing
            .as_ref()
            .and_then(|m| m.asking_rent())
        {
            format!("Town average rent  {price} crowns")
        } else {
            "No rental quote yet".into()
        };
        Some(vec![
            title,
            format!("{beds} beds / {} families waiting", r.unplaced()),
            fees,
            status,
        ])
    }
}
#[test]
fn phase379_proposal_explains_missing_access() {
    let mut c = founding();
    assert!(c.edit(5871, 6120, Homes) > 0);
    assert!(c
        .home_proposal(5871)
        .unwrap()
        .iter()
        .any(|s| s.contains("road")));
    assert!(c.home_proposal(5747).is_none());
}

#[test]
fn phase380_housing_only_is_not_an_immigration_source() -> Result<(), String> {
    for last in [44, 58] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.begin_frontier(0)?;
        city.start_residential_growth();
        assert_eq!(
            city.edit(tile(43, 46).unwrap(), tile(58, 46).unwrap(), Road),
            16
        );
        assert!(city.edit(tile(43, 47).unwrap(), tile(last, 49).unwrap(), Homes) > 0);
        city.step();
        let ids = city
            .world
            .camp
            .as_ref()
            .unwrap()
            .people
            .keys()
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 6);
        for tick in 2..=7 * 720 {
            city.step();
            if tick % 720 == 0 {
                let p = city.housing_pressure();
                assert!(p.pending <= p.campers);
                assert_eq!(p.displaced, 0);
                assert!(
                    city.world
                        .plots
                        .keys()
                        .filter(|id| city.world.lots[id].kind == Homes)
                        .count()
                        <= 2
                );
                let bytes = city.encode()?;
                city.restore(&bytes)?;
                assert_eq!(city.housing_pressure(), p);
            }
        }
        assert_eq!(city.total.households, 2);
        let [joined, returned] = city.world.society.haven_traffic;
        assert_eq!(u64::from(city.total.people) + returned, 6 + joined);
        assert_eq!(city.world.settlement_source.as_ref().unwrap().arrived, 0);
        assert!(ids
            .iter()
            .all(|id| city.world.economy.residents.contains_key(id)));
        assert_eq!(city.housing_pressure().campers, 0);
    }
    Ok(())
}
