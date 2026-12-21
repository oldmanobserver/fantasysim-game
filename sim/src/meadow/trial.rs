use super::*;
fn at(x: i32, z: i32) -> Id {
    tile(x, z).unwrap()
}
pub fn neighborhood(seed: u32, capacity: [u32; 5]) -> City {
    let mut c = City::new(seed, capacity);
    for (x, z, u, v, k) in [
        (8, 48, 87, 48, Road),
        (29, 48, 29, 40, Stone),
        (25, 49, 69, 51, Homes),
        (34, 44, 37, 47, Farms),
        (40, 46, 41, 47, Farms),
        (56, 46, 61, 47, Commerce),
        (30, 45, 33, 47, Industry),
        (50, 46, 54, 47, Homes),
        (50, 47, 50, 47, Clinic),
        (70, 55, 78, 55, Road),
        (70, 56, 78, 58, Homes),
        (52, 47, 52, 47, School),
    ] {
        assert!(c.edit(at(x, z), at(u, v), k) > 0);
    }
    assert!(c.undo(false) && c.undo(true));
    assert_eq!(c.world.ticks, 0);
    c
}
impl City {
    pub fn run_to_cut(&mut self) -> Id {
        let cut = at(47, 48);
        for _ in 0..400 {
            self.step();
            if self
                .world
                .economy
                .deliveries
                .values()
                .any(|d| d.picked && d.at == at(44, 48))
                && self.total.people >= 100
            {
                self.edit(cut, cut, Erase);
                return cut;
            }
        }
        panic!("Freight failed to approach crossing")
    }
}

/// Replay the closed crossing twice, once through current-build storage.
pub fn working_check(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    use std::time::Instant;
    let mut live = neighborhood(seed, capacity);
    let cut = live.run_to_cut();
    let shipment = live
        .world
        .economy
        .deliveries
        .values()
        .next()
        .ok_or("No shipment")?
        .clone();
    let before = live.world.economy.receipts;
    if !shipment.blocked || live.edit(cut, cut, Erase) != 0 || live.cancel_delivery(shipment.farm) {
        return Err("Closure failed to hold picked cargo".into());
    }
    let bytes = live.encode()?;
    let mut loaded = City::new(seed, capacity);
    let start = Instant::now();
    loaded.restore(&bytes)?;
    let load_us = start.elapsed().as_micros();
    for _ in 0..100 {
        live.step();
        loaded.step();
    }
    if live.world != loaded.world
        || loaded.world.economy.deliveries.get(&shipment.farm) != Some(&shipment)
        || loaded.world.economy.receipts != before
    {
        return Err("Custody changed during outage".into());
    }
    let received = loaded.world.economy.received;
    let start = Instant::now();
    loaded.edit(cut, cut, Road);
    let mut ticks = 0;
    while loaded.world.economy.receipts == before && ticks < 100 {
        loaded.step();
        ticks += 1;
    }
    let recovery_us = start.elapsed().as_micros();
    if loaded.world.economy.receipts != before + 1
        || loaded.world.economy.received != received + u64::from(shipment.cargo)
        || loaded.edit(cut, cut, Road) != 0
    {
        return Err("Receipt mismatch".into());
    }
    live.edit(cut, cut, Road);
    for _ in 0..ticks {
        live.step();
    }
    let mut purchased = false;
    for _ in 0..200 {
        live.step();
        loaded.step();
        purchased |= loaded
            .world
            .economy
            .residents
            .values()
            .any(|r| r.shopping && r.basket > 0);
        if !loaded.world.economy.conserved() {
            return Err("Unbalanced food stock".into());
        }
    }
    let e = &loaded.world.economy;
    let isolated = &loaded.districts[&at(70, 55)];
    if !purchased
        || e.consumed <= e.starter
        || e.tools == 0
        || loaded.total.staffed.contains(&0)
        || isolated.people == 0
        || isolated.staffed != [0; 5]
        || !loaded.hungry(at(70, 56))
        || live.world != loaded.world
        || !loaded.validate_economy()
    {
        return Err("Neighborhood service, shopping or replay mismatch".into());
    }
    Ok(
        serde_json::json!({"seed":seed,"people":loaded.total.people,"isolated":isolated.people,"staffed":loaded.total.staffed,"ticks":loaded.world.ticks,"closed_ticks":100,"shipment_meals":shipment.cargo,"recovery_receipts":1,"recovery_ticks":ticks,"load_us":load_us,"recovery_us":recovery_us,"produced":e.produced,"received":e.received,"starter":e.starter,"consumed":e.consumed,"repairs":e.repairs,"conserved":true,"replay":true,"world_crc":crc32fast::hash(&loaded.encode()?)}),
    )
}
#[test]
fn working_neighborhood() {
    working_check(46, [36, 12, 16, 30, 24]).unwrap();
}

#[test]
fn round_trip_each_transfer_and_restore_developed_home() {
    let mut city = neighborhood(46, [36, 12, 16, 30, 24]);
    let mut copy = City::new(46, city.capacity);
    for _ in 0..125 {
        let bytes = city.encode().unwrap();
        copy.restore(&bytes)
            .unwrap_or_else(|e| panic!("tick {}: {e}", city.world.ticks));
        assert_eq!(copy.encode().unwrap(), bytes);
        city.step();
    }
    let yard = at(45, 51);
    let snapshot = city.encode().unwrap();
    assert_eq!(city.edit(yard, yard, Erase), 3);
    city.step();
    assert!(city.undo(false));
    assert_eq!(city.encode().unwrap(), snapshot);
    assert!(city.undo(true));
    assert!(city.undo(false));
    assert_eq!(city.encode().unwrap(), snapshot);
    assert!(city.edit(at(0, 0), at(0, 0), Road) > 0);
    assert!(!city.undo(true));
}
