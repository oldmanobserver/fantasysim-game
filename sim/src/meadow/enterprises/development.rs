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
                    && o.site < SIZE
                    && o.due <= day + 40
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
        let narrow = match (kind, g) {
            (Farms, 3) => Some((4, 6)),
            (Farms, 4) => Some((5, 8)),
            (Farms, 5) => Some((6, 8)),
            _ => None,
        };
        let plot = std::iter::once(size)
            .chain(narrow)
            .find_map(|target| {
                self.property_extension(id, kind, target, true, false)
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
        let mut changed = false;
        for (id, kind, g, pending, cost, budget) in candidates {
            if self.district(id).is_none() {
                continue;
            }
            let Some(q) = self.business_order(id, kind, g) else {
                continue;
            };
            if cost + q.land > budget {
                continue;
            }
            if let Some(o) = pending {
                if o.site != q.site || o.plot != q.plot || o.land != q.land {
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
#[test]
fn development_prices() {
    for kind in [Commerce, Industry, Farms] {
        for g in 1..6 {
            assert!(price(kind, g) > price(kind, g - 1));
        }
        assert!(!Building {
            grade: 7,
            ..Default::default()
        }
        .valid(1, kind, 1));
    }
}

#[cfg(test)]
fn growing_site(kind: Use) -> (City, Id) {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let id = tile(12, 6).unwrap();
    let front = tile(12, 5).unwrap();
    c.edit(tile(1, 5).unwrap(), tile(26, 5).unwrap(), Road);
    let (width, depth) = if kind == Farms { (2, 3) } else { (1, 1) };
    c.extend_property(
        id,
        Plot {
            front,
            width,
            depth,
            reverse: false,
        },
        kind,
    );
    c.world.lots.get_mut(&id).unwrap().progress = 6;
    (c, id)
}
#[cfg(test)]
fn check_growth(kind: Use, areas: [usize; 6]) {
    let (mut c, id) = growing_site(kind);
    for (g, expected) in areas.into_iter().enumerate() {
        let q = c.quote_building(id, kind, g as u8).expect("clear site");
        assert_eq!(q.plot.cells(id).len(), expected);
        assert_eq!(q.land, 20 * (expected - c.property(id).len()) as i64);
        c.extend_property(id, q.plot, kind);
        assert!(c.world.valid_plots(&c.civic));
        assert!(c.property(id).iter().all(|&i| c.root(i) == id));
    }
}
#[test]
fn commerce_development() {
    check_growth(Commerce, [1, 2, 4, 9, 16, 25]);
    let (mut c, id) = growing_site(Commerce);
    c.edit(id + SIDE, id + SIDE, Road);
    assert_eq!(
        c.quote_building(id, Commerce, 1).unwrap().plot,
        c.world.plots[&id]
    );
    assert!(c.quote_building(id, Commerce, 2).is_none());
}

#[test]
fn workshop_development() {
    check_growth(Industry, [2, 4, 6, 9, 16, 25]);
    assert!(price(Industry, 4) > price(Commerce, 4));
}

#[test]
fn farm_development() {
    check_growth(Farms, [9, 12, 16, 25, 36, 64]);
    let (mut c, id) = growing_site(Farms);
    c.edit(id + 4, id + 4, Road);
    let q = c.quote_building(id, Farms, 3).unwrap();
    assert_eq!((q.plot.width, q.plot.depth), (4, 6));
    assert!(qualifying_days(Farms, 0) >= 90);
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
        if old == new {
            return;
        }
        let day = self.day();
        let operator = self.operator(old);
        let w = &mut self.world;
        w.lots.get_mut(&new).unwrap().progress = 6;
        w.zoning.operators.insert(new, operator);
        w.banking.move_firm(old, new);
        rekey(&mut w.capital.projects, old, new);
        rekey(&mut w.finance.firms, old, new);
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
    }
}
#[test]
fn connected_development_move() {
    let (mut c, id) = growing_site(Farms);
    c.edit(id + 3 * SIDE, id + 3 * SIDE, Road);
    c.world.ticks = 720;
    let q = c.business_order(id, Farms, 2).unwrap();
    assert_ne!(q.site, id);
    let w = &mut c.world;
    w.enterprises.books.insert(id, Book::new(Farms, 1));
    w.economy.stock.insert(id, 49);
    w.finance.firms.entry(id).or_default().cash = 234;
    w.banking.grant_test_firm(17, id);
    w.banking.startup_note(id, 1);
    c.handover(id, Farms, q);
    assert_eq!(c.world.economy.stock[&q.site], 49);
    assert_eq!(c.world.economy.stock[&id], 0);
    assert_eq!(c.world.finance.firms[&q.site].cash, 234);
    assert_eq!(c.world.finance.firms[&id].cash, 0);
    assert_eq!(c.world.banking.portfolio(17).collect::<Vec<_>>(), [q.site]);
    assert!(!c.world.banking.can_borrow(q.site));
    assert!(c.world.banking.can_borrow(id));
    assert!(!c.world.enterprises.open(id));
    assert!(c.world.valid_plots(&c.civic));
}

#[test]
fn developed_farm_reopens_without_losing_land() {
    let (mut c, id) = growing_site(Farms);
    let q = c.quote_building(id, Farms, 3).unwrap();
    c.extend_property(id, q.plot, Farms);
    let mut book = Book::new(Farms, 1);
    book.building.grade = 4;
    book.building.history = (1..=4).map(|t| (t, id)).collect();
    book.bankrupt = Some(4);
    book.building.vacant = true;
    c.world.enterprises.books.insert(id, book);
    c.world.enterprises.opened = 1;
    c.world.enterprises.vacated = 1;
    c.world.finance.firms.entry(id).or_default().cash = 44;
    c.world.ticks = 5 * 720 + 480;
    c.enterprises_day();
    assert_eq!(c.property(id).len(), 25);
    assert_eq!(c.world.enterprises.maintenance(id), 1);
    assert!(c.world.enterprises.open(id));
    assert!(!c.world.enterprises.books[&id].building.vacant);
    assert!(c.valid_enterprises());
}

impl City {
    /// Cheap enough for the map pass, without a district peer survey.
    pub fn business_stage(&self, id: Id) -> (u8, bool, bool) {
        self.world
            .enterprises
            .books
            .get(&id)
            .map_or((0, false, false), |b| {
                (
                    b.building.grade,
                    b.building.order.is_some(),
                    b.wear >= 2 || b.bankrupt.is_some() || b.interrupted == 3,
                )
            })
    }
}

fn name(kind: Use, g: u8) -> &'static str {
    let names = match kind {
        Commerce => [
            "Market stall",
            "Small shop",
            "Merchant shop",
            "Trading house",
            "Merchant hall",
            "Grand emporium",
            "Trading complex",
        ],
        Industry => [
            "Artisan workshop",
            "Established workshop",
            "Craft yard",
            "Guild workshop",
            "Manufacturing yard",
            "Great works",
            "Industrial complex",
        ],
        _ => [
            "Smallholding",
            "Established farm",
            "Productive farm",
            "Large farm",
            "Prosperous farm",
            "Farmstead",
            "Agricultural estate",
        ],
    };
    names[usize::from(g)]
}
impl City {
    pub fn business_notice(&self) -> Option<String> {
        let (&id, b) = self
            .world
            .enterprises
            .books
            .iter()
            .filter(|(_, b)| {
                b.building.grade >= 3
                    && b.building
                        .history
                        .last()
                        .is_some_and(|&(day, _)| day == self.day())
            })
            .max_by_key(|(_, b)| b.building.grade)?;
        Some(format!(
            "Business news - Day {} - {} opened at {id}",
            self.day(),
            name(b.kind, b.building.grade)
        ))
    }
    pub(super) fn building_report(&self, id: Id, b: &Book) -> Vec<String> {
        let s = &b.building;
        let g = s.grade;
        let plot = self.world.plots[&id];
        let mut out = vec![format!(
            "{}   {}x{}",
            name(b.kind, g),
            plot.width,
            plot.depth
        )];
        if let Some(&(day, _)) = s.history.last() {
            let previous = s.history.iter().rev().find(|(_, i)| *i != id);
            out.push(format!(
                "Built day {day}{}",
                previous.map_or(String::new(), |(_, i)| format!("   From {i}"))
            ));
        }
        if b.bankrupt.is_some() || g == 6 {
            return out;
        }
        let Some(a) = self.world.finance.firms.get(&id) else {
            return out;
        };
        let staff = self
            .world
            .economy
            .residents
            .values()
            .filter(|r| r.job == Some(id))
            .count() as i64;
        let need = qualifying_days(b.kind, g);
        let reserve =
            (7 * a.wages.max(staff * PAYROLL)).max(120) + self.world.banking.firm_debt(id);
        let cost = price(b.kind, g);
        let (w, d) = dimensions(b.kind)[usize::from(g)];
        out.push(format!("Next  {}   {w}x{d}", name(b.kind, g + 1)));
        if let Some(q) = s.order {
            out.push(format!(
                "Building at {}   {} live days left",
                q.site,
                q.due.saturating_sub(self.world.ticks / 720)
            ));
            out.push(format!("Build {cost}   Land {}   Keep {reserve}", q.land));
            return out;
        }
        let status = if self.world.finance.unlimited {
            "Needs normal funds"
        } else if self.world.banking.city_owned(id) {
            "City property"
        } else if self.district(id).is_none() {
            "Restore road access"
        } else if !self.world.society.open(id) || b.interrupted > 0 {
            "Waiting for recovery"
        } else if b.wear > 0 {
            "Earn profits to repair wear"
        } else if !b.expanded {
            "Waiting for first fit-out"
        } else if staff
            < if !self.world.enterprises.hiring || g < 2 {
                1
            } else {
                3
            }
        {
            "Needs additional staff"
        } else if a.profit() <= 0 {
            "Needs profitable orders"
        } else if s.good_days < need {
            "Saving for improvements"
        } else if let Some(q) = self.business_order(id, b.kind, g) {
            out.push(format!("Build {cost}   Land {}   Keep {reserve}", q.land));
            if a.cash < cost + q.land + reserve {
                "Needs more cash"
            } else {
                "Eligible for weekly review"
            }
        } else {
            "No suitable connected land"
        };
        out.push(format!("{status}   {}/{need}", s.good_days));
        if !out.iter().any(|r| r.starts_with("Build ")) {
            out.push(format!("Build {cost} + land   Keep {reserve}"));
        }
        out
    }
}
#[test]
fn development_report() {
    let (mut c, id) = growing_site(Commerce);
    let mut b = Book::new(Commerce, 1);
    b.building.order = c.quote_building(id, Commerce, 0);
    c.world.enterprises.books.insert(id, b);
    c.world.finance.firms.entry(id).or_default();
    assert_eq!(c.investment_badge(id).as_deref(), Some("Grow"));
    let lines = c.enterprise_lines(Some(id));
    assert!(lines[0].contains("Market stall") && lines[1].contains("Small shop"));
    assert!(lines[2].contains("live days"));
}

#[test]
fn live_development_street() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (k, x, z, u, v) in [
        (Road, 1, 10, 42, 10),
        (Homes, 1, 11, 18, 12),
        (Commerce, 6, 9, 6, 9),
        (Industry, 17, 9, 17, 9),
        (Farms, 29, 7, 30, 9),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
    }
    for day in 1..=420 {
        for _ in 0..720 {
            c.step();
        }
        if day % 30 == 0 {
            let before = c.world.clone();
            c.restore(&c.encode()?)
                .map_err(|e| format!("day {day}: {e}"))?;
            assert!(c.world == before);
        }
    }
    for kind in [Farms, Commerce, Industry] {
        let (&id, b) = c
            .world
            .enterprises
            .books
            .iter()
            .filter(|(_, b)| b.kind == kind)
            .max_by_key(|(_, b)| b.building.grade)
            .unwrap();
        println!(
            "{kind:?} {} {:?}",
            c.property(id).len(),
            c.enterprise_lines(Some(id))
        );
        assert!(b.building.grade >= 1 && c.property(id).len() > if kind == Farms { 6 } else { 1 });
    }
    assert!(c.valid_finance() && c.valid_banking());
    Ok(())
}
