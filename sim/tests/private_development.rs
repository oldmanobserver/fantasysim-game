//! Exercise private bids through the public street, export and save APIs.
use observer_sim::meadow::{finance::Action, tile, City, Use::*};

fn street() -> City {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (kind, x, z, u, v) in [
        (Road, 2, 6, 108, 6),
        (Homes, 2, 7, 31, 9),
        (Farms, 35, 7, 73, 10),
        (Industry, 75, 7, 108, 9),
        (Commerce, 2, 4, 108, 5),
        // No adjacent street, even after a long boom.
        (Commerce, 2, 16, 28, 17),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), kind) > 0);
    }
    assert!(c.world.plots.is_empty());
    c
}
fn days(c: &mut City, n: u64) {
    for _ in 0..n * 720 {
        c.step();
    }
    assert!(c.valid_finance() && c.valid_banking());
    assert!(c.world.lots[&tile(7, 16).unwrap()].progress == 0);
    println!(
        "Day {} residents {} sites {:?} staffed {:?} businesses {:?}",
        c.day(),
        c.total.people,
        &c.total.open[..3],
        &c.total.staffed[..3],
        c.world.enterprises.health()
    );
}

#[test]
#[ignore = "500 years with one live day and 359 ledger days per year"]
fn private_development_centuries() -> Result<(), String> {
    let mut c = street();
    for year in 1..=500 {
        for _ in 0..720 {
            c.step();
        }
        c.project(359, None);
        assert!(c.valid_finance() && c.valid_banking(), "year {year}");
        if year % 25 == 0 {
            let bytes = c.encode()?;
            let before = c.world.clone();
            c.restore(&bytes)?;
            assert!(before == c.world, "reload year {year}");
            println!(
                "Year {year}: {} residents, {:?} firms/paused/bankrupt, {} bytes",
                c.total.people,
                c.world.enterprises.health(),
                bytes.len()
            );
        }
    }
    assert!(c.total.people > 0 && c.total.staffed[..3].iter().any(|&n| n > 0));
    Ok(())
}
#[test]
fn surplus_trade_shock_and_replay() -> Result<(), String> {
    let mut c = street();
    days(&mut c, 14);
    assert!(c.total.people > 60);
    for i in 0..3 {
        assert!(
            c.total.open[i] > c.total.people.div_ceil(c.effective_capacity(i)),
            "sector {i}"
        );
    }
    c.finance_action(Action::Trade)?;
    days(&mut c, 32);
    let failures = c.world.enterprises.health().2;
    assert!(failures > 0);
    let mut replay = street();
    replay.restore(&c.encode()?)?;
    for town in [&mut c, &mut replay] {
        town.finance_action(Action::Trade)?;
        days(town, 10);
        assert!(town.total.staffed[..3].iter().all(|&n| n > 0));
        assert!(town.world.enterprises.health().2 < failures);
    }
    assert!(c.world == replay.world, "restored trade path diverged");
    Ok(())
}
