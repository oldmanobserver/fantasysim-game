//! A riverbank road touching the protected channel doubles as a landing.
//! At the district seam the river bends back to the next reach's head.
use super::*;
impl Rig {
    pub(super) fn can_enter(&self, c: &City, i: Id) -> bool {
        if !matches!(self.outing, passengers::Outing::Barge) {
            return self.accessible(c, i);
        }
        // Transfer needs an open landing connected to an actual market and a local hand.
        let afloat = river_tile(self.current().1);
        let wet = river_tile(i);
        if wet != afloat {
            let bank = if wet { self.current().1 } else { i };
            if !coaches::open(c, bank)
                || c.coachman(bank, &[]).is_none()
                || !c.world.economy.stock.keys().any(|&lot| {
                    c.world
                        .lots
                        .get(&lot)
                        .is_some_and(|l| l.kind == Commerce && l.built())
                        && c.door(lot).is_some_and(|d| {
                            c.freight_net[d as usize] == c.freight_net[bank as usize]
                        })
                })
            {
                return false;
            }
        }
        if wet {
            // Full barges cannot clear low water or a closed bridge span.
            (self.returning || c.weather() != "Drought")
                && (!c.world.lots.contains_key(&i) || coaches::open(c, i))
        } else {
            coaches::open(c, i)
        }
    }
}
fn center(row: Id) -> Id {
    let (x, _) = river_reach(f32::from(row) * 2. + 1. - f32::from(SIDE));
    row * SIDE + ((x + f32::from(SIDE) - 1.) * 0.5).round() as Id
}
pub(super) fn seam(a: Node, b: Node) -> bool {
    a.0 != b.0
        && ((a.1 == center(0) && b.1 == center(SIDE - 1))
            || (a.1 == center(SIDE - 1) && b.1 == center(0)))
}
fn landing(c: &City, door: Option<Id>) -> Option<(Id, Id)> {
    c.world.lots.range(..PLANE).find_map(|(&i, _)| {
        if river_tile(i)
            || !coaches::open(c, i)
            || door.is_some_and(|d| c.freight_net[d as usize] != c.freight_net[i as usize])
        {
            return None;
        }
        let wet = adjacent(i)
            .find(|&j| j / SIDE == i / SIDE && river_tile(j) && !c.world.lots.contains_key(&j))?;
        Some((i, wet))
    })
}
fn reach(road: &mut Vec<Node>, site: u16, mut at: Id, end: Id) {
    road.push((site, at));
    while at != end {
        let row = at / SIDE;
        let lane = if row == end / SIDE { end } else { center(row) };
        if at != lane {
            at = if at < lane { at + 1 } else { at - 1 };
        } else if row < end / SIDE {
            at += SIDE
        } else {
            at -= SIDE
        }
        road.push((site, at));
    }
}
impl City {
    pub fn regional_water_links(&self) -> Vec<(u16, u16)> {
        let Some(p) = &self.province else {
            return vec![];
        };
        let mut pairs = vec![];
        for &a in p.state.epochs.keys() {
            let b = a + p.state.size.side();
            if let Some(south) = self.regional_city(b) {
                if landing(south, None).is_some()
                    && landing(self.regional_city(a).unwrap(), None).is_some()
                {
                    pairs.push((a, b))
                }
            }
        }
        pairs
    }
    pub(super) fn river_route(&self, from: u16, to: u16) -> Option<Vec<Node>> {
        if from.abs_diff(to) != self.region_size()?.side() {
            return None;
        }
        let start = self.regional_city(from)?;
        let dest = self.regional_city(to)?;
        let a = start.door(terminal(start, true)?)?;
        let b = dest.door(terminal(dest, false)?)?;
        let (bank, wet) = landing(start, Some(a))?;
        let (bank2, wet2) = landing(dest, Some(b))?;
        let mut path = self.route((from, a), (from, bank))?;
        let row = if from < to { SIDE - 1 } else { 0 };
        reach(&mut path, from, wet, center(row));
        reach(&mut path, to, center(SIDE - 1 - row), wet2);
        path.extend(self.route((to, bank2), (to, b))?);
        Some(path)
    }
}
#[test]
fn water_freight_has_road_approaches_and_crosses_the_river_seam() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = c.district_number();
    let b = a + 5;
    for site in [a, b] {
        c.enter_district(site)?;
        let origin = tile(44, 46).unwrap();
        c.author(creator::Action::Village, origin, origin)?;
        let bank = (0..44)
            .rev()
            .take_while(|&x| !river_tile(tile(x, 46).unwrap()))
            .last()
            .unwrap();
        c.edit(tile(bank, 46).unwrap(), tile(43, 46).unwrap(), Road);
    }
    for _ in 0..150 {
        c.step();
    }
    assert_eq!(c.regional_water_links(), vec![(a, b)]);
    assert!(c.journey_path(a, b).is_none());
    let source = terminal(&c, true).unwrap();
    *c.world.economy.stock.get_mut(&source).unwrap() += 500;
    c.world.economy.produced += 500;
    let due = c.send_grain(a)?.due;
    c.restore(&c.encode()?)?;
    let mut approaching = c.rigs()[0].clone();
    approaching.wait = 0;
    approaching.index = approaching
        .road
        .windows(2)
        .position(|n| river_tile(n[0].1) && !river_tile(n[1].1))
        .unwrap();
    let (site, bank) = approaching.next();
    let mut dest = c.regional_city(site).unwrap().clone();
    assert!(approaching.can_enter(&dest, bank));
    dest.world.lots.remove(&bank);
    assert!(!approaching.can_enter(&dest, bank));
    let mut sailing = false;
    while c.region_tick() <= due {
        c.step();
        sailing |= c.rigs().iter().any(|r| r.label() == "Barge");
    }
    assert!(sailing);
    assert!(c.regional_city(a).unwrap().world.economy.realm_in >= 8);
    Ok(())
}
