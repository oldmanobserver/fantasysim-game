//! Private surveys never displace a use or bridge a disconnected road.
use super::*;
impl City {
    pub(super) fn estate_land(&self, i: Id) -> bool {
        i < PLANE
            && self.root(i) == i
            && !self.world.lots.contains_key(&i)
            && !self.world.crises.recovery.sites.contains_key(&i)
            && self.can_zone(i, Homes)
            && self.vertical_clear(i)
            && self.zone_rule(i) == ZoneRule::default()
    }
    /// Search connected street edges. Prefer plots with room for later wings.
    pub fn estate_site(&self, home: Id, width: u8) -> Option<(Id, Plot)> {
        if home >= PLANE || !(3..=5).contains(&width) || self.zone_rule(home).mode != 0 {
            return None;
        }
        let net = self.district(home)?;
        let mut best = None;
        for (&front, l) in self.world.lots.range(..PLANE) {
            if !l.kind.road() || self.network[front as usize] != net {
                continue;
            }
            for id in adjacent(front).filter(|&i| self.estate_land(i)) {
                for reverse in [false, true] {
                    for size in (width..=5).rev() {
                        let plot = Plot {
                            front,
                            width: size,
                            depth: size,
                            reverse,
                        };
                        let cells = plot.cells(id);
                        if !cells.is_empty() && cells.into_iter().all(|i| self.estate_land(i)) {
                            let dist = (id % SIDE).abs_diff(home % SIDE)
                                + (id / SIDE).abs_diff(home / SIDE);
                            let rank = (5 - size, dist, id);
                            if best.is_none_or(|(r, _, _)| rank < r) {
                                best = Some((
                                    rank,
                                    id,
                                    Plot {
                                        width,
                                        depth: width,
                                        ..plot
                                    },
                                ));
                            }
                            break;
                        }
                    }
                }
            }
        }
        best.map(|(_, i, p)| (i, p))
    }
}
#[test]
fn survey_finds_unpainted_land_and_obeys_roads() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(0, 14, Road);
    c.edit(124, 124, Homes);
    for _ in 0..720 {
        c.step();
    }
    let (i, p) = c.estate_site(124, 5).unwrap();
    assert_eq!(p.cells(i).len(), 25);
    assert!(!p.cells(i).contains(&124));
    c.edit(i, i, Commerce);
    let (j, q) = c.estate_site(124, 5).unwrap();
    assert!(!q.cells(j).contains(&i));
    c.edit(1, 1, Erase);
    assert!(c.estate_site(124, 5).is_none());
}
