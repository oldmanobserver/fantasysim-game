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
            assert!(c.edit(at(l, x, z), at(l, u, v), k) > 0);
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
