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
                let guests = city
                    .world
                    .plots
                    .keys()
                    .map(|id| city.world.society.arrival(*id))
                    .sum::<u32>();
                assert_eq!(
                    count.present().len() as u64 + count.deaths,
                    6 + u64::from(s.arrived + guests) + count.births,
                    "{seed} {width} day {day}"
                );
            }
            if day == 1 {
                assert!(count.present().len() <= 6);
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
