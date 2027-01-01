//! Seasonal day labour. The visitor keeps the original household and passport.
//! A late, closed or already filled post cannot pay or gain labour.
use super::*;
use passengers::Outing;
impl City {
    fn harvest_offer(&self, site: Id) -> Option<i64> {
        let w = &self.world;
        if !w.enterprises.hiring
            || !w.enterprises.open(site)
            || !w.society.open(site)
            || !w
                .lots
                .get(&site)
                .is_some_and(|l| l.kind == Farms && l.built())
            || w.economy
                .residents
                .values()
                .filter(|r| r.job == Some(site))
                .count()
                >= self.job_limit(site)
        {
            return None;
        }
        let employer = w.finance.firms.get(&site)?;
        let wage = ((employer.bid + w.enterprises.base_wage(site, Farms)) / 2).max(1);
        (employer.cash >= wage).then_some(wage)
    }
    pub(in crate::meadow::province::freight) fn book_shift(&mut self, from: u16, to: u16) -> bool {
        let Some(home) = self.regional_city(from) else {
            return false;
        };
        let Some(host) = self.regional_city(to) else {
            return false;
        };
        if !home.world.society.permits_migration() || !host.world.society.permits_migration() {
            return false;
        }
        let Some((wage, site, door)) = host
            .world
            .finance
            .firms
            .keys()
            .filter_map(|&site| {
                if self.rigs().iter().any(|r| {
                    r.venue == Some(site)
                        && r.road.last().unwrap().0 == to
                        && matches!(r.outing, Outing::Harvest)
                }) {
                    return None;
                }
                Some((host.harvest_offer(site)?, site, host.door(site)?))
            })
            .max()
        else {
            return false;
        };
        let Some((&id, resident)) = home.world.economy.residents.iter().find(|&(&id, r)| {
            r.job.is_none()
                && r.at == r.next
                && home.door(r.home) == Some(r.at)
                && !r.shopping
                && r.basket == 0
                && !r.leisure
                && !r.blocked
                && home.can_work(id, r.ancestry)
                && !home.on_duty(id)
                && !home.recovering(id)
                && !home.riding(id)
                && !home.carrying_goods(id)
                && home.institution_job(id).is_none()
                && home
                    .world
                    .finance
                    .households
                    .get(&r.home)
                    .is_some_and(|a| a.cash > a.emergency_due)
        }) else {
            return false;
        };
        let Some(road) = self.route((from, resident.at), (to, door)) else {
            return false;
        };
        let fare = 1 + (road.len() - 1) as i64 / 30;
        if fare >= wage || host.minute() as usize + road.len() * 2 + 120 > 1020 {
            return false;
        }
        let house = resident.home;
        let Some(driver) = home.coachman(resident.at, &[id]) else {
            return false;
        };
        // A seasonal contract buys a ticket. It cannot buy a new private coach.
        if home.world.finance.households[&house].cash
            - home.world.finance.households[&house].emergency_due
            < fare
        {
            return false;
        }
        let Some(vehicle) = self.checkout(from, true, false) else {
            return false;
        };
        let c = if from == self.district_number() {
            &mut *self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&from)
                .unwrap()
        };
        c.world.finance.households.get_mut(&house).unwrap().cash -= fare;
        c.world.finance.cash += fare;
        c.world.passengers.extend([id, driver]);
        c.undo.clear();
        c.redo.clear();
        self.province
            .as_mut()
            .unwrap()
            .state
            .traffic
            .fleet
            .push(Rig {
                vehicle: Some(vehicle),
                road,
                index: 0,
                teammates: vec![],
                passenger: Some(id),
                driver: Some(driver),
                sale: None,
                outing: Outing::Harvest,
                venue: Some(site),
                tools: false,
                returning: false,
                wait: 4,
            });
        true
    }
    pub(in crate::meadow::province::freight) fn finish_shift(&mut self, r: &Rig) {
        let (Some(site), Some(id)) = (r.venue, r.passenger) else {
            return;
        };
        let home = r.road[0].0;
        let host = r.current().0;
        let Some(c) = self.regional_city(home) else {
            return;
        };
        let Some(person) = c.world.economy.residents.get(&id) else {
            return;
        };
        if !c.riding(id) || person.job.is_some() {
            return;
        }
        let house = person.home;
        let town = self.regional_city(host).unwrap();
        let Some(wage) = town.harvest_offer(site) else {
            return;
        };
        if !c.world.finance.households.contains_key(&house)
            || town.door(site) != Some(r.current().1)
            || town.minute() > 1020
        {
            return;
        }
        let town = if host == self.district_number() {
            &mut *self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&host)
                .unwrap()
        };
        let jobs = town
            .world
            .economy
            .production
            .tended
            .entry(site)
            .or_default();
        *jobs = jobs.saturating_add(6 * 60).min(720);
        let firm = town.world.finance.firms.get_mut(&site).unwrap();
        firm.cash -= wage;
        firm.wages += wage;
        town.world.finance.outside += wage;
        town.undo.clear();
        town.redo.clear();
        let c = if home == self.district_number() {
            &mut *self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&home)
                .unwrap()
        };
        let a = c.world.finance.households.get_mut(&house).unwrap();
        a.cash += wage;
        a.wages += wage;
        c.world.finance.outside -= wage;
        c.undo.clear();
        c.redo.clear();
    }
}
#[test]
fn real_commuter_earns_only_after_attendance() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    let site = *c
        .world
        .lots
        .keys()
        .find(|&&id| {
            c.world.lots[&id].kind == Farms
                && c.root(id) == id
                && c.door(id).is_some()
                && c.world.lots[&id].built()
        })
        .unwrap();
    c.world.finance.firms.entry(site).or_default();
    c.world.enterprises.hiring = true;
    c.world.finance.firms.get_mut(&site).unwrap().cash = 100;
    for r in c.world.economy.residents.values_mut() {
        if r.job == Some(site) {
            r.job = None;
        }
    }
    let host = c.world.finance.firms[&site].cash;
    let source = c.province.as_mut().unwrap().others.get_mut(&from).unwrap();
    for r in source.world.economy.residents.values_mut() {
        r.job = None;
        r.shopping = false;
        r.leisure = false;
        r.basket = 0;
        r.blocked = false;
        source
            .world
            .finance
            .households
            .entry(r.home)
            .or_default()
            .cash = 20;
    }
    let doors: Vec<_> = source
        .world
        .economy
        .residents
        .iter()
        .map(|(&id, r)| (id, source.door(r.home).unwrap()))
        .collect();
    for (id, d) in doors {
        let r = source.world.economy.residents.get_mut(&id).unwrap();
        r.at = d;
        r.next = d;
    }
    assert!(c.book_shift(from, to));
    let r = &c.rigs()[0];
    let id = r.passenger.unwrap();
    let home = c.regional_city(from).unwrap().world.economy.residents[&id].home;
    let paid = |c: &City| c.regional_city(from).unwrap().world.finance.households[&home].cash;
    let before = paid(&c);
    assert_eq!(c.rigs().iter().filter(|r| r.venue == Some(site)).count(), 1);
    assert_eq!(c.world.finance.firms[&site].cash, host);
    for _ in 0..200 {
        c.advance_fleet();
        if paid(&c) > before {
            break;
        }
    }
    assert!(paid(&c) > before);
    assert_eq!(paid(&c) - before, host - c.world.finance.firms[&site].cash);
    Ok(())
}
