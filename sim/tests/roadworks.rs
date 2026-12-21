use observer_sim::meadow::{Use::*, *};
fn settlement() -> City {
    City::new(46, [36, 12, 16, 30, 24])
}
fn road_trial() -> Result<Vec<u8>, String> {
    let mut c = settlement();
    let p = tile(40, 48).unwrap();
    c.edit(p, p + 20, Road);
    c.edit(p + SIDE, p + SIDE + 12, Homes);
    let mine = p + PLANE;
    c.build_layer(mine, mine + 3, Build::Dig)?;
    for _ in 0..48 {
        c.step();
    }
    let homes = c.total.households;
    let before = c.world.finance.cash;
    assert!(homes > 0);
    c.street_action(p, p + 5, StreetAction::Pave)?;
    for _ in 0..13 {
        c.step();
    }
    assert_eq!(c.world.lots[&p].kind, Stone);
    assert_eq!(c.edit(p + 2, p + 2, Erase), 0);
    c.paving_order(true)?;
    assert!(c.paving_order(true).is_err());
    let mut continued = settlement();
    continued.restore(&c.encode()?)?;
    c.paving_order(false)?;
    assert_eq!(c.world.strata.stone, 14);
    assert_eq!(c.world.finance.cash, before - 18 + 2);
    assert_eq!(c.total.households, homes);
    assert!(c.valid_finance() && !c.world.finance.unlimited);
    let mut reload = settlement();
    reload.restore(&c.encode()?)?;
    assert!(reload.world == c.world);
    for _ in 0..60 {
        continued.step();
    }
    assert_eq!(continued.world.strata.stone, 9);
    assert_eq!(continued.world.lots[&(p + 5)].kind, Stone);
    continued.encode()
}
#[test]
fn parallel_replays_keep_sold_stone_out_of_refunds() -> Result<(), String> {
    let baseline = road_trial()?;
    std::thread::scope(|s| -> Result<(), String> {
        let handles: Vec<_> = (0..4).map(|_| s.spawn(road_trial)).collect();
        for h in handles {
            assert!(h.join().unwrap()? == baseline);
        }
        Ok(())
    })
}
#[test]
fn forge_explains_cut_stairs() -> Result<(), String> {
    let mut c = settlement();
    let p = tile(40, 48).unwrap();
    let a = p + PLANE;
    c.edit(p, p + 25, Road);
    c.edit(p + SIDE, p + SIDE + 23, Homes);
    c.build_layer(a, a, Build::Stairs)?;
    c.build_layer(a - 3 * SIDE, a + 10, Build::Dig)?;
    c.edit(a, a + 10, Road);
    let site = a - 3 * SIDE + 3;
    c.place_service(site, services::Kind::Forge)?;
    for _ in 0..96 {
        c.step();
    }
    assert!(c.staffed_count(services::Kind::Forge) > 0);
    c.build_layer(a, a, Build::Stairs)?;
    c.step();
    assert_eq!(c.staffed_count(services::Kind::Forge), 0);
    assert!(c.service_lines(site).iter().any(|s| s.contains("stairs")));
    c.build_layer(a, a, Build::Stairs)?;
    c.step();
    assert!(c.staffed_count(services::Kind::Forge) > 0 && !c.world.finance.unlimited);
    Ok(())
}
