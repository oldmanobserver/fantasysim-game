use observer_sim::meadow::{Build::*, Use::*, *};
fn at(l: Id, x: i32, z: i32) -> Id {
    l * PLANE + tile(x, z).unwrap()
}
fn city(seed: u32, farm: Id, big: Id) -> Result<City, String> {
    let mut c = City::new(seed, [36, 12, 16, 30, 24]);
    for l in 0..3 {
        if l != 0 {
            let g = at(l, 48, 48);
            c.build_layer(g, g, Lift)?;
            c.build_layer(
                at(l, 38, 44),
                at(l, 59, 51),
                if l == 1 { Dig } else { Deck },
            )?;
        }
        for (k, x, z, u, v) in [
            (Road, 38, 48, 59, 48),
            (Homes, 41, 49, if l == big { 55 } else { 43 }, 51),
            (Commerce, 50, 46, 51, 47),
        ] {
            let n = if k.road() {
                c.edit(at(l, x, z), at(l, u, v), k)
            } else {
                c.edit_zone(
                    at(l, x, z),
                    at(l, u, v),
                    k,
                    ZoneRule {
                        vertical: 2,
                        ..Default::default()
                    },
                )
            };
            assert!(n > 0);
        }
    }
    assert!(c.edit(at(farm, 40, 44), at(farm, 43, 47), Farms) > 0);
    Ok(c)
}
// Walkers cannot cross levels in this layout. All three districts
// must feed themselves through real cart trips on the two lifts.
#[test]
fn lift_supply() -> Result<(), String> {
    for seed in [46, 7, 23, 91] {
        for farm in 0..3 {
            for big in 0..3 {
                let mut c = city(seed, farm, big)?;
                let mut misses = vec![];
                for _ in 0..MEAL_INTERVAL * 12 {
                    c.step();
                    let e = &c.world.economy;
                    assert!(!c.world.finance.unlimited && e.conserved());
                    if c.world.ticks.is_multiple_of(MEAL_INTERVAL) {
                        misses.push(e.relief.missed);
                    }
                }
                println!("seed {seed} farm {farm} big {big} people {} missed {misses:?} received {} cash {}",c.total.people,c.world.economy.received,c.world.finance.cash);
                assert_eq!(c.world.economy.relief.imported, 0);
                assert!(
                    c.world.finance.cash > 0
                        && c.world.finance.debt == 0
                        && c.world.finance.arrears == 0
                );
                for l in 0..3 {
                    assert!(c
                        .world
                        .economy
                        .residents
                        .values()
                        .any(|r| floor(r.home) == l));
                }
                assert_eq!(misses, vec![0; 12]);
            }
        }
    }
    Ok(())
}

// Stop the destination lift at reservation, pickup or just after crossing.
fn cut(level: Id, phase: u8) -> Result<(City, Delivery), String> {
    let mut c = city(46, 0, level)?;
    for _ in 0..300 {
        c.step();
        if let Some(d) = c
            .world
            .economy
            .deliveries
            .values()
            .find(|d| {
                floor(d.market) == level
                    && match phase {
                        0 => !d.picked,
                        1 => d.picked && floor(d.at) == 0,
                        _ => floor(d.at) == level,
                    }
            })
            .cloned()
        {
            let g = at(level, 48, 48);
            c.build_layer(g, g, Lift)?;
            return Ok((c, d));
        }
    }
    Err("No remote shipment".into())
}
#[test]
fn interrupted_shipments() -> Result<(), String> {
    for level in 1..=2 {
        for phase in [2, 1, 0] {
            let (mut c, d) = cut(level, phase)?;
            let before = c.world.economy.received;
            let mut restored = City::new(46, [36, 12, 16, 30, 24]);
            restored.restore(&c.encode()?)?;
            for _ in 0..40 {
                c.step();
                restored.step();
                assert!(c.world.economy.conserved() && !c.world.finance.unlimited);
                if c.world.economy.received != before {
                    break;
                }
            }
            assert!(c.world == restored.world);
            assert_eq!(c.world.economy.lost, 0);
            let received = c.world.economy.received - before;
            println!("level {level} phase {phase} delivered {received}");
            assert!(received > 0, "stalled at phase {phase}");
            if phase != 0 {
                assert_eq!(received, u64::from(d.cargo));
            }
        }
    }
    Ok(())
}
#[test]
fn isolated_market() -> Result<(), String> {
    for level in 1..=2 {
        isolated_level(level)?;
    }
    Ok(())
}
fn isolated_level(level: Id) -> Result<(), String> {
    let (mut c, _) = cut(level, 1)?;
    let mut aided = c.clone();
    aided.world.economy.relief.policy = FoodPolicy::Emergency;
    let mut missed = [0, 0];
    for (i, town) in [&mut c, &mut aided].into_iter().enumerate() {
        while town.world.ticks < 6 * MEAL_INTERVAL {
            town.step();
            let e = &town.world.economy;
            assert!(e.conserved() && !town.world.finance.unlimited);
            if town.world.ticks.is_multiple_of(MEAL_INTERVAL) {
                missed[i] += e.relief.missed;
            }
        }
    }
    let relief = &aided.world.economy.relief;
    println!(
        "level {level} missed {missed:?}, imported {}, cost {}",
        relief.imported, relief.paid
    );
    let isolated = c
        .world
        .economy
        .residents
        .values()
        .filter(|r| floor(r.home) == level)
        .count() as u32;
    assert!(isolated > 0);
    assert_eq!(missed[0], 5 * isolated);
    assert_eq!(relief.imported, u64::from(6 * isolated));
    let home = c
        .short_homes()
        .into_iter()
        .find(|&h| floor(h) == level)
        .unwrap();
    assert_eq!(c.food_status(home), "Check freight lifts or roads");
    // A working stair is a second way to get food. Shoppers can use
    // the surface market without sending freight through the closed lift.
    let mut walking = c.clone();
    let gate = at(level, 48, 48);
    walking.build_layer(gate, gate, Stairs)?;
    let mut crossed = false;
    for _ in 0..MEAL_INTERVAL * 6 {
        walking.step();
        let e = &walking.world.economy;
        assert!(e.conserved() && !walking.world.finance.unlimited);
        assert!(e.deliveries.values().all(|d| floor(d.market) != level));
        crossed |= e
            .residents
            .values()
            .any(|r| floor(r.home) == level && floor(r.at) == 0 && r.basket > 0);
    }
    assert!(crossed);
    assert_eq!(walking.world.economy.relief.missed, 0);
    assert_eq!(walking.world.economy.relief.imported, 0);
    assert_eq!(missed[1], 0);
    assert_eq!(relief.paid, relief.imported as i64 * 2);
    assert!(relief.paid > 0 && aided.world.finance.cash > 0);
    let g = at(level, 48, 48);
    c.build_layer(g, g, Lift)?;
    for _ in 0..MEAL_INTERVAL * 6 {
        c.step();
    }
    assert_eq!(c.world.economy.relief.missed, 0);
    assert_eq!(c.world.economy.relief.imported, 0);
    assert!(c.world.economy.conserved());
    Ok(())
}

#[test]
fn indoor_fields_are_exempt_from_weather_bills() -> Result<(), String> {
    for level in 0..3 {
        let mut c = city(46, level, 0)?;
        c.season_action()?;
        for _ in 0..720 {
            c.step();
        }
        assert!(!c.world.finance.unlimited && c.valid_finance());
        let farms = c
            .world
            .lots
            .values()
            .filter(|l| l.kind == Farms && l.built())
            .count();
        assert!(farms > 0);
        let cost = if level == 1 { 0 } else { 3 * farms };
        assert!(c
            .season_lines()
            .contains(&format!("3 crowns per field   {cost} total")));
        c.project(271 - c.day(), None);
        for _ in 0..720 {
            c.step();
        }
        assert!(c.season_lines().contains(&format!("Spent {cost} crowns")));
        assert!(c.valid_finance());
    }
    Ok(())
}
