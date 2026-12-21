//! Player journey through a broken supply road, starting with bare ground.
use observer_sim::meadow::{Use::*, *};

const CAPACITY: [u32; 5] = [36, 12, 16, 30, 24];

fn advance(c: &mut City, n: u64) {
    for _ in 0..n {
        c.step();
        assert!(!c.world.finance.unlimited && c.world.finance.cash > 0);
        assert!(c.world.economy.conserved());
    }
}

#[test]
fn cut_and_repair() -> Result<(), String> {
    let mut c = City::new(73, CAPACITY);
    assert_eq!(c.total.people, 0);
    assert_eq!(c.world.finance.cash, 20000);
    for (kind, x, z, u, v) in [
        (Road, 34, 48, 61, 48),
        (Homes, 35, 49, 41, 50),
        (Commerce, 36, 46, 39, 47),
        (Industry, 42, 47, 44, 47),
        (Farms, 55, 44, 60, 47),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), kind) > 0);
    }
    advance(&mut c, 12 * MEAL_INTERVAL);
    assert!(c.total.people > 0 && c.world.economy.received > 0);
    assert_eq!(c.world.economy.relief.missed, 0);
    let cut = tile(49, 48).unwrap();
    assert_eq!(c.edit(cut, cut, Erase), 1);
    advance(&mut c, 16 * MEAL_INTERVAL);
    assert!(c.world.economy.relief.missed > 0);
    let short = c.short_homes();
    assert!(!short.is_empty());
    let mut copy = City::new(73, CAPACITY);
    copy.restore(&c.encode()?)?;
    assert_eq!(c.world, copy.world);
    for city in [&mut c, &mut copy] {
        // Workers have lost access to the only farms. The Food panel
        // should still point to the route even when carts cannot be dispatched.
        for &home in &short {
            let hint = city.food_status(home);
            assert!(hint.to_lowercase().contains("road"), "home {home}: {hint}");
        }
        let before = city.world.economy.received;
        assert_eq!(city.edit(cut, cut, Road), 1);
        advance(city, 4 * MEAL_INTERVAL);
        for _ in 0..4 {
            advance(city, MEAL_INTERVAL);
            assert_eq!(city.world.economy.relief.missed, 0);
        }
        assert!(!city.world.economy.relief.last_shortage.is_empty());
        assert!(city.world.economy.received > before);
        assert_eq!(city.world.economy.relief.imported, 0);
        assert_eq!(city.world.finance.arrears, 0);
    }
    assert_eq!(c.world, copy.world);
    Ok(())
}
