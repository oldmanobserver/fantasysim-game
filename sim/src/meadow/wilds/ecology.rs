//! Displaced animals seek suitable dens without crossing buildings or water.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Migrant {
    pub at: Id,
    pub species: u8,
    pub remaining: u8,
}
impl Wilds {
    pub(super) fn disperse(&mut self, city: &City) {
        let distance = |a: Id, b: Id| (a % SIDE).abs_diff(b % SIDE) + (a / SIDE).abs_diff(b / SIDE);
        self.migrants.retain_mut(|animal| {
            let target = self
                .ruins
                .iter_mut()
                .filter(|r| {
                    r.found.is_none()
                        && r.beasts < 4
                        && r.kind() == Id::from(animal.species)
                        && city.ruins_clear(r.at)
                })
                .min_by_key(|r| distance(animal.at, r.at));
            let dest = target.as_ref().map(|r| r.at);
            let next = adjacent(animal.at)
                .filter(|&a| city.ruins_clear(a))
                .min_by_key(|&a| {
                    dest.map_or_else(
                        || {
                            a.wrapping_mul(109)
                                .wrapping_add(u16::from(animal.remaining) * 953)
                        },
                        |d| distance(a, d),
                    )
                });
            let Some(step) = next else {
                return false;
            };
            animal.at = step;
            if let Some(den) = target {
                if distance(step, den.at) <= 1 {
                    den.beasts += 1;
                    den.pressure = den.beasts * 2;
                    return false;
                }
            }
            animal.remaining -= 1;
            animal.remaining > 0
        });
    }
}
