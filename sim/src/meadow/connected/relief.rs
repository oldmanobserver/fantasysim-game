//! One town-funded housing permit per day, after the morning migration review.
use super::*;
pub(super) const PERMIT: i64 = 12;
pub(super) const RESERVE: i64 = 50;

impl Frontier {
    pub(super) fn review_housing(&mut self, c: &mut City) {
        let displaced = c.world.society.awaiting();
        let demand = if displaced {
            None
        } else {
            if !c.day().is_multiple_of(7) {
                return;
            }
            let eligible = c.lease_demand();
            if eligible.is_empty() {
                self.housing_note = "No ready first leases".into();
                return;
            }
            Some(eligible)
        };
        self.housing_note = if c.world.lots.iter().any(|(&i, l)| {
            l.kind == Homes
                && !l.built()
                && l.progress > 0
                && c.door(i).is_some()
                && c.zone_rule(i).mode != 2
        }) {
            "Waiting for construction"
        } else if c.world.finance.available() - c.world.finance.arrears < RESERVE + PERMIT {
            "Need 12 crowns plus 50 in reserve"
        } else if let Some((a, b)) = self.find_site(c, Homes, false, demand.as_ref()) {
            // Use the normal zoning and construction paths. Don't leave a partial
            // permit or create a player undo point for an autonomous project.
            let mut plan = c.clone();
            plan.undo.clear();
            plan.redo.clear();
            if plan.edit(a, b, Homes) == 3
                && plan.placement(a, Homes).is_some()
                && plan.finance_charge(PERMIT)
            {
                plan.undo.clear();
                *c = plan;
                if displaced {
                    "Home approved / 12 crowns"
                } else {
                    "First lease permit / 12 crowns"
                }
            } else {
                "No buildable frontage"
            }
        } else {
            "Extend a road into clear land"
        }
        .into();
    }
    pub(super) fn frontage(&self, c: &City, kind: Use, planned: bool) -> Option<(Id, Id)> {
        self.find_site(c, kind, planned, None)
    }
    fn find_site(
        &self,
        c: &City,
        kind: Use,
        planned: bool,
        demand: Option<&BTreeMap<Id, u8>>,
    ) -> Option<(Id, Id)> {
        let pressure = if planned
            && kind != Homes
            && !c.world.finance.unlimited
            && c.world.enterprises.hiring
            && c.world.finance.market.is_some()
        {
            c.district_pressure()
        } else {
            BTreeMap::new()
        };
        let mut best = None;
        for (&front, lot) in &c.world.lots {
            if front >= PLANE || !lot.kind.road() || !c.cart_open(front) {
                continue;
            }
            let Some(d) = c.districts.get(&c.network[front as usize]) else {
                continue;
            };
            if d.people == 0 || (planned && !super::planning::needs(c, d, kind)) {
                continue;
            }
            let roots = demand.and_then(|map| map.get(&c.network[front as usize]));
            if demand.is_some() && roots.is_none() {
                continue;
            }
            for a in adjacent(front) {
                if let Some(mask) = roots {
                    let rule = c.zone_rule(a);
                    if rule.mode == 2 && rule.mask & *mask == 0 {
                        continue;
                    }
                }
                let plot = Plot {
                    front,
                    width: if kind == Farms { 3 } else { 1 },
                    depth: if kind == Commerce || kind == Industry {
                        2
                    } else {
                        3
                    },
                    reverse: false,
                };
                let cells = plot.cells(a);
                if cells.is_empty()
                    || cells.iter().any(|&i| {
                        c.world.lots.contains_key(&i)
                            || river_tile(i)
                            || !c.can_zone(i, kind)
                            || !c.vertical_clear(i)
                            || self.sites.iter().any(|s| s.contains(i))
                    })
                {
                    continue;
                }
                let b = *cells
                    .iter()
                    .max_by_key(|&&i| (i % SIDE).abs_diff(a % SIDE) + (i / SIDE).abs_diff(a / SIDE))
                    .unwrap();
                // Prioritize reachable jobs where the largest share of
                // households is at risk. Keep all existing demand checks.
                let need = pressure
                    .get(&c.network[front as usize])
                    .map_or(0, |(low, n)| 100 * low / n);
                let score = (
                    need,
                    d.staffed[..2].iter().filter(|&&n| n > 0).count(),
                    adjacent(front)
                        .filter(|i| c.world.lots.get(i).is_some_and(|l| l.kind == Homes))
                        .count(),
                );
                if best.is_none_or(|(rank, _)| score > rank) {
                    best = Some((score, (a, b)))
                }
            }
        }
        best.map(|(_, ends)| ends)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frontier_home_recovery() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        let (&id, r) = c.world.economy.residents.iter().next().unwrap();
        let home = r.home;
        let pass = c.world.society.passport(91, 1, id);
        c.edit(home, home, Erase);
        let mut w = Realm::create(91);
        w.add(c, None)?;
        let (mut w, mut c) = w.activate(0)?;
        let before = c.world.finance.cash;
        w.book.tick = DAY / 2;
        w.frontier_tick(&mut c);
        assert_eq!(before, c.world.finance.cash);
        assert!(c.world.society.awaiting());
        w.book.members[0].frontier.auto_homes = true;
        let mut poor = c.clone();
        assert!(poor.finance_charge(before - 61));
        w.frontier_tick(&mut poor);
        assert_eq!(poor.world.finance.cash, 61);
        w.frontier_tick(&mut c);
        assert_eq!(
            before - PERMIT,
            c.world.finance.cash,
            "{}",
            w.book.members[0].frontier.housing_note
        );
        let (mut w, mut c) = w.stage(&c)?.activate(0)?;
        for _ in 0..100 {
            w.step(&mut c);
        }
        assert!(!c.world.society.awaiting());
        assert!(c
            .world
            .economy
            .residents
            .keys()
            .any(|&i| c.world.society.passport(91, 1, i) == pass));
        assert!(c.valid_finance());
        w.stage(&c)?;
        Ok(())
    }
}
