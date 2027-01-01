//! Emergency freight follows existing roads and a surveyed last-mile trail inside
//! the receiving district. Food stays in wagon custody until camp delivery.
use super::*;
use passengers::Outing;

pub(super) fn trail(town: &City, cell: Id) -> bool {
    cell < PLANE
        && !river_tile(cell)
        && !town.world.lots.contains_key(&cell)
        && town.cart_open(cell)
        && survey::scout(town, cell, cell, town.day() as u32).is_some_and(|s| s.slope <= 40)
}
impl Rig {
    pub(super) fn accessible(&self, c: &City, cell: Id) -> bool {
        coaches::open(c, cell) || (matches!(self.outing, Outing::Aid) && trail(c, cell))
    }
}
impl City {
    pub fn send_camp_aid(&mut self, to: u16) -> Result<(), String> {
        let from = self.district_number();
        if from == to || !self.region_independent() {
            return Err("Select another town".into());
        }
        let target = self
            .regional_city(to)
            .and_then(|c| c.world.camp.as_ref())
            .filter(|c| !c.people.is_empty())
            .ok_or("No settlers waiting")?
            .site;
        if self.rigs().iter().any(|r| {
            matches!(r.outing, Outing::Aid) && r.road.last().unwrap().0 == to && !r.returning
        }) {
            return Err("Relief already dispatched".into());
        }
        let shop = terminal(self, true).ok_or("Connect a market")?;
        let gate = self.door(shop).ok_or("No market access")?;
        let road = self
            .route_to_camp((from, gate), (to, target), true)
            .ok_or("Need a continuous route to camp")?;
        let cost = i64::from(LOAD) * 2;
        if self.world.economy.stock[&shop] < LOAD + self.total.people
            || !self.world.finance.firms.contains_key(&shop)
        {
            return Err("Hold a local reserve plus eight meals".into());
        }
        if self.world.finance.available().min(self.world.finance.cash)
            < cost + 1 + (road.len() / 30) as i64
        {
            return Err("Insufficient relief budget".into());
        }
        let driver = self.coachman(gate, &[]).ok_or("No driver available")?;
        let mut v = self
            .checkout(from, false, false)
            .ok_or("Need a fed wagon team")?;
        self.fit_canopy(&mut v);
        let w = &mut self.world;
        w.passengers.insert(driver);
        *w.economy.stock.get_mut(&shop).unwrap() -= LOAD;
        w.economy.realm_out += u64::from(LOAD);
        w.finance.cash -= cost;
        let seller = w.finance.firms.get_mut(&shop).unwrap();
        seller.sales += cost;
        seller.cash += cost;
        self.province
            .as_mut()
            .unwrap()
            .state
            .traffic
            .fleet
            .push(Rig {
                vehicle: Some(v),
                road,
                index: 0,
                teammates: Vec::new(),
                passenger: None,
                driver: Some(driver),
                sale: None,
                outing: Outing::Aid,
                venue: None,
                tools: false,
                returning: false,
                wait: 6,
            });
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
    pub(super) fn deliver_relief(&mut self, r: &mut Rig) {
        let (site, cell) = r.current();
        let c = if self.district_number() == site {
            &mut *self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&site)
                .unwrap()
        };
        // A camp may relocate or establish a town while the wagon is delayed.
        // Never unload at its old address or create a second shipment.
        let camp_site = c
            .world
            .camp
            .as_ref()
            .filter(|camp| !camp.people.is_empty())
            .map(|camp| camp.site);
        let shop = if camp_site.is_none() {
            terminal(c, false)
        } else {
            None
        };
        let Some(destination) = camp_site.or_else(|| shop.and_then(|s| c.door(s))) else {
            return;
        };
        if destination != cell {
            if let Some(path) = self.route_to_camp((site, cell), (site, destination), true) {
                r.road.extend(path.into_iter().skip(1));
            }
            return;
        }
        if let Some(shop) = shop {
            let e = &mut c.world.economy;
            let Some(total) = e.stock[&shop].checked_add(LOAD).filter(|&n| n <= 1_000_000) else {
                return;
            };
            e.stock.insert(shop, total);
            e.realm_in += u64::from(LOAD);
        } else if let Some(camp) = c.world.camp.as_mut() {
            camp.stores.food += LOAD;
            if camp.winter.abandoned {
                camp.winter.abandoned = false;
                camp.winter.rescues += 1;
                camp.winter.short_days = 0;
            }
        }
        r.returning = true;
        r.wait = 6;
        c.undo.clear();
        c.redo.clear();
    }
}
#[test]
fn relief_arrives_once_after_border_reload() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.enter_district(from)?;
    while !c.world.ticks.is_multiple_of(720) {
        c.step();
    }

    let from_stock = terminal(&c, true).unwrap();
    let e = &mut c.world.economy;
    *e.stock.get_mut(&from_stock).unwrap() += 100;
    e.produced += 100;
    let mut new = City::new_game(46, [36, 12, 16, 30, 24]);
    new.world.independent = true;
    let site = tile(6, 46).unwrap();
    let mut camp = settlers::Camp::new(settlers::Scenario::Refugees, &mut new, site, 1)?;
    camp.winter.abandoned = true;
    camp.winter.short_days = 7;
    new.world.camp = Some(camp);
    let p = c.province.as_mut().unwrap();
    p.others.insert(to, new);
    p.state.epochs.insert(to, c.world.ticks);
    let meals = c.world.economy.stock[&from_stock];
    c.send_camp_aid(to)?;
    assert!(c.send_camp_aid(to).is_err());
    assert_eq!(c.world.economy.stock[&from_stock] + LOAD, meals);
    c.restore(&c.encode()?)?;
    let mut moved = c.clone();
    let new_site = tile(9, 46).unwrap();
    moved
        .province
        .as_mut()
        .unwrap()
        .others
        .get_mut(&to)
        .unwrap()
        .world
        .camp
        .as_mut()
        .unwrap()
        .site = new_site;
    let mut other = moved.clone();
    other.enter_district(to)?;
    for _ in 0..100 {
        moved.advance_fleet();
        other.advance_fleet();
    }
    other.enter_district(from)?;
    assert_eq!(other.encode()?, moved.encode()?);
    let relocated = moved
        .regional_city(to)
        .unwrap()
        .world
        .camp
        .as_ref()
        .unwrap();
    assert_eq!(relocated.stores.food, LOAD);
    assert_eq!(relocated.winter.rescues, 1);
    for _ in 0..100 {
        c.advance_fleet();
    }
    let camp = c.regional_city(to).unwrap().world.camp.as_ref().unwrap();
    assert_eq!(camp.stores.food, LOAD);
    assert!(!camp.winter.abandoned);
    assert_eq!(camp.winter.rescues, 1);
    Ok(())
}
