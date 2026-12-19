use super::*;
use std::time::Instant;
use Order::*;

fn check(ok: bool, why: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(why.into())
    }
}
fn build(t: &mut Town, id: u8, k: Kind) -> Result<(), String> {
    t.queue(Zone(id, k))?;
    t.queue(Approve(id))?;
    t.queue(Approve(id))
}
// Minimum vertical link fixture. The stair is the only edge into the upper
// landing. Ore can arrive from that landing independent of the worker.
fn stair_trial(t: &mut Town) -> Result<(), String> {
    t.queue(Lay(58, 32, Surface::Dirt))?;
    t.step();
    let forge = Site {
        kind: Kind::Market,
        door: 32,
        worker: Some(1),
        family: None,
        phase: 2,
        held: 0,
        stone: false,
    };
    let mut ore = 0;
    let shift = |town: &Town, stock: &mut u32| {
        if !town.staffed(&forge) {
            "Missing staff"
        } else if *stock == 0 {
            "Missing ore"
        } else {
            *stock -= 1;
            "Working"
        }
    };
    t.queue(Close(45))?;
    t.step();
    ore += 1;
    check(
        shift(t, &mut ore) == "Missing staff" && ore == 1,
        "Forge consumed ore while cut off",
    )?;
    t.queue(Close(45))?;
    t.step();
    check(
        shift(t, &mut ore) == "Working" && ore == 0,
        "Forge access did not recover",
    )
}
pub fn city_verify(seed: u32, f: &Founding, dir: &Path) -> Result<serde_json::Value, String> {
    let mut t = Town::new(seed, f);
    t.queue(Trial100)?;
    t.step();
    let pop: u32 = t.city.families.iter().map(|h| h.members as u32).sum();
    t.queue(Lay(CAMP, STORE, Surface::Dirt))?;
    t.step();
    stair_trial(&mut t.clone())?;
    let start = Instant::now();
    for i in [42, 43, 67, 68, 69, 70, 72, 73] {
        build(&mut t, i, Kind::Home)?;
    }
    build(&mut t, 44, Kind::Farm)?;
    build(&mut t, 47, Kind::Market)?;
    t.step();
    let response = start.elapsed().as_micros();
    check(
        t.city.families.iter().filter(|h| h.home.is_some()).count() == 8
            && t.city.shipment.as_ref().is_some_and(|d| !d.loaded),
        "Vacancy or reservation mismatch",
    )?;
    t.step();
    let free = t.available();
    // Split the occupied east road at the cart, keeping its original tile ID.
    t.queue(Lay(63, 76, Surface::Dirt))?;
    t.queue(Zone(63, Kind::Pave))?;
    t.queue(Approve(63))?;
    t.step();
    let cargo = t.city.shipment.clone().ok_or("Missing outbound cart")?;
    check(
        cargo.tile == 63 && cargo.loaded && t.junction(63),
        "Cart or split junction missing",
    )?;
    t.queue(Sell(63))?;
    check(t.queue(Sell(63)).is_err(), "Duplicate stone sale")?;
    let stone = t.city.stone;
    t.queue(Cancel(63))?;
    t.queue(Close(62))?;
    t.step();
    check(
        t.city.stone == stone
            && t.city.timber_used == 11
            && t.available() == free + 4 - f.works[3] / 2
            && t.roads[&63].material == Surface::Dirt,
        "Invalid cancellation refund",
    )?;
    t.advance(45);
    check(
        t.city
            .shipment
            .as_ref()
            .is_some_and(|d| d.blocked && d.tile == 63 && d.units == 30 && d.loaded)
            && t.city.supplier == 210
            && t.city.stock == 0,
        "Blocked shipment lost",
    )?;
    t.save(dir)?;
    let now = Instant::now();
    let mut retry = t.load(dir)?;
    let load = now.elapsed().as_micros();
    check(t == retry, "Closure changed after load")?;
    let now = Instant::now();
    retry.queue(Close(62))?;
    retry.advance(4);
    let resume = now.elapsed().as_micros();
    check(
        retry.city.imports == 30 && retry.city.stock == 30 && retry.city.loads == 1,
        "Shipment did not arrive exactly once",
    )?;
    let now = Instant::now();
    retry.advance(356);
    let recovery = now.elapsed().as_micros();
    t.queue(Close(62))?;
    for _ in 0..30 {
        t.advance(12)
    }
    let eaten: u32 = t.city.families.iter().map(|h| h.meals).sum();
    check(
        t == retry
            && eaten == 90
            && t.city.imports == 30
            && t.city.stock + t.city.farm + eaten == t.city.harvest + t.city.imports,
        "Fast recovery or stock mismatch",
    )?;
    Ok(
        serde_json::json!({"residents":pop,"households":t.city.families.len(),"housing_orders":8,"recovered":true,"material_sale":true,"staff_recovered":true,"closure_tile":62,"cart_tile":cargo.tile,"load_us":load,"batch_response_us":response,"reopen_to_delivery_us":resume,"accelerated_356_ticks_us":recovery,"market_meals":eaten,"imported":t.city.imports,"harvest":t.city.harvest}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn population_trial() {
        let p = std::env::temp_dir().join(format!("ford-city-{}", std::process::id()));
        city_verify(46, &Founding::default(), &p).unwrap();
        fs::remove_dir_all(p).unwrap()
    }
    #[test]
    fn first_playable_checkpoint() {
        let f = Founding::default();
        let mut manifest = serde_json::to_value(&f).unwrap();
        manifest.as_object_mut().unwrap().remove("works");
        let bytes = serde_json::to_vec(&(
            1,
            46,
            manifest,
            120,
            Vec::<Commit>::new(),
            Vec::<Commit>::new(),
        ))
        .unwrap();
        let mut file = b"FO-A01".to_vec();
        file.extend(crc32fast::hash(&bytes).to_le_bytes());
        file.extend(bytes);
        let old = Town::restore(&file, 46, &f).unwrap();
        assert_eq!(old.food, 696)
    }
    #[test]
    fn claims_closure_and_identity() {
        let mut t = Town::new(46, &Founding::default());
        t.queue(Lay(CAMP, STORE, Surface::Dirt)).unwrap();
        t.queue(Zone(42, Kind::Home)).unwrap();
        assert!(t.queue(Zone(42, Kind::Home)).is_err());
        assert!(t.queue(Lay(42, 55, Surface::Dirt)).is_err());
        t.queue(Approve(42)).unwrap();
        t.queue(Close(55)).unwrap();
        assert!(t.queue(Approve(42)).is_err());
        t.step();
        let i = t.city.sites[&42].family.unwrap();
        let id = t.resident_id(i as usize * 3);
        t.queue(Favorite(i)).unwrap();
        t.queue(Close(55)).unwrap();
        t.queue(Approve(42)).unwrap();
        t.step();
        let h = &t.city.families[i as usize];
        assert!(h.favorite);
        assert_eq!(h.home, Some(42));
        assert_eq!(id, t.resident_id(i as usize * 3));
        t.queue(Close(55)).unwrap();
        t.advance(DAY);
        assert_eq!(t.city.missed, 3);
    }
}
