//! A load exists once from departure to unloading. Founded regions require
//! a continuous road. Legacy abstract districts keep their timed deliveries.
use super::*;
use coaches::{Node, Rig};
pub const LOAD: u32 = 8;
mod aid;
mod coaches;
mod depot;
pub(in crate::meadow) use depot::Conveyance;
mod colonies;
pub use colonies::Charter;
pub(super) use colonies::Column;
mod horses;
mod integrity;
mod market;
mod passengers;
#[cfg(test)]
mod replay;
mod specialty;
mod team;
mod water;
pub(super) use coaches::Traffic;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wagon {
    pub from: u16,
    pub to: u16,
    pub start: u64,
    pub due: u64,
    pub price: u32,
    pub units: u32,
    booked_nodes: u32,
}
impl Wagon {
    pub fn progress(self, now: u64) -> f32 {
        (now.saturating_sub(self.start) as f64 / (self.due - self.start) as f64).min(1.) as f32
    }
}
fn terminal(c: &City, exporting: bool) -> Option<Id> {
    c.world
        .lots
        .iter()
        .filter_map(|(&i, l)| {
            (l.kind == Commerce
                && l.built()
                && c.root(i) == i
                && floor(i) == 0
                && c.world.economy.stock.contains_key(&i)
                && c.door(i)
                    .is_some_and(|d| c.freight_net[d as usize] != SIZE && c.cart_open(d)))
            .then_some(i)
        })
        .max_by_key(|i| {
            let stock = c.world.economy.stock[i];
            if exporting {
                stock
            } else {
                u32::MAX - stock
            }
        })
}
fn quote(size: Extent, a: u16, b: u16, now: u64) -> Wagon {
    let side = size.side();
    let edges = (a % side).abs_diff(b % side) + (a / side).abs_diff(b / side);
    // At 4.8 km/h, each 640 m leg takes eight minutes. Allow 12 minutes at the depot.
    Wagon {
        from: a,
        to: b,
        start: now,
        due: now + 6 + 4 * u64::from(edges),
        units: LOAD,
        booked_nodes: 0,
        price: LOAD * 2 + u32::from(edges),
    }
}
impl City {
    pub fn last_delivery(&self, site: u16) -> Option<String> {
        let (w, tick, shop) = self.province.as_ref()?.state.traffic.receipts.get(&site)?;
        Some(format!(
            "{} grain from #{} / {} crowns / lot {} / day {}",
            w.units,
            w.from + 1,
            w.price,
            shop,
            tick / 720 + 1
        ))
    }
    pub fn wagons(&self) -> &[Wagon] {
        self.province.as_ref().map_or(&[], |p| &p.state.wagons)
    }
    pub fn quote_grain(&self, dest: u16) -> Result<Wagon, &'static str> {
        let size = self.region_size().ok_or("No regional map")?;
        self.quote_from(self.district_number(), dest, size)
            .map(|q| q.0)
    }
    fn quote_from(
        &self,
        origin: u16,
        dest: u16,
        size: Extent,
    ) -> Result<(Wagon, Vec<Node>), &'static str> {
        let seller = self.regional_city(origin).ok_or("No seller")?;
        if dest == origin {
            return Err("Choose another settlement");
        }
        let buyer = self.regional_city(dest).ok_or("Found a settlement first")?;
        let mut w = quote(size, origin, dest, self.region_tick());
        if self
            .wagons()
            .iter()
            .any(|v| v.from == origin && v.to == dest)
        {
            return Err("A wagon is already on this route");
        }
        let source = terminal(seller, true).ok_or("Local market needs a freight road")?;
        terminal(buyer, false).ok_or("Destination needs a connected market")?;
        let stock = &seller.world.economy.stock;
        let reserve: u64 = stock
            .iter()
            .filter(|(id, _)| {
                seller
                    .world
                    .lots
                    .get(id)
                    .is_some_and(|l| matches!(l.kind, Homes | Commerce))
            })
            .map(|(_, n)| u64::from(*n))
            .sum();
        if self.region_independent() {
            let toll = i64::from(w.price - 2 * LOAD);
            let budget = buyer.world.finance.cash.max(0) + self.trade_limit(origin, dest);
            if budget < toll + 2 {
                return Err("Destination treasury needs funds");
            }
            w.units = LOAD
                .min(stock[&source].saturating_sub(2 * seller.total.people))
                .min(((budget - toll) / 2).min(i64::from(LOAD)) as u32);
            w.price -= 2 * (LOAD - w.units);
        }
        if w.units == 0
            || stock[&source] < w.units
            || reserve < u64::from(w.units) + u64::from(seller.total.people)
        {
            return Err("Hold grain for local households");
        }
        if buyer
            .world
            .finance
            .cash
            .min(buyer.world.finance.available())
            .max(0)
            + self.trade_limit(origin, dest)
            < i64::from(w.price)
        {
            return Err("Destination treasury needs funds");
        }
        let mut road = vec![];
        if self.region_independent() {
            road = self
                .journey_path(origin, dest)
                .or_else(|| self.river_route(origin, dest))
                .ok_or("Join markets by road or riverbank")?;
            // Forecast the walk separately from harnessing. A detour can still delay the team.
            let gate = road[0].1;
            let walk = seller.coachman(gate, &[]).map_or(0, |id| {
                let at = seller.world.economy.residents[&id].at;
                u64::from((at % SIDE).abs_diff(gate % SIDE) + (at / SIDE).abs_diff(gate / SIDE))
            });
            w.booked_nodes = road.len() as u32;
            w.due = w.start + walk + 5 + road.len() as u64;
            for (step, &(site, i)) in road.iter().enumerate().skip(9).step_by(8) {
                let town = self.regional_city(site).unwrap();
                if let Some(s) = survey::scout(town, i, i, town.day() as u32) {
                    let dirt = town.world.lots.get(&i).is_some_and(|l| l.kind == Road);
                    let minute = ((usize::from(town.minute()) + 2 * (step + 6 + walk as usize))
                        % 1440) as u16;
                    w.due += u64::from(coaches::rest_time(dirt, true, minute, s.slope, step - 1));
                }
            }
        }
        Ok((w, road))
    }
    pub fn send_grain(&mut self, dest: u16) -> Result<Wagon, &'static str> {
        self.dispatch(self.district_number(), dest)
    }
    fn dispatch(&mut self, from: u16, dest: u16) -> Result<Wagon, &'static str> {
        self.fill_order(from, dest, LOAD)
    }
    fn fill_order(&mut self, from: u16, dest: u16, demand: u32) -> Result<Wagon, &'static str> {
        if demand == 0 {
            return Err("Order already filled");
        }
        let offer = self.quote_from(from, dest, self.region_size().ok_or("No region")?)?;
        self.settle_offer(offer, demand)
    }
    fn settle_offer(
        &mut self,
        (mut w, road): (Wagon, Vec<Node>),
        demand: u32,
    ) -> Result<Wagon, &'static str> {
        let (from, dest) = (w.from, w.to);
        if w.units > demand {
            w.price -= 2 * (w.units - demand);
            w.units = demand;
        }
        let source =
            terminal(self.regional_city(from).unwrap(), true).ok_or("Market unavailable")?;
        let driver = if let Some(&(_, depot)) = road.first() {
            Some(
                self.regional_city(from)
                    .unwrap()
                    .coachman(depot, &[])
                    .ok_or("No available wagon driver")?,
            )
        } else {
            None
        };
        let vehicle = if road.is_empty() {
            None
        } else {
            Some(
                self.checkout(
                    from,
                    false,
                    road.windows(2).any(|w| water::seam(w[0], w[1])),
                )
                .ok_or("Need a wagon, tack, a trained horse and boat for river routes")?,
            )
        };
        let payment =
            i64::from(w.price).min(self.regional_city(dest).unwrap().world.finance.cash.max(0));
        let mut p = self.province.take().unwrap();
        if payment < i64::from(w.price) {
            p.state.traffic.notes.insert(
                dest,
                (from, i64::from(w.price) - payment, w.start + 7 * 720),
            );
        }
        for site in [from, dest] {
            let c = if p.state.active == site {
                &mut *self
            } else {
                p.others.get_mut(&site).unwrap()
            };
            if site == from {
                c.world.passengers.extend(driver);
                let e = &mut c.world.economy;
                *e.stock.get_mut(&source).unwrap() -= w.units;
                e.realm_out += u64::from(w.units);
            }
            let delta = if site == from { payment } else { -payment };
            c.world.finance.cash += delta;
            c.world.finance.outside -= delta;
            c.undo.clear();
            c.redo.clear();
        }
        if !road.is_empty() {
            p.state.traffic.fleet.push(Rig {
                vehicle,
                index: 0,
                teammates: Vec::new(),
                passenger: None,
                driver,
                sale: None,
                venue: None,
                outing: if road.windows(2).any(|w| water::seam(w[0], w[1])) {
                    passengers::Outing::Barge
                } else {
                    Default::default()
                },
                road,
                tools: false,
                returning: false,
                wait: 6,
            });
        }
        p.state.wagons.push(w);
        self.province = Some(p);
        Ok(w)
    }
    pub(in crate::meadow) fn unload_wagons(&mut self) {
        self.land_colonies();
        self.review_region();
        self.advance_fleet();
        if self.region_independent() && matches!(self.region_tick() % 720, 0 | 240) {
            self.book_outings();
        }
        if self.region_independent() && self.region_tick() % 720 == 12 {
            self.produce_specialties();
        }
        if self.region_independent() && self.region_tick() % 120 == 15 {
            self.clear_markets();
        }
        let now = self.region_tick();
        if !self.wagons().iter().any(|w| w.due <= now) {
            return;
        }
        let mut registry = self.province.take().unwrap();
        let active = registry.state.active;
        for w in std::mem::take(&mut registry.state.wagons) {
            let rig = registry
                .state
                .traffic
                .fleet
                .iter_mut()
                .find(|r| r.carrying(w));
            if w.due <= now && rig.as_ref().is_none_or(|r| r.index + 1 == r.road.len()) {
                let buyer = if w.to == active {
                    &mut *self
                } else {
                    registry.others.get_mut(&w.to).unwrap()
                };
                if let Some(shop) = terminal(buyer, false) {
                    let e = &mut buyer.world.economy;
                    if let Some(next) = e.stock[&shop].checked_add(w.units) {
                        e.stock.insert(shop, next);
                        e.realm_in += u64::from(w.units);
                        let custodian = rig
                            .as_ref()
                            .and_then(|r| Some((r.driver?, r.vehicle.as_ref()?.team.serial)));
                        if let Some(r) = rig {
                            r.returning = true;
                            r.wait = 3;
                        }
                        if let Some((driver, serial)) = custodian {
                            registry
                                .state
                                .traffic
                                .journal
                                .push_front((w, now, shop, driver, serial));
                            registry.state.traffic.journal.truncate(64);
                        }
                        registry.state.traffic.receipts.insert(w.to, (w, now, shop));
                        buyer.undo.clear();
                        buyer.redo.clear();
                        continue;
                    }
                }
            }
            registry.state.wagons.push(w);
        }
        self.province = Some(registry);
    }
}
impl State {
    pub(super) fn valid_loads(&self, now: u64) -> bool {
        let mut receipts = std::collections::BTreeSet::new();
        if self.traffic.journal.len() > 64
            || !self
                .traffic
                .journal
                .iter()
                .all(|&(w, t, shop, driver, serial)| {
                    driver > 0
                        && serial > 0
                        && receipts.insert((w.from, w.to, w.start))
                        && self.epochs.contains_key(&w.from)
                        && self.epochs.contains_key(&w.to)
                        && w.from != w.to
                        && shop < SIZE
                        && w.start < w.due
                        && w.due <= t
                        && t <= now
                        && (1..=LOAD).contains(&w.units)
                        && w.price
                            == quote(self.size, w.from, w.to, w.start).price - 2 * (LOAD - w.units)
                })
        {
            return false;
        }
        let mut seen = std::collections::BTreeSet::new();
        self.traffic.valid(self)
            && self
                .traffic
                .receipts
                .iter()
                .all(|(&site, (w, tick, shop))| {
                    site == w.to
                        && w.from != site
                        && self.epochs.contains_key(&site)
                        && self.epochs.contains_key(&w.from)
                        && w.start < w.due
                        && w.due <= *tick
                        && *tick <= now
                        && *shop < SIZE
                        && (1..=LOAD).contains(&w.units)
                        && w.price
                            == quote(self.size, w.from, w.to, w.start).price - 2 * (LOAD - w.units)
                })
            && self.wagons.iter().all(|w| {
                w.start <= now
                    && w.from != w.to
                    && self.epochs.contains_key(&w.from)
                    && self.epochs.contains_key(&w.to)
                    && seen.insert((w.from, w.to))
                    && self.traffic.valid_wagon(*w, self.size)
            })
    }
}
#[test]
fn waybill_keeps_identity_across_loading_and_return() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.clear_markets();
    let id = c.freight_journal(to)[0]
        .split('/')
        .next()
        .unwrap()
        .to_string();
    for tick in 0..120 {
        if matches!(tick, 0 | 12 | 42 | 103) {
            c.enter_district(if tick % 3 == 0 { from } else { to })?;
            c.restore(&c.encode()?)?;
        }
        c.step();
        assert_eq!(
            c.freight_journal(from)
                .iter()
                .filter(|l| l.starts_with(&id))
                .count(),
            1
        );
    }
    assert!(c
        .freight_journal(to)
        .iter()
        .any(|l| l.starts_with(&id) && l.ends_with("delivered")));
    Ok(())
}
#[test]
fn grain_moves_once_across_a_save() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.open_province(Extent::Empire);
    let a = tile(44, 46).unwrap();
    let capital = c.district_number();
    for s in [capital, 0] {
        c.enter_district(s)?;
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..150 {
            c.step();
        }
    }
    let shop = terminal(&c, true).ok_or("no market")?;
    let e = &mut c.world.economy;
    *e.stock.get_mut(&shop).unwrap() += 500;
    e.produced += 500;
    let w = c.send_grain(capital)?;
    assert!(c.send_grain(capital).is_err());
    let data = c.encode()?;
    c.restore(&data)?;
    c.enter_district(capital)?;
    while c.region_tick() < w.due - 1 {
        c.step();
    }
    assert_eq!(c.world.economy.realm_in, 0);
    for _ in 0..12 {
        c.step();
    }
    assert_eq!(c.world.economy.realm_in, u64::from(LOAD));
    assert!(c.wagons().is_empty());
    c.restore(&c.encode()?)?;
    Ok(())
}
