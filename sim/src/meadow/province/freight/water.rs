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
    let mut ports = std::collections::BTreeSet::new();
    while c.region_tick() <= due + 120 && c.regional_city(a).unwrap().world.economy.realm_in == 0 {
        c.step();
        sailing |= c.rigs().iter().any(|r| r.label() == "Barge");
        let worker = c.dock_workers().next();
        if let Some((town, hand, _, _)) = worker {
            assert!(c.regional_city(town).unwrap().riding(hand));
            if ports.insert(town) {
                c.restore(&c.encode()?)?;
                assert_eq!(c.stable_duty(town, hand), Some("Working the landing"));
            }
        }
    }
    assert_eq!(ports.len(), 2);
    assert!(sailing);
    assert!(c.regional_city(a).unwrap().world.economy.realm_in >= 8);
    Ok(())
}

// One duty per transfer. Both IDs are local to their recorded town.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DockCall {
    home: u16,
    driver: u64,
    pub(super) town: u16,
    pub(super) hand: u64,
    bank: Id,
}

impl DockCall {
    pub(super) fn matches(&self, rig: &Rig) -> bool {
        rig.driver == Some(self.driver)
            && rig.road[0].0 == self.home
            && rig.bank() == Some((self.town, self.bank))
    }
}

impl Rig {
    pub(super) fn bank(&self) -> Option<Node> {
        if !matches!(self.outing, passengers::Outing::Barge) {
            return None;
        }
        let a = self.current();
        let b = self.next();
        match (river_tile(a.1), river_tile(b.1)) {
            (true, false) => Some(b),
            (false, true) => Some(a),
            _ => None,
        }
    }
}

impl City {
    pub(super) fn dock_workers(&self) -> impl Iterator<Item = (u16, u64, u16, Id)> + '_ {
        self.province
            .iter()
            .flat_map(|p| p.state.traffic.docks.iter())
            .filter_map(|d| {
                let at = self
                    .regional_city(d.town)?
                    .world
                    .economy
                    .residents
                    .get(&d.hand)?
                    .at;
                Some((d.town, d.hand, d.town, at))
            })
    }

    pub(super) fn dock_transfer(&mut self, rig: &Rig) -> bool {
        let Some((town, bank)) = rig.bank() else {
            return true;
        };
        let Some(driver) = rig.driver else {
            return false;
        };
        let mut p = self.province.take().unwrap();
        let calls = &mut p.state.traffic.docks;
        let city = if town == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&town).unwrap()
        };
        let ready = (|| {
            let index = if let Some(i) = calls.iter().position(|call| call.matches(rig)) {
                i
            } else {
                let hand = city.coachman(bank, &[])?;
                city.world.passengers.insert(hand);
                calls.push(DockCall {
                    town,
                    bank,
                    driver,
                    home: rig.road[0].0,
                    hand,
                });
                calls.len() - 1
            };
            let hand = calls[index].hand;
            let at = city.world.economy.residents.get(&hand)?.at;
            if at != bank {
                if let Some(next) = city.route_step(at, bank, false) {
                    let worker = city.world.economy.residents.get_mut(&hand)?;
                    worker.at = next;
                    worker.next = next;
                } else {
                    calls.swap_remove(index);
                    city.world.passengers.remove(&hand);
                }
                return None;
            }
            if city.world.finance.cash.min(city.world.finance.available()) < 1 {
                return None;
            }
            city.settle_driver(hand, 1);
            city.world.passengers.remove(&hand);
            calls.swap_remove(index);
            Some(())
        })()
        .is_some();
        self.province = Some(p);
        ready
    }
}

impl City {
    // Replace only the interrupted dry section. The same crew, title and
    // waybill keep custody, including on the return to the original yard.
    pub(super) fn bypass_closed_road(&self, rig: &mut Rig) {
        if rig.helper().is_some()
            || rig.driver.is_none()
            || rig.passenger.is_some()
            || rig.tools
            || rig.sale.is_some()
            || matches!(rig.outing, passengers::Outing::Aid)
            || rig.current() == rig.next()
            || river_tile(rig.current().1)
            || river_tile(rig.next().1)
        {
            return;
        }
        let pos = rig.index;
        let section = if rig.returning {
            &rig.road[..pos]
        } else {
            &rig.road[pos + 1..]
        };
        let dry = |node: &Node| !river_tile(node.1);
        let target = if rig.returning {
            section.iter().rev().copied().take_while(dry).last()
        } else {
            section.iter().copied().take_while(dry).last()
        };
        let Some(target) = target else { return };
        let Some(mut route) = self.route(rig.current(), target) else {
            return;
        };
        if route.len() < 2 || route.iter().any(|n| river_tile(n.1)) {
            return;
        }
        if rig.returning {
            let end = section.iter().rposition(|&n| n == target).unwrap();
            route.reverse();
            rig.index = end + route.len() - 1;
            rig.road.splice(end..=pos, route);
        } else {
            let end = pos + 1 + section.iter().position(|&n| n == target).unwrap();
            rig.road.splice(pos..=end, route);
        }
    }
}

#[test]
fn detour_keeps_the_booked_delivery_and_driver() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.enter_district(from)?;
    let w = c.send_grain(to)?;
    let crew = c.rigs()[0].driver;
    let cut = tile(116, 46).unwrap();
    let pos = c.rigs()[0]
        .road
        .iter()
        .position(|&n| n == (from, cut))
        .unwrap();
    c.edit(tile(115, 45).unwrap(), tile(117, 45).unwrap(), Road);
    c.edit(cut, cut, Erase);
    for _ in 0..150 {
        c.advance_fleet();
        if !c.rigs()[0].road.contains(&(from, cut)) {
            break;
        }
    }
    assert!(!c.rigs()[0].road.contains(&(from, cut)));
    assert_eq!(c.rigs()[0].index, pos - 1);
    c.restore(&c.encode()?)?;
    assert_eq!(c.rigs()[0].driver, crew);
    assert_eq!(c.wagons(), &[w]);
    for _ in 0..150 {
        if c.wagons().is_empty() {
            break;
        }
        c.step();
    }
    assert!(c.wagons().is_empty());
    assert_eq!(
        c.regional_city(to).unwrap().world.economy.realm_in,
        u64::from(w.units)
    );
    Ok(())
}
