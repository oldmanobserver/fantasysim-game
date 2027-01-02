//! A sale removes a single trained animal from a real pasture. In transit,
//! the horse is exclusively in the handler's custody, including across saves.
use super::*;
use economy::production::{Animal, Production};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Sale {
    pub(super) animal: Animal,
    #[serde(default)]
    dispatch: Option<(Id, i64, u64)>,
    target: Id,
}
struct Offer {
    road: Vec<Node>,
    source: Id,
    target: Id,
    handler: u64,
    price: i64,
}
fn room(p: &Production, farm: Id) -> bool {
    p.herds.get(&farm).map_or(0, Vec::len) < p.space(farm)
}
impl City {
    fn horse_offer(&self, to: u16) -> Result<Offer, &'static str> {
        let from = self.district_number();
        if !self.region_independent() || self.settlement_root(from) == self.settlement_root(to) {
            return Err("Choose a different town");
        }
        let other = self.regional_city(to).ok_or("No receiving town")?;
        if self
            .rigs()
            .iter()
            .any(|r| r.sale.is_some() && r.road.last().unwrap().0 == to)
        {
            return Err("Delivery already reserved");
        }
        let seller = &self.world.economy.production;
        let buyer = &other.world.economy.production;
        let source = seller
            .farms
            .keys()
            .copied()
            .find(|&i| seller.spare_horses(i) > 0 && self.staffed(i) && self.door(i).is_some())
            .ok_or("No trained horse on a staffed farm")?;
        let target = buyer
            .farms
            .keys()
            .copied()
            .find(|&i| room(buyer, i) && other.staffed(i) && other.door(i).is_some())
            .ok_or("No spare destination pasture")?;
        let depot = self.door(source).unwrap();
        let handler = self.coachman(depot, &[]).ok_or("No handler available")?;
        let road = self
            .route((from, depot), (to, other.door(target).unwrap()))
            .ok_or("No connected road")?;
        let price = 60 + (road.len() / 15) as i64;
        if other
            .world
            .finance
            .available()
            .min(other.world.finance.cash)
            < price
        {
            return Err("Buyer lacks funds");
        }
        Ok(Offer {
            road,
            source,
            target,
            handler,
            price,
        })
    }
    /// Only paid sales in a handler's custody for this district.
    pub fn horse_sale_in_progress(&self) -> bool {
        let here = self.district_number();
        self.rigs().iter().any(|r| {
            r.sale.is_some()
                && (r.road.first().is_some_and(|s| s.0 == here)
                    || r.road.last().is_some_and(|s| s.0 == here))
        })
    }
    pub fn horse_quote(&self, to: u16) -> Result<i64, &'static str> {
        self.horse_offer(to).map(|a| a.price)
    }
    pub fn sell_horse(&mut self, to: u16) -> Result<(), &'static str> {
        let Offer {
            road,
            source,
            target,
            handler,
            price,
        } = self.horse_offer(to)?;
        let before = self.world.economy.production.herds[&source].clone();
        let animal = self
            .world
            .economy
            .production
            .take_horse(source)
            .ok_or("No horse available")?;
        let Some(vehicle) = self.checkout(self.district_number(), false, false) else {
            self.world.economy.production.herds.insert(source, before);
            return Err("No available wagon team");
        };
        self.world.passengers.insert(handler);
        let dispatch = Some((source, price, self.region_tick()));
        let p = self.province.as_mut().unwrap();
        let buyer = p.others.get_mut(&to).unwrap();
        buyer.world.finance.cash -= price;
        buyer.world.finance.outside += price;
        self.world.finance.cash += price;
        self.world.finance.outside -= price;
        self.undo.clear();
        self.redo.clear();
        buyer.undo.clear();
        buyer.redo.clear();
        p.state.traffic.fleet.push(Rig {
            vehicle: Some(vehicle),
            road,
            index: 0,
            teammates: Vec::new(),
            passenger: None,
            driver: Some(handler),
            sale: Some(Sale {
                animal,
                target,
                dispatch,
            }),
            outing: Default::default(),
            venue: None,
            tools: false,
            returning: false,
            wait: 3,
        });
        Ok(())
    }
    pub(super) fn accept_horse(&mut self, r: &mut Rig) {
        let Some(Sale {
            target,
            animal,
            dispatch,
        }) = r.sale.take()
        else {
            return;
        };
        let town = r.current().0;
        let c = if town == self.district_number() {
            self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&town)
                .unwrap()
        };
        let p = &mut c.world.economy.production;
        if let Err(animal) = p.receive_animal(target, animal) {
            r.sale = Some(Sale {
                animal,
                target,
                dispatch,
            });
            return;
        }
        c.undo.clear();
        c.redo.clear();
        r.returning = true;
        r.wait = 3;
    }
}
#[test]
fn no_horse_trading_without_breeders() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.enter_district(from)?;
    let before = c.encode()?;
    assert!(c.sell_horse(to).is_err());
    assert_eq!(before, c.encode()?);
    Ok(())
}
#[test]
fn discovery_full_barn_holds_horse_until_a_space_opens() -> Result<(), String> {
    use economy::production::{Holding, Species};
    let (mut c, from, to) = market::pair()?;
    let target = *c
        .world
        .economy
        .production
        .farms
        .keys()
        .next()
        .unwrap_or(&20);
    let animal = Animal {
        serial: 1,
        species: Species::Horse,
        origin: 5,
        age: 920,
        health: 99,
        female: false,
        training: 62,
        nursing: 0,
    };
    let r = Rig {
        vehicle: None,
        road: vec![(from, SIDE - 1), (to, 0)],
        index: 1,
        teammates: Vec::new(),
        passenger: None,
        driver: Some(1),
        sale: Some(Sale {
            animal: animal.clone(),
            dispatch: Some((9, 64, 0)),
            target,
        }),
        outing: Default::default(),
        venue: None,
        tools: false,
        returning: false,
        wait: 0,
    };
    assert!(!c.horse_sale_in_progress());
    c.province.as_mut().unwrap().state.traffic.fleet.push(r);
    assert!(c.horse_sale_in_progress());
    let mut r = c
        .province
        .as_mut()
        .unwrap()
        .state
        .traffic
        .fleet
        .pop()
        .unwrap();
    c.world.economy.production.farms.remove(&target);
    c.accept_horse(&mut r);
    assert!(r.sale.is_some() && !r.returning);
    c.world.economy.production.farms.insert(
        target,
        Holding {
            fields: 0,
            garden: 0,
            barn: 1,
            pasture: 3,
            orchard: 0,
            paths: 0,
        },
    );
    c.accept_horse(&mut r);
    c.accept_horse(&mut r);
    assert!(r.sale.is_none() && r.returning);
    assert_eq!(c.world.economy.production.herds[&target], vec![animal]);
    Ok(())
}

impl Sale {
    pub(super) fn invoice(&self, now: u64) -> String {
        let mut line = format!(
            "Horse {} / bred at {} / to {}",
            self.animal.serial, self.animal.origin, self.target
        );
        if let Some((source, cost, tick)) = self.dispatch {
            line.push_str(&format!(
                " / farm {source} / {cost} crowns / {} min",
                now.saturating_sub(tick).saturating_mul(2)
            ));
        }
        line
    }
}
#[test]
fn phase402_horse_waybill_retains_ranch_and_elapsed_time() -> Result<(), String> {
    let sale = Sale {
        animal: Animal {
            serial: 7,
            species: economy::production::Species::Horse,
            origin: 5,
            age: 920,
            health: 99,
            female: false,
            training: 62,
            nursing: 0,
        },
        target: 12,
        dispatch: Some((9, 64, 80)),
    };
    let data = serde_json::to_vec(&sale).map_err(|e| e.to_string())?;
    let after: Sale = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    assert_eq!(
        after.invoice(140),
        "Horse 7 / bred at 5 / to 12 / farm 9 / 64 crowns / 120 min"
    );
    no_horse_trading_without_breeders()?;
    discovery_full_barn_holds_horse_until_a_space_opens()
}
