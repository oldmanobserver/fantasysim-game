use observer_sim::meadow::{Use::*, *};
fn family_town() -> City {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    for (k, x, z, u, v) in [
        (Road, 39, 7, 52, 7),
        (Homes, 46, 8, 46, 10),
        (Farms, 39, 3, 42, 6),
        (Commerce, 43, 5, 44, 6),
    ] {
        assert!(
            c.edit(
                tile(x + 24, z - 2).unwrap(),
                tile(u + 24, v - 2).unwrap(),
                k
            ) > 0
        );
    }
    c
}
#[test]
fn a_funded_birth_feeds_a_new_resident() {
    let mut c = family_town();
    // Household 814 has its first birth window on day 202 of the 360-day calendar.
    while c.day() < 202 {
        c.step();
    }
    let home = tile(70, 6).unwrap();
    let before = c.total.people;
    let mut replay = c.clone();
    replay.restore(&c.encode().unwrap()).unwrap();
    for _ in 0..720 {
        c.step();
        replay.step();
    }
    println!("{:?}", c.population_lines(Some(home)));
    assert!(c.world == replay.world);
    let infant = *c.world.economy.residents.keys().next_back().unwrap();
    assert_eq!(c.family(home).0, before + 1);
    assert_eq!(c.total.people, before + 1);
    assert_eq!(c.world.economy.residents.len(), (before + 1) as usize);
    assert!(!c.working_age(infant));
    assert_eq!(c.world.economy.residents[&infant].job, None);
    assert!(c.world.economy.conserved() && c.world.economy.relief.missed == 0);
    assert!(!c.world.finance.unlimited && c.world.finance.cash > 0);
    c.restore(&c.encode().unwrap()).unwrap();
}
