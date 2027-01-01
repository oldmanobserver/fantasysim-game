//! Private surveys never displace a use or bridge a disconnected road.
use super::*;
impl City {
    pub(super) fn estate_land(&self, i: Id) -> bool {
        self.vacant_ground(i, Homes)
    }
    /// Search connected street edges. Prefer plots with room for later wings.
    pub fn estate_site(&self, home: Id, width: u8) -> Option<(Id, Plot)> {
        if home >= PLANE || !(3..=5).contains(&width) || self.zone_rule(home).mode != 0 {
            return None;
        }
        let net = self.district(home)?;
        let reserved: std::collections::BTreeSet<_> = self
            .world
            .finance
            .housing
            .iter()
            .flat_map(|m| m.orders.values())
            .flat_map(|&(_, i, p, _, _)| p.cells(i))
            .collect();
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
                        if !cells.is_empty()
                            && cells
                                .into_iter()
                                .all(|i| !reserved.contains(&i) && self.estate_land(i))
                        {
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

impl City {
    pub(super) fn commission_site(&mut self, home: Id, g: u8, cost: i64) {
        if !(3..=5).contains(&g) || self.property(home).len() >= usize::from(g) * usize::from(g) {
            return;
        }
        let price = cost + 20 * i64::from(g).pow(2);
        if self.world.finance.households[&home].cash < price + 500 {
            return;
        }
        let Some((id, plot)) = self.estate_site(home, g) else {
            return;
        };
        if self.family(home).0
            > self
                .planned_sleeping(plot, g.saturating_add(1), u32::from(g - 2))
                .0
        {
            return;
        }
        let end = self.day() + 3 + u64::from(g) * 5;
        self.world
            .finance
            .housing
            .as_mut()
            .unwrap()
            .orders
            .insert(home, (end, id, plot, g, price));
    }
    pub(super) fn deliver_estates(&mut self) {
        let day = self.day();
        let orders: Vec<_> = self
            .world
            .finance
            .housing
            .as_ref()
            .unwrap()
            .orders
            .iter()
            .filter(|(_, v)| v.0 <= day)
            .map(|(&i, &v)| (i, v))
            .collect();
        for (home, (_, id, p, g, price)) in orders {
            // An arrival during construction can change the minimum size.
            let fits = self.family(home).0
                <= self
                    .planned_sleeping(p, g.saturating_add(1), u32::from(g.saturating_sub(2)))
                    .0;
            let f = &mut self.world.finance;
            let m = f.housing.as_mut().unwrap();
            m.orders.remove(&home);
            if !fits
                || !m
                    .contracts
                    .get(&home)
                    .is_some_and(|t| t.owned && t.debt == 0)
                || m.grade(home) != g
                || m.wear(home) != 0
                || !f
                    .households
                    .get(&home)
                    .is_some_and(|a| a.cash >= price + 500)
                || self.district(home) != Some(self.network[p.front as usize])
                || !self.world.lots.get(&p.front).is_some_and(|l| l.kind.road())
                || self.zone_rule(home).mode != 0
                || !p.cells(id).into_iter().all(|i| self.estate_land(i))
            {
                continue;
            }
            // Builder carries the risk until handover. Only then sell the old unit.
            for i in p.cells(id) {
                self.world.lots.insert(
                    i,
                    Lot {
                        kind: Homes,
                        progress: if i == id { 6 } else { 0 },
                    },
                );
            }
            self.claim(id, p);
            self.admit(id);
            self.exchange_families(home, id);
            self.world.banking.move_assets(home, id);
            self.world.lots.get_mut(&home).unwrap().progress = 5;
            let f = &mut self.world.finance;
            let m = f.housing.as_mut().unwrap();
            let mut account = f.households.remove(&home).unwrap();
            let mut deed = m.contracts.remove(&home).unwrap();
            let net = price - (deed.price * 7 / 10).min(price / 2);
            account.cash -= net;
            f.outside += net;
            f.households.insert(id, account);
            deed.price = price;
            m.contracts.insert(id, deed);
            if let Some(unit) = m.rentals.remove(&home) {
                m.rentals.insert(id, unit);
            }
            m.remove(home);
            m.turnover.insert(home, self.world.ticks + 3 * 720);
            m.deeds.insert(
                id,
                estate::Deed {
                    since: day,
                    ..Default::default()
                },
            );
            m.improvements.insert(id, g + 1);
            m.building_log.insert(id, vec![(day, g + 1)]);
            m.relocations = m.relocations.saturating_add(1);
            m.resales = m.resales.saturating_add(1);
            self.rebuild();
        }
    }
}
#[test]
fn handover_preserves_residents_and_reopens_old_house() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(0, 14, Road);
    c.edit(124, 124, Homes);
    for _ in 0..720 {
        c.step();
    }
    c.edit(125, 125, Commerce);
    c.start_residential_growth();
    let f = &mut c.world.finance;
    f.outside += std::mem::replace(&mut f.households.get_mut(&124).unwrap().cash, 10000) - 10000;
    c.housing_day();
    let m = c.world.finance.housing.as_mut().unwrap();
    m.improvements.insert(124, 3);
    let t = m.contracts.get_mut(&124).unwrap();
    t.owned = true;
    let people: Vec<_> = c.world.economy.residents.keys().copied().collect();
    assert!(!people.is_empty());
    c.expand_home(124, 3, 650);
    c.restore(&c.encode()?)?;
    let id = c.world.finance.housing.as_ref().unwrap().orders[&124].1;
    assert!(!c.world.lots.contains_key(&id));
    let mut blocked = c.clone();
    blocked.edit(id, id, Commerce);
    let before = blocked.world.finance.households[&124].cash;
    blocked
        .world
        .finance
        .housing
        .as_mut()
        .unwrap()
        .orders
        .get_mut(&124)
        .unwrap()
        .0 = 0;
    blocked.deliver_estates();
    assert_eq!(blocked.world.lots[&id].kind, Commerce);
    assert_eq!(blocked.world.finance.households[&124].cash, before);
    assert!(blocked
        .world
        .finance
        .housing
        .as_ref()
        .unwrap()
        .orders
        .is_empty());
    blocked.restore(&blocked.encode()?)?;
    for _ in 0..23 * 720 {
        c.step();
    }
    assert_eq!(c.property(id).len(), 9);
    assert!(people
        .iter()
        .all(|i| c.world.economy.residents[i].home == id));
    assert!(c.world.lots[&124].built());
    c.restore(&c.encode()?)?;
    Ok(())
}
