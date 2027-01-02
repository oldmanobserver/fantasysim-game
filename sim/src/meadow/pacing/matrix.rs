//! The standard party matrix exercises all starting inventories. Sponsored groups
//! always come from a donor. The larger replay sweep is opt-in for balance review.
use super::super::{
    settlers::{Camp, Scenario},
    tile, City,
    Use::*,
};
const SEEDS: [u32; 10] = [46, 47, 48, 49, 50, 51, 52, 53, 54, 55];
#[test]
fn phase429_party_inventory_matrix() -> Result<(), String> {
    for scenario in Scenario::ALL {
        for (seed, ancestry) in SEEDS.into_iter().zip([1, 2, 4, 8, 16, 32, 64, 128, 7, 255]) {
            let mut city = City::new_game(seed, [36, 12, 16, 30, 24]);
            city.world.economy.all_peoples = true;
            let mut party = Camp::assemble(
                scenario,
                &mut city,
                tile(48, 43).unwrap(),
                ancestry,
                2,
                false,
            )?;
            let original = party.people.clone();
            assert_eq!(original.len(), 6);
            if scenario == Scenario::Homesteaders {
                let child = party.split(
                    original.values().next().unwrap().family,
                    tile(51, 43).unwrap(),
                    Default::default(),
                )?;
                assert_eq!(child.scenario, Scenario::Sponsored);
                assert!(child.people.keys().all(|id| !party.people.contains_key(id)));
                assert_eq!(party.people.len() + child.people.len(), 6);
            }
            city.world.camp = Some(party);
            city.begin_frontier(0)?;
            let before = city.register();
            let encoded = city.encode()?;
            city.restore(&encoded)?;
            assert_eq!(city.register(), before);
        }
    }
    Ok(())
}
fn district(seed: u32, width: i32) -> Result<City, String> {
    let mut city = City::new_game(seed, [36, 12, 16, 30, 24]);
    city.world.family_plots = true;
    city.begin_frontier(120)?;
    let end = 42 + width;
    city.edit(tile(43, 46).unwrap(), tile(end, 46).unwrap(), Road);
    city.edit(tile(43, 47).unwrap(), tile(end, 49).unwrap(), Homes);
    for (x, last, k) in [(43, 48, Farms), (49, 52, Commerce), (53, 58, Industry)] {
        if x <= end {
            city.edit(tile(x, 45).unwrap(), tile(last.min(end), 43).unwrap(), k);
        }
    }
    Ok(city)
}
fn series(seed: u32, width: i32, days: u32) -> Result<(), String> {
    let mut city = district(seed, width)?;
    for day in 1..=days {
        for _ in 0..720 {
            city.step();
        }
        if [1, 3, 7, 14, 30, 60, 90, 270, 360, 1800].contains(&day) || day == days {
            let count = city.register();
            let s = city.world.settlement_source.as_ref().unwrap();
            println!(
                "{seed},{width},{day},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:?}",
                count.present().len(),
                count.housed.len(),
                count.camping.len(),
                city.total.households,
                s.arrived,
                city.total.open[0],
                city.total.open[1],
                city.total.open[2],
                city.total.needs[0],
                count.births,
                count.deaths,
                count.recruits,
                city.world
                    .plots
                    .keys()
                    .map(|id| city.world.society.arrival(*id))
                    .sum::<u32>(),
                city.world.realms.haven_population,
                city.migration_outlook()
            );
            assert!(count.housed.is_disjoint(&count.camping));
            assert_eq!(count.recruits, 0);
            assert!(
                count.waiting.is_disjoint(&count.housed)
                    && count.waiting.is_disjoint(&count.camping)
            );
            if day > 90 {
                println!("Day {day}, waiting {}", count.waiting.len());
            }
            {
                let [joined, returned] = city.world.society.haven_traffic;
                if day > 90 {
                    println!("Haven guests {joined} in, {returned} out");
                }
                assert_eq!(
                    count.present().len() as u64 + count.deaths + returned,
                    6 + u64::from(s.arrived) + count.births + joined,
                    "{seed} {width} day {day}"
                );
            }
            if day == 1 {
                assert!(
                    s.arrived <= 3,
                    "only the first nearby household can fast-track"
                );
            }
            if day == 7 {
                let saved = city.encode()?;
                city.restore(&saved)?;
            }
        }
    }
    Ok(())
}
#[test]
fn first_street_at_normal_speed() -> Result<(), String> {
    let mut city = district(46, 16)?;
    for tick in 1..=720 {
        city.step();
        match tick {
            150 => {
                let bytes = city.encode()?;
                city.restore(&bytes)?;
            }
            300 => assert_eq!(city.total.households, 2),
            360 => assert!(city.total.open[0] > 0),
            720 => assert_eq!(city.world.settlement_source.as_ref().unwrap().arrived, 3),
            _ => {}
        }
    }
    Ok(())
}
#[test]
fn mixed_zone_streets_grow_before_full_buildout() -> Result<(), String> {
    for seed in [46, 47, 48, 211] {
        for width in [16, 36] {
            let mut c = district(seed, width)?;
            if width == 36 {
                for (x, y, a, b) in [
                    (43, 46, 43, 34),
                    (78, 46, 78, 34),
                    (43, 34, 78, 34),
                    (43, 40, 78, 40),
                ] {
                    c.edit(tile(x, y).unwrap(), tile(a, b).unwrap(), Road);
                }
            }
            for tick in 1..=5760 {
                c.step();
                if tick == 720 {
                    assert!(c.world.settlement_source.as_ref().unwrap().arrived >= 3);
                    assert!(c.hearing_deadline().is_none());
                }
                if tick == 1440 {
                    assert!(
                        c.total.staffed[..3].iter().all(|&n| n > 0),
                        "{seed} {width}"
                    );
                    if width == 36 {
                        assert!(c.world.lots.values().any(|l| l.kind.road() && !l.built()));
                    }
                }
            }
            assert!(c.world.economy.residents.len() >= 9);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires OBSERVER_ACTIVITY_SAVE pointing at a stalled Day 7 town"]
fn replay_stalled_mixed_town() -> Result<(), String> {
    let mut c = district(46, 16)?;
    let path = std::env::var_os("OBSERVER_ACTIVITY_SAVE").expect("Day 7 save path");
    c.restore(&std::fs::read(path).map_err(|e| e.to_string())?)?;
    let initial = c.world.economy.residents.len();
    for _ in 0..1440 {
        c.step();
    }
    assert!(c.world.economy.residents.len() > initial);
    assert!(c.total.staffed[..3].iter().all(|&n| n > 0));
    assert!(c.world.lots.values().any(|l| l.kind.road() && !l.built()));
    c.restore(&c.encode()?)?;
    Ok(())
}

#[test]
fn phase430_opening() -> Result<(), String> {
    for width in [4, 16, 36] {
        series(SEEDS[0], width, 3)?;
    }
    Ok(())
}
#[test]
#[ignore = "90-day release sweep"]
fn phase430_ninety_days() -> Result<(), String> {
    for seed in SEEDS {
        for width in [4, 16, 36] {
            series(seed, width, 90)?;
        }
    }
    Ok(())
}
#[test]
fn phase431_first_week() -> Result<(), String> {
    series(SEEDS[0], 16, 7)
}
#[test]
#[ignore = "five-year release sweep"]
fn phase431_long_run() -> Result<(), String> {
    series(SEEDS[0], 16, 1800)
}
