//! Exercise only public Free Build gestures, starting with an empty city.
use super::*;
use Build::*;
fn at(level: Id, x: i32, z: i32) -> Id {
    level * PLANE + tile(x, z).unwrap()
}

pub fn layered_town(seed: u32, capacity: [u32; 5]) -> Result<City, String> {
    let mut c = City::new(seed, capacity);
    let shared = ZoneRule {
        vertical: 2,
        ..Default::default()
    };
    let mut paint = |level, x, z, u, v, k| {
        if matches!(k, Homes | Commerce) {
            c.edit_zone(at(level, x, z), at(level, u, v), k, shared)
        } else {
            c.edit(at(level, x, z), at(level, u, v), k)
        }
    };
    paint(0, 40, 48, 56, 48, Road);
    paint(0, 43, 49, 52, 50, Homes);
    paint(0, 50, 46, 53, 47, Commerce);
    paint(0, 44, 47, 45, 47, Clinic);
    for (level, tool) in [(1, Dig), (2, Deck)] {
        let gate = at(level, 48, 48);
        c.build_layer(gate, gate, Stairs)?;
        c.build_layer(gate, gate, Lift)?;
        c.build_layer(at(level, 40, 44), at(level, 56, 51), tool)?;
        c.edit(at(level, 40, 48), at(level, 56, 48), Stone);
        c.edit_zone(at(level, 43, 49), at(level, 52, 51), Homes, shared);
    }
    c.edit(at(1, 40, 44), at(1, 43, 47), Farms);
    c.edit_zone(at(1, 50, 45), at(1, 53, 47), Industry, shared);
    c.edit(at(2, 46, 47), at(2, 46, 47), School);
    if c.world.ticks != 0 {
        return Err("Construction advanced while planning".into());
    }
    for _ in 0..70 {
        c.step();
    }
    let gate = at(3, 48, 48);
    c.build_layer(gate, gate, Stairs)?;
    c.build_layer(at(3, 43, 48), at(3, 52, 50), Loft)?;
    c.edit(at(3, 43, 48), at(3, 52, 48), Road);
    c.edit(at(3, 43, 49), at(3, 52, 50), Homes);
    for _ in 0..50 {
        c.step();
    }
    Ok(c)
}
pub fn verify_layers(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    let mut c = layered_town(seed, capacity)?;
    let mut population = [0; 4];
    for r in c.world.economy.residents.values() {
        population[floor(r.home) as usize] += 1;
    }
    if c.total.staffed.contains(&0)
        || population.contains(&0)
        || c.total.elves == 0
        || c.total.dwarves == 0
        || c.world.economy.received == 0
    {
        return Err(format!(
            "Missing layered service {population:?}, receipts {}",
            c.world.economy.receipts
        ));
    }
    let gate = at(1, 48, 48);
    let home = at(1, 46, 49);
    let surface = at(0, 46, 49);
    if c.district(home) != c.district(surface) {
        return Err("Missing passenger access".into());
    }
    c.build_layer(gate, gate, Stairs)?;
    if c.district(home) == c.district(surface)
        || c.freight_district(home) != c.freight_district(surface)
    {
        return Err("Shared closure".into());
    }
    let before = c.encode()?;
    c.build_layer(gate, gate, Lift)?;
    if c.freight_district(home) == c.freight_district(surface)
        || !c.undo(false)
        || c.encode()? != before
        || !c.undo(true)
    {
        return Err("Lift rewind failed".into());
    }
    let data = c.encode()?;
    let mut copy = City::new(seed, capacity);
    copy.restore(&data)?;
    for town in [&mut c, &mut copy] {
        for _ in 0..40 {
            town.step();
        }
        town.build_layer(gate, gate, Stairs)?;
        town.build_layer(gate, gate, Lift)?;
        for _ in 0..80 {
            town.step();
        }
    }
    if c.world != copy.world || !copy.world.economy.conserved() {
        return Err("Cross-level replay failed".into());
    }
    Ok(
        serde_json::json!({"population":population,"residents":c.total.people,"received_meals":c.world.economy.received,"stone":c.world.strata.stone,"replay":true}),
    )
}
#[test]
fn travelers_cross_without_duplicate_receipts() {
    let mut c = layered_town(46, [36, 12, 16, 30, 24]).unwrap();
    let mut pedestrian = false;
    let mut cargo = false;
    for _ in 0..200 {
        c.step();
        let ledger = &c.world.economy;
        pedestrian |= ledger
            .residents
            .values()
            .any(|r| floor(r.at) != floor(r.next));
        cargo |= ledger
            .deliveries
            .values()
            .any(|d| d.picked && floor(d.at) != floor(d.next));
        if pedestrian && cargo {
            break;
        }
    }
    assert!(pedestrian && cargo);
    let gate = at(1, 48, 48);
    c.build_layer(gate, gate, Lift).unwrap();
    let receipts = c.world.economy.receipts;
    for _ in 0..30 {
        c.step();
    }
    assert_eq!(c.world.economy.receipts, receipts);
    assert!(c.world.economy.conserved());
    c.build_layer(gate, gate, Lift).unwrap();
    for _ in 0..40 {
        c.step();
        if c.world.economy.receipts > receipts {
            break;
        }
    }
    assert_eq!(c.world.economy.receipts, receipts + 1);
}
#[test]
fn one_town_four_levels() {
    verify_layers(46, [36, 12, 16, 30, 24]).unwrap();
}
