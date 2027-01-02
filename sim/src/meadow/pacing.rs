//! Settlement growth, with explicit sources and destinations.
#[cfg(test)]
mod baseline;
mod village;
use super::*;
use std::collections::BTreeSet;
pub(super) use village::Round;

#[derive(Debug, PartialEq, Eq)]
pub struct Register {
    pub housed: BTreeSet<u64>,
    pub camping: BTreeSet<u64>,
    pub waiting: BTreeSet<u64>,
    pub births: u64,
    pub deaths: u64,
    pub recruits: u64,
}
impl Register {
    pub fn present(&self) -> BTreeSet<u64> {
        self.housed
            .iter()
            .chain(&self.camping)
            .chain(&self.waiting)
            .copied()
            .collect()
    }
    pub fn changes_since(&self, old: &Self) -> (Vec<u64>, Vec<u64>) {
        let before = old.present();
        let after = self.present();
        (
            after.difference(&before).copied().collect(),
            before.difference(&after).copied().collect(),
        )
    }
}
impl City {
    pub fn register(&self) -> Register {
        let [births, deaths, recruits] = self.demographics();
        Register {
            waiting: self.world.society.waiting_people().collect(),
            housed: self.world.economy.residents.keys().copied().collect(),
            camping: self
                .world
                .camp
                .iter()
                .flat_map(|c| c.people.keys().copied())
                .collect(),
            births,
            deaths,
            recruits,
        }
    }
}
#[test]
fn relocation_is_not_migration() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut party =
        settlers::Camp::assemble(settlers::Scenario::Homesteaders, &mut c, 5380, 1, 2, false)
            .unwrap();
    for _ in 0..24 {
        party.advance_hour(&c);
    }
    c.world.camp = Some(party);
    let before = c.register();
    c.edit(5747, 5762, Road);
    c.edit_zone(
        5871,
        6120,
        Homes,
        ZoneRule {
            mask: 1,
            mode: 2,
            ..Default::default()
        },
    );
    for _ in 0..10 {
        c.step();
    }
    let after = c.register();
    assert!(after.camping.is_empty());
    assert_eq!(after.housed.len(), 6);
    assert_eq!(after.changes_since(&before), (vec![], vec![]));
    let bytes = c.encode().unwrap();
    c.restore(&bytes).unwrap();
    assert_eq!(c.register(), after);
}
mod frontier;
pub use frontier::Origin;
impl City {
    /// Counts of minors in housing, school demand in housing and minors at camp.
    pub fn children_by_origin(&self) -> BTreeMap<u8, [u32; 3]> {
        let mut result = BTreeMap::new();
        for (&id, r) in &self.world.economy.residents {
            if self.resident_age(id, r.ancestry) < lives::span(r.ancestry).grown {
                let row = result.entry(r.ancestry).or_insert([0; 3]);
                row[0] += 1;
                row[1] += u32::from(self.requires_school(id, r.ancestry));
            }
        }
        for c in self
            .world
            .camp
            .iter()
            .flat_map(|c| c.people.values())
            .filter(|p| !p.adult())
        {
            result.entry(c.ancestry).or_insert([0; 3])[2] += 1;
        }
        result
    }
}
#[test]
fn count_children() {
    for roots in 1..=u8::MAX {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.world.camp = Some(
            settlers::Camp::assemble(
                settlers::Scenario::Homesteaders,
                &mut c,
                5380,
                roots,
                2,
                false,
            )
            .unwrap(),
        );
        assert_eq!(c.children_by_origin()[&roots], [0, 0, 2]);
    }
}

mod shelter;
pub use shelter::HousingPressure;
#[cfg(test)]
mod matrix;
