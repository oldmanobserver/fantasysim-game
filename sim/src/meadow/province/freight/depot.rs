//! Dispatch draws on finite authored stock or an actual vehicle lot and a trained horse.
use super::*;
use economy::production::{Animal, Good, Species};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Conveyance {
    pub(super) private: bool,
    pub(super) covered: bool,
    pub(super) rescue: Option<(u64, usize, bool)>,
    #[serde(default)]
    pub(super) recalled: bool,
    pub(super) body: Good,
    pub(super) builder: Id,
    #[serde(default)]
    pub(super) title: Option<Box<economy::production::BuildTrace>>,
    pub(super) owner: Id,
    pub(super) team: Animal,
    pub(super) remaining: u32,
    pub(super) barge: bool,
    pub(super) fodder: u16,
    #[serde(default)]
    pub(super) care_due: u64,
    #[serde(default)]
    pub(super) water: u16,
    pub(super) rest_until: u64,
}
impl Conveyance {
    pub(super) fn class(&self) -> &'static str {
        if self.private {
            "Carriage"
        } else if self.barge {
            "River wagon"
        } else if self.covered {
            "Covered wagon"
        } else if self.body == Good::Cart {
            "Farm cart"
        } else if self.body == Good::Coach {
            "Stagecoach"
        } else {
            "Freight wagon"
        }
    }
    pub(super) fn seats(&self) -> usize {
        if self.body != Good::Coach {
            0
        } else if self.private {
            2
        } else {
            7
        }
    }
    // Rated kg and usable litres. A canopy displaces space. A worn team cannot take max payload.
    pub(super) fn rating(&self) -> (u32, u32) {
        let (kg, volume) = match self.body {
            Good::Cart => (180, 360),
            Good::Wagon => (400, if self.covered { 800 } else { 1000 }),
            _ => (0, 0),
        };
        (kg * u32::from(self.team.health) / 100, volume)
    }
    pub(super) fn pieces(&self, g: Good) -> u32 {
        let (kg, l) = self.rating();
        let (mass, volume) = match g {
            Good::Timber => (30, 220),
            Good::Iron => (35, 25),
            _ => (40, 90),
        };
        (kg / mass).min(l / volume)
    }
    fn hold(&self, now: u64, hay: bool) -> Option<String> {
        if !self.team.ready() {
            Some("Horse needs care or training".into())
        } else if !self.sound() {
            Some("Check vehicle and title".into())
        } else if self.rest_until > now {
            Some(format!("Rest / {} ticks", self.rest_until - now))
        } else if self.fodder == 0 && !hay {
            Some("No hay in yard or on board".into())
        } else {
            None
        }
    }
    pub(super) fn sound(&self) -> bool {
        self.team.ready()
            && self.team.origin < SIZE
            && self.owner < SIZE
            && self.builder < SIZE
            && self.title.as_ref().is_none_or(|t| t.valid())
            && matches!(self.body, Good::Coach | Good::Wagon | Good::Cart)
            && (!self.private || self.body == Good::Coach)
            && (!self.covered || self.body == Good::Wagon)
            && (!self.barge || self.body == Good::Wagon)
            && (!self.recalled || self.rescue.is_some_and(|(_, _, back)| back))
            && self.remaining <= 4096
    }
}
impl City {
    // Only the scenario editor and existing league towns include a starting depot.
    pub(in crate::meadow) fn author_depot(&mut self, at: Id) {
        if self.world.creator.depot_authored {
            return;
        }
        self.world.creator.depot_authored = true;
        for (body, barge) in [
            (Good::Coach, false),
            (Good::Coach, false),
            (Good::Wagon, false),
            (Good::Wagon, true),
        ] {
            self.world.creator.depot.push(Conveyance {
                private: false,
                covered: false,
                rescue: None,
                recalled: false,
                body,
                builder: at,
                title: None,
                owner: at,
                team: Animal {
                    serial: (u64::from(self.district_number()) << 48)
                        | (1 << 47)
                        | self.world.creator.depot.len() as u64,
                    species: Species::Horse,
                    origin: at,
                    age: 1000,
                    health: 100,
                    female: false,
                    training: 60,
                    nursing: 0,
                },
                remaining: 4096,
                fodder: 8,
                care_due: 0,
                water: 8,
                rest_until: 0,
                barge,
            });
        }
    }
    pub fn yard_report(&self, site: u16) -> Vec<String> {
        let Some(c) = self.regional_city(site) else {
            return vec![];
        };
        let p = &c.world.economy.production;
        let hay = p
            .available_lots()
            .any(|l| l.good == Good::Hay && l.units > 0);
        let now = self.region_tick();
        c.world
            .creator
            .depot
            .iter()
            .flat_map(|v| {
                [
                    format!(
                        "{} / horse #{} / {}",
                        v.class(),
                        v.team.serial,
                        v.hold(now, hay).unwrap_or_else(|| "Rig ready".into())
                    ),
                    format!(
                        "Horse from {} / built at {}",
                        c.street_address(v.team.origin),
                        c.street_address(v.builder)
                    ),
                ]
            })
            .collect()
    }
    pub(super) fn checkout(&mut self, from: u16, coach: bool, barge: bool) -> Option<Conveyance> {
        self.draw_vehicle(
            from,
            if coach { Good::Coach } else { Good::Wagon },
            barge,
            None,
        )
    }
    pub(super) fn draw_vehicle(
        &mut self,
        from: u16,
        body: Good,
        barge: bool,
        private: Option<Id>,
    ) -> Option<Conveyance> {
        let now = self.region_tick();
        let c = if self.district_number() == from {
            self
        } else {
            self.province.as_mut()?.others.get_mut(&from)?
        };

        let yard = &mut c.world.creator.depot;
        let p = &mut c.world.economy.production;
        // Eligibility is based on free lots, but dispatch order uses the first
        // historical lot at each site (including reserved or in-transit lots).
        let mut stock = BTreeMap::<(Id, Good), u32>::new();
        for l in p.available_lots().filter(|l| {
            l.good == Good::Hay
                || l.good == body
                || l.good == Good::Tack
                || (barge && l.good == Good::Boards)
        }) {
            *stock.entry((l.place, l.good)).or_default() += u32::from(l.units);
        }
        let site = |g| {
            p.lots
                .values()
                .find(|l| l.good == g && stock.get(&(l.place, g)).is_some_and(|&n| n > 0))
                .map(|l| l.place)
        };
        let hay = site(Good::Hay);
        if let Some(i) = yard.iter().position(|v| {
            v.body == body
                && (if v.private { Some(v.owner) } else { None }) == private
                && v.barge == barge
                && v.hold(now, hay.is_some()).is_none()
        }) {
            if yard[i].fodder > 0 {
                yard[i].fodder -= 1;
            } else if !p.take_goods(hay?, Good::Hay, 1) {
                return None;
            }
            yard[i].care_due = now.saturating_add(720);
            return Some(yard.remove(i));
        }
        if private.is_some() {
            return None;
        }
        let hay = hay?;
        let place = site(body)?;
        let (builder, title) = p.body_lot(place, body)?;
        let tack = site(Good::Tack)?;
        let hull = if barge {
            Some(site(Good::Boards).filter(|&i| stock[&(i, Good::Boards)] >= 12)?)
        } else {
            None
        };
        let farm = p.farms.keys().find(|&&f| p.spare_horses(f) > 0).copied()?;
        let mut trial = p.clone();
        let team = trial.take_horse(farm)?;
        if !trial.take_goods(hay, Good::Hay, 1)
            || !trial.take_goods(place, body, 1)
            || !trial.take_goods(tack, Good::Tack, 1)
            || hull.is_some_and(|h| !trial.take_goods(h, Good::Boards, 12))
        {
            return None;
        }
        *p = trial;
        Some(Conveyance {
            private: false,
            covered: false,
            rescue: None,
            recalled: false,
            body,
            owner: place,
            builder,
            title,
            team,
            remaining: 4096,
            fodder: 0,
            care_due: now.saturating_add(720),
            water: 0,
            rest_until: 0,
            barge,
        })
    }
}
#[test]
fn fleet_load_envelope() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    let mut v = c.checkout(from, false, false).unwrap();
    assert_eq!(v.pieces(Good::Timber), 4);
    assert!(v.pieces(Good::Grain) >= LOAD);
    assert_eq!(v.seats(), 0);
    v.covered = true;
    assert_eq!(v.pieces(Good::Timber), 3);
    let mut coach = c.checkout(from, true, false).unwrap();
    assert_eq!(coach.seats(), 7);
    assert_eq!(coach.pieces(Good::Timber), 0);
    coach.private = true;
    assert_eq!(coach.seats(), 2);
    Ok(())
}
#[test]
fn a_vehicle_cannot_be_checked_out_twice() -> Result<(), String> {
    let (mut city, from, _) = market::pair()?;
    let first = city.checkout(from, false, false).unwrap();
    assert!(city.checkout(from, false, false).is_none());
    city.restore(&city.encode()?)?;
    assert!(city.checkout(from, false, false).is_none());
    city.enter_district(from)?;
    city.world.creator.depot.push(first.clone());
    let mut expected = first;
    expected.fodder -= 1;
    assert_eq!(city.checkout(from, false, false), Some(expected));
    Ok(())
}

#[test]
fn rest_and_fodder_gate_a_second_departure() -> Result<(), String> {
    let (mut city, from, _) = market::pair()?;
    let mut team = city.checkout(from, false, false).unwrap();
    team.rest_until = city.region_tick() + 5;
    city.enter_district(from)?;
    city.world.creator.depot.push(team);
    assert!(city
        .yard_report(from)
        .iter()
        .any(|s| s.contains("Rest / 5")));
    assert!(city.checkout(from, false, false).is_none());
    for _ in 0..5 {
        city.step();
    }
    let mut v = city.checkout(from, false, false).unwrap();
    v.fodder = 0;
    city.world.creator.depot.push(v);
    assert!(city.yard_report(from).iter().any(|s| s.contains("No hay")));
    assert!(city.checkout(from, false, false).is_none());
    Ok(())
}

impl City {
    // A weather or queue delay can spend a full extra day at the host town.
    // Use stores on board first, then buy a matched ration from one staffed yard.
    pub(super) fn tend_rig(&mut self, r: &mut Rig) -> bool {
        let now = self.region_tick();
        let (site, gate) = r.current();
        let home = r.road[0].0;
        let Some(v) = r.vehicle.as_mut() else {
            return true;
        };
        if v.care_due == 0 {
            v.care_due = now.saturating_add(720);
        }
        if now < v.care_due {
            return true;
        }
        let food = v.fodder == 0;
        let water = v.water == 0;
        let cost = i64::from(food) + i64::from(water);
        if cost > 0 {
            let account = &self.regional_city(home).unwrap().world.finance;
            if account.cash.min(account.available()) < cost {
                return false;
            }
            let town = self.regional_city(site).unwrap();
            let p = &town.world.economy.production;
            let supplier = town.world.finance.firms.keys().copied().find(|&s| {
                town.staffed(s)
                    && town.district(s) == Some(town.network[gate as usize])
                    && (!food || p.available(s, Good::Hay) > 0)
                    && (!water || p.available(s, Good::Water) > 0)
            });
            let Some(lot) = supplier else {
                return false;
            };
            let c = if site == self.district_number() {
                &mut *self
            } else {
                self.province
                    .as_mut()
                    .unwrap()
                    .others
                    .get_mut(&site)
                    .unwrap()
            };
            let p = &mut c.world.economy.production;
            if food {
                assert!(p.take_goods(lot, Good::Hay, 1));
            }
            if water {
                assert!(p.take_goods(lot, Good::Water, 1));
            }
            let seller = c.world.finance.firms.get_mut(&lot).unwrap();
            seller.cash += cost;
            seller.sales += cost;
            c.world.finance.outside -= cost;
            let payer = if home == self.district_number() {
                &mut *self
            } else {
                self.province
                    .as_mut()
                    .unwrap()
                    .others
                    .get_mut(&home)
                    .unwrap()
            };
            payer.world.finance.cash -= cost;
            payer.world.finance.outside += cost;
        }
        v.fodder = v.fodder.saturating_sub(1);
        v.water = v.water.saturating_sub(1);
        v.care_due = now.saturating_add(720);
        v.team.health = v.team.health.saturating_add(1).min(100);
        r.wait = r.wait.max(6);
        true
    }
    pub(in crate::meadow) fn move_vehicle_titles(&mut self, old: Id, new: Id) {
        let town = self.district_number();
        let away = self
            .province
            .iter_mut()
            .flat_map(|p| p.state.traffic.fleet.iter_mut())
            .filter(|r| r.road.first().is_some_and(|n| n.0 == town))
            .filter_map(|r| r.vehicle.as_mut());
        for v in self.world.creator.depot.iter_mut().chain(away) {
            if v.owner == old && !v.private {
                v.owner = new;
            }
        }
    }
    pub(in crate::meadow) fn business_fleet(&self, site: Id) -> usize {
        let town = self.district_number();
        let away = self
            .rigs()
            .iter()
            .filter(|r| r.road.first().is_some_and(|n| n.0 == town))
            .filter_map(|r| r.vehicle.as_ref());
        self.world
            .creator
            .depot
            .iter()
            .chain(away)
            .filter(|v| !v.private && v.owner == site)
            .count()
    }
    pub fn fleet_summary(&self, site: u16) -> Option<String> {
        let c = self.regional_city(site)?;
        let stock = &c.world.creator.depot;
        let resting = stock
            .iter()
            .filter(|v| v.rest_until > self.region_tick())
            .count();
        let traveling = self.rigs().iter().filter(|r| r.road[0].0 == site).count();
        let horses = c
            .world
            .economy
            .production
            .farms
            .keys()
            .map(|&farm| c.world.economy.production.spare_horses(farm))
            .sum::<usize>();
        Some(format!(
            "Yard {} / resting {resting} / away {traveling} / farm teams {horses}",
            stock.len()
        ))
    }
}
#[test]
fn away_care_is_finite_and_once_per_day() -> Result<(), String> {
    let (mut c, _, _) = market::pair()?;
    c.clear_markets();
    let mut r = c.rigs()[0].clone();
    r.index = r.road.len() - 1;
    let now = c.region_tick();
    let v = r.vehicle.as_mut().unwrap();
    v.care_due = now;
    v.water = 1;
    v.fodder = 1;
    assert!(c.tend_rig(&mut r));
    let fed = r.vehicle.clone();
    assert!(c.tend_rig(&mut r));
    assert_eq!(r.vehicle, fed);
    let v = r.vehicle.as_mut().unwrap();
    assert_eq!((v.water, v.fodder), (0, 0));
    v.care_due = now;
    c.world.finance.cash = 0;
    c.world.economy.production = Default::default();
    assert!(!c.tend_rig(&mut r));
    assert_eq!(r.vehicle.as_ref().unwrap().care_due, now);
    Ok(())
}
#[test]
fn team_custody_survives_switch_and_rejects_duplicate() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let line = c.fleet_summary(from).unwrap();
    assert!(line.contains("away 1"));
    c.enter_district(from)?;
    c.restore(&c.encode()?)?;
    assert_eq!(line, c.fleet_summary(from).unwrap());
    c.world
        .creator
        .depot
        .push(c.rigs()[0].vehicle.clone().unwrap());
    let bytes = c.encode()?;
    assert!(c.restore(&bytes).is_err());
    Ok(())
}

impl City {
    pub(super) fn passenger_carriage(
        &mut self,
        from: u16,
        house: Id,
        legs: usize,
    ) -> Option<Conveyance> {
        let town = self.regional_city(from)?;
        let fare = 1 + legs as i64 / 30;
        let buyer = town
            .world
            .finance
            .households
            .get(&house)
            .map_or(0, |a| (a.cash - a.emergency_due).max(0));
        if buyer < fare {
            return None;
        }
        let owns = town
            .world
            .creator
            .depot
            .iter()
            .any(|v| v.private && v.owner == house);
        let listed = town
            .world
            .creator
            .depot
            .iter()
            .filter(|v| v.body == Good::Coach && !v.private)
            .count()
            > 1;
        let buy = !owns && listed && buyer >= fare + 600;
        let mut v = if owns && buyer >= fare {
            self.draw_vehicle(from, Good::Coach, false, Some(house))
                .or_else(|| self.checkout(from, true, false))?
        } else {
            self.checkout(from, true, false)?
        };
        {
            let c = if self.district_number() == from {
                self
            } else {
                self.province.as_mut()?.others.get_mut(&from)?
            };
            let f = &mut c.world.finance;
            let charge = if buy { 200 + fare } else { fare };
            f.households.get_mut(&house)?.cash -= charge;
            f.cash += fare;
            if buy {
                if let Some(workshop) = f.firms.get_mut(&v.owner) {
                    workshop.cash += 200;
                    workshop.sales += 200;
                } else {
                    f.cash += 200;
                }
                v.private = true;
                v.owner = house;
            }
        }
        Some(v)
    }
    pub(super) fn fit_canopy(&mut self, team: &mut Conveyance) {
        if team.covered {
            return;
        }
        let p = &mut self.world.economy.production;
        let cloth = p
            .lots
            .values()
            .find(|l| l.good == Good::Cloth && p.available(l.place, Good::Cloth) >= 2)
            .map(|l| l.place);
        if let Some(site) = cloth {
            team.covered = p.take_goods(site, Good::Cloth, 2);
        }
    }
}
#[test]
fn return_ticket_debits_only_uncommitted_funds() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.enter_district(from)?;
    let h = c.world.economy.residents.values().next().unwrap().home;
    let a = c.world.finance.households.entry(h).or_default();
    a.cash = 5;
    a.emergency_due = 4;
    let balance = c.world.finance.cash;
    let teams = c.world.creator.depot.len();
    assert!(c.passenger_carriage(from, h, 45).is_none());
    assert_eq!(teams, c.world.creator.depot.len());
    c.world
        .finance
        .households
        .get_mut(&h)
        .unwrap()
        .emergency_due = 3;
    let v = c.passenger_carriage(from, h, 45).unwrap();
    assert!(!v.private);
    assert_eq!(c.world.finance.cash, balance + 2);
    assert_eq!(c.world.finance.households[&h].cash, 3);
    Ok(())
}
#[test]
fn private_owner_pays_and_public_cannot_rebook_the_carriage() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.enter_district(from)?;
    let house = c.world.economy.residents.values().next().unwrap().home;
    let a = c.world.finance.households.entry(house).or_default();
    a.cash = 900;
    let v = c.passenger_carriage(from, house, 30).unwrap();
    assert!(v.private && v.owner == house);
    assert_eq!(c.world.finance.households[&house].cash, 698);
    c.world.creator.depot.push(v);
    assert!(!c.checkout(from, true, false).unwrap().private);
    assert!(c.checkout(from, true, false).is_none());
    assert!(c.passenger_carriage(from, house, 30).unwrap().private);
    assert_eq!(c.world.finance.households[&house].cash, 696);
    Ok(())
}
