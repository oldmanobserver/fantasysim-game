//! Reproducible CPU control for the rendered probes. Excludes disk I/O.
use super::*;
use crate::meadow::{
    metro,
    province::Extent,
    settlers::{Camp, Scenario},
};
const CAP: [u32; 5] = [36, 12, 16, 30, 24];

#[test]
#[ignore = "compare the five unsupported starts across every ancestry in release"]
fn founding_balance() -> Result<(), String> {
    for scenario in Scenario::ALL {
        for race in 0..8 {
            let mut c = City::new_game(46, CAP);
            c.world.camp = Some(Camp::new(
                scenario,
                &mut c,
                tile(38, 48).unwrap(),
                1 << race,
            )?);
            let opening = c.world.camp.as_ref().unwrap().food_days();
            let mut cabin = None;
            let mut surplus = None;
            let mut meal = None;
            let mut sheltered = None;
            let mut lowest = opening;
            for day in 1..=360 {
                for tick in 1..=720 {
                    c.step();
                    if meal.is_none() || sheltered.is_none() {
                        let k = c.world.camp.as_ref().ok_or("missing camp")?;
                        if k.cooked >= k.people.len() as u32 {
                            meal.get_or_insert((day - 1) * 720 + tick);
                        }
                        if k.exposed() == 0 {
                            sheltered.get_or_insert((day - 1) * 720 + tick);
                        }
                    }
                }
                let camp = c.world.camp.as_ref().ok_or("missing camp ledger")?;
                lowest = lowest.min(camp.food_days());
                if camp.cabins() > 0 {
                    cabin.get_or_insert(day);
                }
                if camp.food_days() > opening {
                    surplus.get_or_insert(day);
                }
                if camp.winter.abandoned {
                    break;
                }
            }
            let k = c.world.camp.as_ref().unwrap();
            println!("FOUNDING {scenario:?} race={race} first_cabin={cabin:?} first_gain={surplus:?} meal_tick={meal:?} shelter_tick={sheltered:?} opening={opening} minimum={lowest} final={} rationed={} cold={} abandoned={} dried={} racks={} spoiled={}",k.food_days(),k.winter.rationed,k.winter.cold_nights,k.winter.abandoned,k.home.dried,k.home.racks,k.field.spoiled);
            assert!(c.world.economy.conserved());
        }
    }
    Ok(())
}

fn camp(days: u32) -> Result<City, String> {
    let mut c = City::new_game(46, CAP);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    for _ in 0..days * 720 {
        c.step();
    }
    Ok(c)
}
#[test]
fn reference_sites_have_different_workloads() -> Result<(), String> {
    let start = camp(0)?;
    let settled = camp(30)?;
    assert_eq!(start.world.camp.as_ref().unwrap().home.beams, 0);
    let h = &settled.world.camp.as_ref().unwrap().home;
    assert!(h.beams > 0 && h.labour_hours > 0);
    let (w, c) = world(false, false, false)?;
    for i in 0..6 {
        let t = w.town(&c, i);
        assert!(t.total.people > 0 && t.world.economy.conserved());
    }
    Ok(())
}

fn sample_town(label: &str, c: City, ring: Option<Realm>) -> Result<(), String> {
    for pass in ["first", "repeat"] {
        let mut active = c.clone();
        let mut linked = if ring.is_some() {
            Some(world(false, false, false)?.0)
        } else {
            None
        };
        let before = active.world.ticks;
        let mut times = Vec::with_capacity(120);
        for _ in 0..120 {
            let start = Instant::now();
            if let Some(r) = linked.as_mut() {
                r.step(&mut active);
            } else {
                active.step();
            }
            times.push(start.elapsed().as_nanos() as u64);
        }
        assert_eq!(active.world.ticks - before, 120);
        let now = Instant::now();
        let bytes = if let Some(r) = linked.as_ref() {
            r.bytes(&active)?
        } else {
            active.encode()?
        };
        let save = now.elapsed().as_micros();
        let mut loaded = c.clone();
        let now = Instant::now();
        let (restore, people) = if let Some(r) = linked.as_ref() {
            let (again, other) = Realm::parse(&bytes, &active)?.activate(3)?;
            let elapsed = now.elapsed().as_micros();
            let mut total = 0;
            for i in 0..6 {
                let t = r.town(&active, i);
                assert!(t.world == again.town(&other, i).world);
                total += t.total.people;
            }
            (elapsed, total)
        } else {
            loaded.restore(&bytes)?;
            let elapsed = now.elapsed().as_micros();
            assert!(active.world == loaded.world);
            (elapsed, active.total.people)
        };
        times.sort_unstable();
        let per_minute = 60e9 * 120.0 / (times.iter().sum::<u64>() as f64 * 720.);
        println!(
            "BASELINE {}",
            json!({"scenario":label,"pass":pass,"seed":active.world.seed,"start_tick":before,"end_weather":active.weather(),"town_population":people,"camp_people":active.world.camp.as_ref().map(|k|k.people.len()),"ticks":120,"step_ns":[times[59],times[113],times[118]],"days_per_minute":per_minute,"bytes":bytes.len(),"save_us":save,"restore_us":restore})
        );
    }
    Ok(())
}
#[test]
#[ignore = "CPU control, run in release with --nocapture --test-threads=1"]
fn reference_worlds() -> Result<(), String> {
    for key in ["OBSERVER_CIV_RENT", "OBSERVER_CIV_PREPARED"] {
        if std::env::var(key).as_deref() == Ok("on") {
            return Err(format!("unset {key} for the control"));
        }
    }
    sample_town("camp", camp(0)?, None)?;
    sample_town("homestead", camp(30)?, None)?;
    sample_town("match", City::league_visit(CAP, Extent::Village)?, None)?;
    let mut m = metro(19)?;
    for _ in 0..1440 {
        m.step();
    }
    assert!(m.total.people >= 10_000 && !m.world.finance.unlimited);
    sample_town("metro", m, None)?;
    let (r, c) = world(false, false, false)?;
    sample_town("six", c, Some(r))
}

// Independent towns isolate CPU cost. Linked traffic uses the six-town control.
#[test]
#[ignore = "release scale sweep including a half-million resident research load"]
fn scale_ladder() -> Result<(), String> {
    sample_town("founders", camp(0)?, None)?;
    sample_town("paced_queue", paced_queue()?, None)?;
    for rows in [1, 4, 19] {
        let mut city = metro(rows)?;
        for goal in match rows {
            1 => &[100usize][..],
            4 => &[532, 1000][..],
            _ => &[5000, 10000, 50000, 100000, 500000][..],
        } {
            while (city.total.people as usize) < *goal.min(&10000) && city.world.ticks < 1440 {
                city.step();
            }
            let base = city.total.people as usize;
            assert!(base > 0);
            let count = goal.div_ceil(base);
            let mut towns = vec![city.clone(); count];
            let mut costs = Vec::new();
            for _ in 0..60 {
                let start = Instant::now();
                for town in &mut towns {
                    town.step();
                }
                costs.push(start.elapsed().as_micros());
            }
            for town in &towns {
                assert!(town.world.economy.conserved());
                assert_eq!(town.world.ticks, city.world.ticks + 60);
            }
            costs.sort_unstable();
            println!(
                "LADDER target={goal} towns={count} start={} p50_us={} p95_us={} max_us={}",
                base * count,
                costs[29],
                costs[56],
                costs[59]
            );
        }
    }
    Ok(())
}

fn paced_queue() -> Result<City, String> {
    let mut city = camp(0)?;
    city.start_frontier()?;
    for z in [43, 47, 51, 55] {
        city.edit(tile(24, z).unwrap(), tile(78, z).unwrap(), Road);
        city.edit(tile(24, z + 1).unwrap(), tile(78, z + 2).unwrap(), Homes);
    }
    let waiting = city
        .world
        .lots
        .values()
        .filter(|lot| lot.kind.road() && !lot.built())
        .count();
    assert!(waiting >= 100);
    println!("QUEUE claimed_road_tiles={waiting}");
    Ok(city)
}
#[test]
fn phase434_queue_probe() -> Result<(), String> {
    sample_town("paced_queue", paced_queue()?, None)
}

#[test]
fn phase435_journey_smoke() -> Result<(), String> {
    journey(1)
}
#[test]
#[ignore = "Full winter review, use release with a fresh evidence directory"]
fn phase435_journey_winter() -> Result<(), String> {
    journey(360)
}
fn journey(days: u32) -> Result<(), String> {
    let mut city = City::new_game(46, CAP);
    city.world.camp = Some(Camp::new(
        Scenario::Homesteaders,
        &mut city,
        tile(38, 48).unwrap(),
        1,
    )?);
    let founder = *city
        .world
        .camp
        .as_ref()
        .unwrap()
        .people
        .keys()
        .next()
        .unwrap();
    city.world.family_plots = true;
    city.start_residential_growth();
    city.start_frontier()?;
    for (a, b, k) in [
        (5747, 5762, Road),
        (5871, 6120, Homes),
        (5375, 5625, Farms),
        (5630, 5632, Commerce),
    ] {
        city.edit(a, b, k);
    }
    let mut first = None;
    for day in 1..=days {
        for _ in 0..720 {
            city.step();
            if first.is_none() && city.world.ticks.is_multiple_of(30) {
                first = city.world.lots.iter().find_map(|(&id, lot)| {
                    (matches!(lot.kind, Commerce | Industry | Farms) && lot.progress > 0)
                        .then_some(id)
                });
            }
        }
        if day == 1 || day % 30 == 0 || day == days {
            let pop = city.register();
            let firm = first.map(|site| (site, city.investment_report(site)));
            let place = if pop.camping.contains(&founder) {
                "camp"
            } else if pop.housed.contains(&founder) {
                "housed"
            } else {
                "absent"
            };
            let bytes = city.encode()?;
            println!(
                "JOURNEY {}",
                json!({"day":day,"clock":city.world.ticks,"founder":founder,"place":place,"firm":firm,"village":city.village_report(),"homes":city.total.households,"people":pop.present().len(),"bytes":bytes.len()})
            );
            let mut restored = city.clone();
            restored.restore(&bytes)?;
            assert_eq!(restored.register(), pop);
            assert!(restored.world == city.world);
            if let Some(dir) = std::env::var_os("PACING_EVIDENCE") {
                use std::io::Write;
                let path = std::path::PathBuf::from(dir).join(format!("journey-{day}.save"));
                std::fs::File::create_new(path)
                    .and_then(|mut f| f.write_all(&bytes))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
