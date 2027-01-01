//! First failing invariant at the current simulation tick. Run after each
//! step of a replay to retain the earliest fault without changing the save.
use super::*;
use std::collections::BTreeSet;

impl City {
    /// Inspect active settlement and regional traffic. A blocked home is
    /// reported as an access problem, even if the closure was deliberate.
    pub fn integrity_warning(&self) -> Option<String> {
        let map = self.district_number();
        let fault = |event: &str, owner: String| {
            Some(format!(
                "map {map} / tick {} / {owner} / {event}",
                self.world.ticks
            ))
        };
        let e = &self.world.economy;
        if let Some(c) = &self.world.camp {
            if let Some(id) = c.people.keys().find(|i| e.residents.contains_key(i)) {
                return fault("duplicate person", format!("person {id}"));
            }
        }
        for (id, r) in &e.residents {
            if r.shopping && r.leisure {
                return fault("conflicting schedule", format!("person {id}"));
            }
            if !self.world.lots.contains_key(&r.home) || self.door(r.home).is_none() {
                return fault(
                    "home inaccessible",
                    format!("home {} / person {id}", r.home),
                );
            }
        }
        if !e.conserved() {
            return fault("meal balance", "food ledger".into());
        }
        let f = &self.world.finance;
        if i128::from(f.net) != i128::from(f.revenue) - i128::from(f.spending) {
            return fault("payment imbalance", "treasury".into());
        }
        let mut serials = BTreeSet::new();
        for (&site, animals) in &e.production.herds {
            for a in animals {
                if !e.production.farms.contains_key(&site) {
                    return fault(
                        "orphan animal",
                        format!("farm {site} / animal {}", a.serial),
                    );
                }
                if !serials.insert(a.serial) {
                    return fault("duplicate animal", format!("animal {}", a.serial));
                }
            }
        }
        for (&site, h) in &e.production.farms {
            let area = self
                .world
                .plots
                .get(&site)
                .map_or(0, |p| u32::from(p.width) * u32::from(p.depth));
            if [h.fields, h.garden, h.barn, h.pasture, h.orchard, h.paths]
                .into_iter()
                .map(u32::from)
                .sum::<u32>()
                > area
            {
                return fault("oversubscribed land", format!("farm {site}"));
            }
        }
        let mut drivers = BTreeSet::new();
        for rig in self.rigs() {
            let Some(vehicle) = &rig.vehicle else {
                continue;
            };
            let Some(&(origin, _)) = rig.road.first() else {
                return fault("route missing", format!("vehicle owner {}", vehicle.owner));
            };
            let owner = format!("vehicle owner {} on {}", vehicle.owner, origin);
            let Some(id) = rig.driver else {
                return fault("missing driver", owner);
            };
            if !drivers.insert((origin, id)) {
                return fault("conflicting schedule", owner);
            }
        }
        None
    }
}
#[test]
fn faults_identify_map_tick_and_subject() -> Result<(), String> {
    let (mut city, _, _) = market::pair()?;
    city.clear_markets();
    let check = |c: &City, kind: &str| {
        let warning = c.integrity_warning().unwrap();
        assert!(warning.starts_with(&format!(
            "map {} / tick {} / ",
            c.district_number(),
            c.world.ticks
        )));
        assert!(warning.ends_with(kind), "{warning}");
    };
    assert_eq!(city.integrity_warning(), None);
    let mut bad = city.clone();
    bad.province.as_mut().unwrap().state.traffic.fleet[0].driver = None;
    check(&bad, "missing driver");
    let mut bad = city.clone();
    bad.world.finance.spending += 1;
    check(&bad, "payment imbalance");
    let mut bad = city.clone();
    bad.world.economy.produced += 1;
    check(&bad, "meal balance");
    let mut bad = city.clone();
    let r = bad.world.economy.residents.values_mut().next().unwrap();
    r.shopping = true;
    r.leisure = true;
    check(&bad, "conflicting schedule");
    let mut bad = city.clone();
    let home = bad.world.economy.residents.values().next().unwrap().home;
    let gate = bad.door(home).unwrap();
    std::sync::Arc::make_mut(&mut bad.network)[gate as usize] = SIZE;
    check(&bad, "home inaccessible");
    let site = *city
        .world
        .plots
        .keys()
        .find(|id| city.world.lots[id].kind == Farms)
        .ok_or("Missing farm")?;
    use economy::production::{Animal, Holding, Species};
    city.world
        .economy
        .production
        .farms
        .entry(site)
        .or_insert(Holding {
            fields: 0,
            garden: 0,
            barn: 1,
            pasture: 1,
            orchard: 0,
            paths: 0,
        });
    city.world
        .economy
        .production
        .herds
        .entry(site)
        .or_default()
        .push(Animal {
            serial: 900,
            species: Species::Horse,
            origin: site,
            age: 930,
            health: 99,
            female: false,
            training: 60,
            nursing: 0,
        });
    assert_eq!(city.integrity_warning(), None);
    let mut bad = city.clone();
    let e = &mut bad.world.economy.production;
    let (&site, herd) = e
        .herds
        .iter()
        .find(|(_, h)| !h.is_empty())
        .ok_or("Missing herd")?;
    let animal = herd[0].clone();
    e.herds.get_mut(&site).unwrap().push(animal);
    check(&bad, "duplicate animal");
    let mut bad = city.clone();
    bad.world.economy.production.farms.remove(&site);
    check(&bad, "orphan animal");
    let mut bad = city.clone();
    bad.world
        .economy
        .production
        .farms
        .get_mut(&site)
        .unwrap()
        .fields = u16::MAX;
    check(&bad, "oversubscribed land");
    let mut bad = city.clone();
    let mut camp = settlers::Camp::new(
        settlers::Scenario::Wilderness,
        &mut City::new_game(46, [36, 12, 16, 30, 24]),
        tile(38, 48).unwrap(),
        1,
    )?;
    let member = camp.people.pop_first().unwrap().1;
    camp.people
        .insert(*bad.world.economy.residents.keys().next().unwrap(), member);
    bad.world.camp = Some(camp);
    check(&bad, "duplicate person");
    let walk = City::house_walk([36, 12, 16, 30, 24])?;
    assert_eq!(walk.integrity_warning(), None);
    Ok(())
}
