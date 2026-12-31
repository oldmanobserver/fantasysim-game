//! A late-wave household can be nearly 40 tiles from the only stocked
//! stall. It should turn at a nearer full stall once a cart arrives there.
use observer_sim::meadow::{Use::*, *};
const CAP: [u32; 5] = [36, 12, 16, 30, 24];
fn town(seed: u32, stone: bool) -> Result<City, String> {
    let mut c = City::new(seed, CAP);
    // Independent districts prevent a well-served street hiding a local failure.
    // Seven districts keep the stress load above 1,100 without overcrowding.
    for row in 0..7 {
        let z = 9 + row * 13;
        for (x, y, u, v, kind) in [
            (8, z, 71, z, if stone { Stone } else { Road }),
            (8, z + 1, 63, z + 2, Homes),
            (8, z - 4, 19, z - 1, Farms),
            (20, z - 2, 29, z - 1, Commerce),
            (30, z - 1, 41, z - 1, Industry),
            (42, z - 2, 51, z - 1, Commerce),
            (52, z - 4, 67, z - 1, Farms),
        ] {
            let (x, u) = (x + 36, u + 36);
            if c.edit(tile(x, y).unwrap(), tile(u, v).unwrap(), kind) == 0 {
                return Err(format!("Seed {seed}: empty {kind:?} edit at {x},{y}"));
            }
        }
    }
    if stone {
        c.finance_action(finance::Action::TaxUp)?;
    }
    Ok(c)
}

#[test]
fn opening_food_reaches_late_arrivals() -> Result<(), String> {
    for (seed, stone) in [(46, false), (91, true)] {
        let mut c = town(seed, stone)?;
        for _ in 0..3 * MEAL_INTERVAL {
            c.step();
            let w = &c.world;
            assert!(!w.finance.unlimited && w.finance.cash > 0);
            assert!(w.economy.conserved());
            assert_eq!(w.economy.relief.imported, 0);
            assert_eq!(w.economy.relief.missed, 0, "seed {seed} tick {}", w.ticks);
        }
        assert!(c.total.people >= 1100 && c.world.economy.received > 0);
    }
    Ok(())
}
