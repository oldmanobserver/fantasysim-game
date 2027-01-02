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
        }
        for &id in self.world.plots.keys() {
            let l = self.world.lots[&id];
            if l.kind != Homes {
                continue;
            }
            if l.built() {
                r.overcrowded_beds += self.family(id).0.saturating_sub(self.household_room(id));
            } else if l.progress > 0 && self.district(id).is_some() {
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
