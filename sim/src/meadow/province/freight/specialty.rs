//! Terrain sets the comparative advantage. Output still depends on staffed
//! farms and workshops, and farm bonuses consume the actual tools delivered.
use super::*;
use connected::Specialty;
pub(super) const CRATE: u64 = 4;
impl City {
    fn specialty(&self, site: u16) -> Specialty {
        match self.regional_resource(site) {
            Some("Grain" | "Fish") => Specialty::Grain,
            Some("Timber" | "Ore") => Specialty::Tools,
            _ => Specialty::Mixed,
        }
    }
    pub(super) fn produce_specialties(&mut self) {
        let Some(p) = self.province.as_ref() else {
            return;
        };
        let plans: Vec<_> = p
            .state
            .epochs
            .keys()
            .map(|&i| (i, self.specialty(i)))
            .collect();
        // Each destination is visited once. New dispatches in the second
        // pass only affect that destination after its decision.
        let mut inbound = BTreeMap::<u16, u64>::new();
        for rig in self.rigs().iter().filter(|r| r.tools && !r.returning) {
            *inbound.entry(rig.road.last().unwrap().0).or_default() += CRATE;
        }
        for &(site, focus) in &plans {
            let reserved = inbound.get(&site).copied().unwrap_or_default();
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
            connected::workshops(c, reserved, focus);
        }
        for &(to, role) in &plans {
            if role != Specialty::Grain
                || self.regional_city(to).unwrap().world.economy.spares >= CRATE
                || inbound.contains_key(&to)
            {
                continue;
            }
            for &(from, kind) in &plans {
                if kind == Specialty::Tools && self.send_tools(from, to) {
                    break;
                }
            }
        }
    }
    fn send_tools(&mut self, from: u16, to: u16) -> bool {
        let buyer = self.regional_city(to).unwrap();
        let seller = self.regional_city(from).unwrap();
        let payment = 3 * CRATE as i64;
        if seller.world.economy.spares < CRATE + 1
            || buyer.total.staffed[0] == 0
            || buyer
                .world
                .finance
                .available()
                .min(buyer.world.finance.cash)
                < payment
            || terminal(buyer, false).is_none()
            || terminal(seller, true).is_none()
        {
            return false;
        }
        let Some(road) = self.journey_path(from, to) else {
            return false;
        };
        let Some(driver) = seller.coachman(road[0].1, &[]) else {
            return false;
        };
        let cart = if road.len() <= 64 {
            self.draw_vehicle(from, economy::production::Good::Cart, false, None)
        } else {
            None
        };
        let Some(vehicle) = cart.or_else(|| self.checkout(from, false, false)) else {
            return false;
        };
        let mut p = self.province.take().unwrap();
        for site in [from, to] {
            let c = if p.state.active == site {
                &mut *self
            } else {
                p.others.get_mut(&site).unwrap()
            };
            if site == from {
                c.world.passengers.insert(driver);
                c.world.economy.spares -= CRATE;
            }
            let delta = if site == from { payment } else { -payment };
            c.world.finance.cash += delta;
            c.world.finance.outside -= delta;
            c.undo.clear();
            c.redo.clear();
        }
        p.state.traffic.fleet.push(Rig {
            vehicle: Some(vehicle),
            road,
            index: 0,
            teammates: Vec::new(),
            passenger: None,
            driver: Some(driver),
            sale: None,
            venue: None,
            outing: Default::default(),
            tools: true,
            returning: false,
            wait: 4,
        });
        self.province = Some(p);
        true
    }
}
#[test]
fn tool_crates_travel_without_adding_grain() -> Result<(), String> {
    let (mut city, from, to) = market::pair()?;
    city.province
        .as_mut()
        .unwrap()
        .others
        .get_mut(&from)
        .unwrap()
        .world
        .economy
        .spares = 10;
    city.total.staffed[0] = 1;
    let initial = city.world.economy.spares;
    let grain = city.world.economy.realm_in;
    assert!(city.send_tools(from, to));
    assert_eq!(city.world.economy.spares, initial);
    assert_eq!(
        city.regional_city(from).unwrap().world.economy.spares,
        10 - CRATE
    );
    for _ in 0..140 {
        city.advance_fleet();
    }
    assert!(city.rigs().is_empty());
    assert_eq!(city.world.economy.spares, initial + CRATE);
    assert_eq!(city.world.economy.realm_in, grain);
    Ok(())
}
