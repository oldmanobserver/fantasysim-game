//! Free Play with ordinary starting balances, no grants and no accelerated clock.
use observer_sim::meadow::{tile, City, Use::*};

#[test]
#[ignore = "watch a live street grow for 900 days"]
fn business_growth_to_maturity() -> Result<(), String> {
    // The first farm abuts the protected river. The second has open land beyond the road.
    for (end, farm, expected) in [(42, (29, 7, 30, 9), 40), (44, (45, 10, 47, 11), 64)] {
        let (x, z, u, v) = farm;
        println!("Road ends at {end}");
        let mut city = City::new_game(46, [36, 12, 16, 250, 100]);
        city.start_residential_growth();
        for (k, x, z, u, v) in [
            (Road, 1, 10, end, 10),
            (Homes, 1, 11, 18, 12),
            (Commerce, 6, 9, 6, 9),
            (Industry, 17, 9, 17, 9),
            (Farms, x, z, u, v),
        ] {
            assert!(city.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
        }
        let mut peak = [0; 3];
        for day in 1..=900 {
            for _ in 0..720 {
                city.step();
            }
            let mut changed = false;
            for (&id, plot) in &city.world.plots {
                let Some(index) = city.world.lots[&id].kind.service().filter(|&i| i < 3) else {
                    continue;
                };
                let area = plot.width * plot.depth;
                if area > peak[index] {
                    peak[index] = area;
                    println!(
                        "Day {day} {:?} {}x{} at {id}",
                        city.world.lots[&id].kind, plot.width, plot.depth
                    );
                    changed = true;
                }
            }
            if changed || day % 90 == 0 {
                let before = city.world.clone();
                city.restore(&city.encode()?)?;
                assert!(city.world == before, "day {day}");
                assert!(city.valid_finance() && city.valid_banking());
            }
        }
        assert_eq!(peak[0], expected);
        assert_eq!(peak[1], 25);
        assert!(peak[2] >= 6);
    }
    Ok(())
}

#[test]
#[ignore = "follow a single workshop through its final capital investment"]
fn mature_workshop() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (k, x, z, u, v) in [
        (Road, 1, 10, 12, 10),
        (Homes, 1, 11, 4, 12),
        (Industry, 13, 10, 13, 10),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
    }
    let id = tile(13, 10).unwrap();
    let mut peak = 0;
    for day in 1..=4500 {
        for _ in 0..720 {
            c.step();
        }
        let (grade, _, _) = c.business_stage(id);
        if grade > peak {
            peak = grade;
            println!(
                "Workshop day {day} grade {grade} area {}",
                c.property(id).len()
            );
            let before = c.world.clone();
            c.restore(&c.encode()?)?;
            assert!(before == c.world);
            if grade == 6 {
                assert_eq!(c.property(id).len(), 25);
                return Ok(());
            }
        }
    }
    Err(format!("Peak {peak}. {:?}", c.enterprise_lines(Some(id))))
}
