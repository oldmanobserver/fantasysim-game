//! Private builders quote once, then verify title, land and money at delivery.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    site: Id,
    plot: Plot,
    due: u64,
    land: i64,
}

#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Building {
    pub(super) grade: u8,
    #[serde(default)]
    pub(super) vacant: bool,
    good_days: u16,
    order: Option<Order>,
    history: Vec<(u64, Id)>,
}

fn dimensions(kind: Use) -> &'static [(u8, u8)] {
    match kind {
        Commerce => &[(1, 1), (1, 2), (2, 2), (3, 3), (4, 4), (5, 5)],
        Industry => &[(1, 2), (2, 2), (2, 3), (3, 3), (4, 4), (5, 5)],
        Farms => &[(3, 3), (3, 4), (4, 4), (5, 5), (6, 6), (8, 8)],
        _ => &[],
    }
}
fn price(kind: Use, grade: u8) -> i64 {
    let base = [60, 120, 300, 650, 1250, 2400][usize::from(grade)];
    match kind {
        Farms => base * 2 / 3,
        Industry => base * 5 / 4,
        _ => base,
    }
}
fn qualifying_days(kind: Use, grade: u8) -> u16 {
    let days = 21 + u16::from(grade) * 12;
    if kind == Farms {
        days.max(90)
    } else {
        days
    }
}
impl Building {
    pub(super) fn valid(&self, id: Id, kind: Use, day: u64) -> bool {
        let n = usize::from(self.grade);
        n <= dimensions(kind).len()
            && self.good_days <= qualifying_days(kind, self.grade)
            && self.history.len() == n
            && self
                .history
                .iter()
                .all(|&(t, i)| t > 0 && t <= day && i < SIZE)
            && self.history.windows(2).all(|w| w[0].0 < w[1].0)
            && self.history.last().is_none_or(|&(_, i)| i == id)
            && self.order.is_none_or(|o| {
                n < dimensions(kind).len()
                    && !self.vacant
                    && o.site < SIZE
                    && o.due <= day.saturating_add(40)
                    && o.due > 0
                    && (0..=1280).contains(&o.land)
                    && o.land % 20 == 0
                    && (1..=8).contains(&o.plot.width)
                    && (1..=8).contains(&o.plot.depth)
                    && !o.plot.cells(o.site).is_empty()
            })
    }
}
impl City {
    fn quote_building(&self, id: Id, kind: Use, g: u8) -> Option<Order> {
        let size = *dimensions(kind).get(usize::from(g))?;
        let old = *self.world.plots.get(&id)?;
        // Prefer matching paint to open ground, even if the other orientation fits.
        let painted = self.property_extension(id, kind, size, false, false);
        let narrow = match (kind, g) {
            (Farms, 3) => Some((4, 6)),
            (Farms, 4) => Some((5, 8)),
            (Farms, 5) => Some((6, 8)),
            _ => None,
        };
        let plot = std::iter::once(size)
            .chain(narrow)
            .find_map(|target| {
                painted
                    .filter(|_| target == size)
                    .or_else(|| self.property_extension(id, kind, target, true, false))
                    .filter(|p| {
                        p.cells(id).iter().all(|&i| {
                            self.root(i) == id
                                || !self.world.crises.recovery.sites.contains_key(&i)
                                    && (!self.world.society.awaiting()
                                        || self.world.lots.contains_key(&i)
                                        || self.district(i).is_none())
                        })
                    })
                    .filter(|p| {
                        kind != Farms
                            || g < 3
                            || (p.width, p.depth) == target
                                && (p.width > old.width || p.depth > old.depth)
                    })
            })
            .or_else(|| (g < 2).then_some(old))?;
        let land = 20
            * plot
                .cells(id)
                .into_iter()
                .filter(|i| !self.world.lots.contains_key(i))
                .count() as i64;
        Some(Order {
            site: id,
            plot,
            land,
            due: self.world.ticks / 720 + 4 + 5 * u64::from(g),
        })
    }

    fn business_order(&self, id: Id, kind: Use, g: u8) -> Option<Order> {
        if let Some(order) = self.quote_building(id, kind, g) {
            return Some(order);
        }
        if id >= PLANE
            || self.extraction(id)
            || self.trade_protected(id)
            || self.zone_rule(id) != ZoneRule::default()
        {
            return None;
        }
        let net = self.district(id)?;
        let (width, depth) = *dimensions(kind).get(usize::from(g))?;
        let old = self.world.plots[&id];
        if width < old.width || depth < old.depth {
            return None;
        }
        for (&front, l) in self.world.lots.range(..PLANE) {
            if !l.kind.road()
                || self.network[front as usize] != net
                || self.freight_net[front as usize] != self.freight_net[old.front as usize]
            {
                continue;
            }
            for site in adjacent(front).filter(|&i| self.vacant_ground(i, kind)) {
                if kind == Commerce && venues::kind(id) != venues::kind(site) {
                    continue;
                }
                for reverse in [false, true] {
                    let plot = Plot {
                        front,
                        width,
                        depth,
                        reverse,
                    };
                    let cells = plot.cells(site);
                    if !cells.is_empty()
                        && cells.iter().all(|&i| {
                            self.vacant_ground(i, kind)
                                && (!self.world.society.awaiting()
                                    || i == site
                                    || self.district(i).is_none())
                        })
                    {
                        return Some(Order {
                            site,
                            plot,
                            land: 20 * i64::from(width) * i64::from(depth),
                            due: self.world.ticks / 720 + 7 + 5 * u64::from(g),
                        });
                    }
                }
            }
        }
        None
    }
    pub(super) fn develop_businesses(&mut self, staff: &BTreeMap<Id, i64>) -> bool {
        let day = self.day();
        let mut candidates = Vec::new();
        let w = &mut self.world;
        // Free Play starts with one worker per site. Never change that policy to grow a plot.
        let enabled = !w.finance.unlimited
            && (w.enterprises.hiring || w.organic.enabled || w.finance.housing.is_some());
        for (&id, b) in &mut w.enterprises.books {
            let Some(a) = w.finance.firms.get(&id) else {
                continue;
            };
            let s = &mut b.building;
            if usize::from(s.grade) >= dimensions(b.kind).len() {
                continue;
            }
            let workers = staff.get(&id).copied().unwrap_or_default();
            let healthy = enabled
                && b.bankrupt.is_none()
                && b.interrupted == 0
                && b.expanded
                && b.wear == 0
                && !w.banking.city_owned(id)
                && w.society.open(id)
                && workers
                    >= if !w.enterprises.hiring || s.grade < 2 {
                        1
                    } else {
                        3
                    }
                && a.profit() > 0;
            let need = qualifying_days(b.kind, s.grade);
            s.good_days = if healthy {
                (s.good_days + 1).min(need)
            } else {
                s.good_days.saturating_sub(2)
            };
            if b.bankrupt.is_some() {
                s.order = None;
                s.good_days = 0;
            }
            if s.order.is_some_and(|o| o.due > w.ticks / 720) {
                continue;
            }
            let pending = s.order.take();
            if !healthy
                || (pending.is_none()
                    && (s.good_days < need || !(day + u64::from(id)).is_multiple_of(7)))
            {
                continue;
            }
            let reserve = (7 * a.wages.max(workers * PAYROLL)).max(120) + w.banking.firm_debt(id);
            let cost = price(b.kind, s.grade);
            if a.cash >= cost + reserve {
                candidates.push((id, b.kind, s.grade, pending, cost, a.cash - reserve));
            }
        }
        if candidates.is_empty() {
            return false;
        }
        // Only compete for land once a builder is ready. Do not lock the player's brush.
        let mut reserved: std::collections::BTreeSet<_> = self
            .world
            .enterprises
            .books
            .values()
            .filter_map(|b| b.building.order)
            .flat_map(|o| o.plot.cells(o.site))
            .collect();
        if let Some(h) = &self.world.finance.housing {
            reserved.extend(h.ordered_cells());
        }
        let mut changed = false;
        for (id, kind, g, pending, cost, budget) in candidates {
            if self.district(id).is_none() {
                continue;
            }
            let Some(q) = self.business_order(id, kind, g) else {
                continue;
            };
            let cells = q.plot.cells(q.site);
            if cost + q.land > budget || cells.iter().any(|i| reserved.contains(i)) {
                continue;
            }
            if let Some(o) = pending {
                if o.site != q.site || o.plot != q.plot || o.land != q.land {
                    continue;
                }
                let day = self.day();
                let materials: Vec<_> = cells
                    .iter()
                    .filter_map(|&cell| {
                        let s = survey::scout(self, q.site, cell, day as u32)?;
                        Some((cell, u16::from(s.stone), u16::from(s.clay)))
                    })
                    .collect();
                let need = (cells.len() as u16).div_ceil(4);
                if !self
                    .world
                    .economy
                    .production
                    .build_with(id, day, need, &materials)
                {
                    self.world
                        .enterprises
                        .books
                        .get_mut(&id)
                        .unwrap()
                        .building
                        .order = Some(Order {
                        due: self.world.ticks / 720 + 1,
                        ..q
                    });
                    continue;
                }
                self.handover(id, kind, q);
                let id = q.site;
                let f = &mut self.world.finance;
                f.firms.get_mut(&id).unwrap().cash -= cost + q.land;
                f.outside += cost + q.land;
                let s = &mut self.world.enterprises.books.get_mut(&id).unwrap().building;
                s.grade += 1;
                s.good_days = 0;
                s.history.push((day, id));
                changed = true;
            } else {
                reserved.extend(cells);
                self.world
                    .enterprises
                    .books
                    .get_mut(&id)
                    .unwrap()
                    .building
                    .order = Some(q);
            }
        }
        changed
    }
}
fn rekey<T>(map: &mut BTreeMap<Id, T>, old: Id, new: Id) {
    if let Some(value) = map.remove(&old) {
        map.insert(new, value);
    }
}
impl City {
    fn handover(&mut self, old: Id, kind: Use, q: Order) {
        let new = q.site;
        let before = self.world.plots[&old];
        if let Some(p) = self.world.capital.projects.get_mut(&old) {
            p.initial_area.get_or_insert(before.width * before.depth);
        }
        self.extend_property(new, q.plot, kind);
        self.note_business_move(old, new);
        if old == new {
            return;
        }
        let day = self.day();
        let operator = self.operator(old);
        let w = &mut self.world;
        w.lots.get_mut(&new).unwrap().progress = 6;
        w.zoning.operators.insert(new, operator);
        w.banking.move_firm(old, new);
        w.journals.move_favorite_place(old, new);
        rekey(&mut w.capital.projects, old, new);
        rekey(&mut w.finance.firms, old, new);
        rekey(&mut w.finance.leases, old, new);
        w.finance.firms.insert(old, Default::default());
        for a in w.finance.households.values_mut() {
            for seller in a.suppliers.iter_mut().flatten() {
                if *seller == old {
                    *seller = new
                }
            }
        }
        rekey(&mut w.textiles.stock, old, new);
        rekey(&mut w.zoning.stock, old, new);
        rekey(&mut w.zoning.imports, old, new);
        let e = &mut w.economy;
        e.production.relocate(old, new);
        rekey(&mut e.stock, old, new);
        if kind == Farms {
            e.stock.insert(old, 0);
        }
        rekey(&mut e.deliveries, old, new);
        for d in e.deliveries.values_mut() {
            if d.farm == old {
                d.farm = new
            }
            if d.market == old {
                d.market = new
            }
        }
        for r in e.residents.values_mut() {
            if r.job == Some(old) {
                r.job = Some(new)
            }
            if r.target == Some(old) {
                r.target = Some(new)
            }
        }
        let roll = &mut w.enterprises;
        let firm = roll.books.remove(&old).unwrap();
        let mut shell = Book::new(kind, day);
        shell.floors_added = firm.floors_added;
        shell.building = firm.building.clone();
        shell.building.order = None;
        shell.building.vacant = true;
        shell.building.good_days = 0;
        shell.bankrupt = Some((w.ticks + 240) / 720);
        roll.books.insert(old, shell);
        roll.books.insert(new, firm);
        roll.opened += 1;
        roll.vacated += 1;
        self.move_vehicle_titles(old, new);
    }
}

mod report;
#[cfg(test)]
mod tests;

impl Enterprises {
    pub(in crate::meadow) fn savings_target(&self, id: Id, wages: i64) -> i64 {
        let Some(b) = self.books.get(&id) else {
            return 0;
        };
        let g = b.building.grade;
        let Some(&(w, d)) = dimensions(b.kind).get(usize::from(g)) else {
            return 0;
        };
        price(b.kind, g) + 20 * i64::from(w) * i64::from(d) + (7 * wages).max(120)
    }
}
