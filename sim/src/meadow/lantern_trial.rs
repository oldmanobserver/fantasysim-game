//! Reproducible Free Build edits for review captures and mixed-load timing.
use super::*;
use serde_json::{json, Value};
use std::time::Instant;
fn at(x: i32, z: i32) -> Id {
    tile(x, z).unwrap()
}
pub fn lantern_town() -> Result<City, String> {
    let mut c = trade_fixture();
    for (a, b) in [
        (at(43, 48), at(43, 43)),
        (at(43, 43), at(49, 43)),
        (at(49, 43), at(49, 48)),
    ] {
        c.edit(a, b, Stone);
    }
    c.street_action(at(44, 48), at(48, 48), StreetAction::Designate)?;
    c.utility_action(at(42, 48), UtilityAction::Source)?;
    c.utility_action(at(43, 48), UtilityAction::Sanitation)?;
    // Dispatch at 08:46 so the cart reaches the branch as the market opens.
    for _ in 0..5 {
        c.step();
    }
    c.trade_action(at(41, 48), TradeAction::Dispatch)?;
    Ok(c)
}

// Populate at plot level so the timer excludes thousands of construction turns.
// Each additional street is an independent job market with its own commuters.
fn populate(c: &mut City, target: usize) -> Result<(), String> {
    let mut remaining = target
        .checked_sub(c.world.economy.residents.len())
        .ok_or("Target below baseline")?;
    for z in (1..i32::from(SIDE) - 1)
        .step_by(3)
        .filter(|z| *z < 38 || *z > 60)
    {
        if remaining == 0 {
            break;
        }
        c.edit(at(0, z), at(95, z), Road);
        for x in 0..96 {
            for id in [at(x, z - 1), at(x, z + 1)] {
                if remaining == 0 {
                    break;
                }
                if river_tile(id) {
                    continue;
                }
                let kind = if x % 4 == 0 && id / SIDE == z as u16 - 1 {
                    Industry
                } else {
                    Homes
                };
                if kind == Homes {
                    // Both rows are single-tile plots, with room for three.
                    let n = c.family(id).0.min(3) as usize;
                    if n > remaining {
                        continue;
                    }
                    remaining -= n;
                    c.admit(id);
                }
                c.world.lots.insert(id, Lot { kind, progress: 0 });
                let p = c.placement(id, kind).ok_or("No entrance")?;
                c.claim(id, p);
                c.world.lots.get_mut(&id).unwrap().progress = 6;
            }
        }
    }
    c.rebuild();
    c.undo.clear();
    if remaining != 0 || c.world.economy.residents.len() != target {
        return Err(format!(
            "Expected {target} residents, found {} with {remaining} still to place",
            c.world.economy.residents.len()
        ));
    }
    Ok(())
}

fn measure(target: usize) -> Result<Value, String> {
    let mut c = lantern_town()?;
    populate(&mut c, target)?;
    let mut times = vec![];
    let mut restored = City::new(c.world.seed, c.capacity);
    let mut size = 0;
    let mut load = 0;
    let mut moved = 0;
    for n in 0..96 {
        if n == 4 {
            let bytes = c.encode()?;
            size = bytes.len();
            let t = Instant::now();
            restored.restore(&bytes)?;
            load = t.elapsed().as_micros();
        }
        let t = Instant::now();
        c.step();
        times.push(t.elapsed().as_micros());
        moved += c
            .world
            .economy
            .residents
            .values()
            .filter(|r| r.next != r.at)
            .count();
        if n >= 4 {
            restored.step();
        }
    }
    times.sort_unstable();
    if restored.world != c.world
        || !c.world.economy.conserved()
        || !c.valid_trade()
        || !c.world.trade.detour_completed()
        || moved == 0
    {
        return Err("Mixed load replay drift".into());
    }
    Ok(
        json!({"residents":target,"resident_steps":target*96,"walking_steps":moved,"ticks":96,"median_us":times[48],"p95_us":times[91],"max_us":times[95],"save_bytes":size,"restore_us":load,"replay":true,"ledger":c.trade_info(at(41,48))}),
    )
}
/// Build an ordinary street population just before midnight. Measure a full
/// daily posting separately from the 96-tick mixed movement benchmark.
fn large_midnight(target: usize) -> Result<Value, String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    while city.world.ticks < 478 {
        city.step();
    }
    populate(&mut city, target)?;
    city.step();
    let checkpoint = city.encode()?;
    let mut copy = City::new(46, city.capacity);
    copy.restore(&checkpoint)?;
    let clock = Instant::now();
    city.step();
    let elapsed = clock.elapsed().as_micros();
    copy.step();
    let saved = city.encode()?;
    if copy.world != city.world
        || !city.world.economy.conserved()
        || city.world.journals.entries() != target
    {
        return Err("Daily social replay mismatch".into());
    }
    copy.restore(&saved)?;
    if copy.world != city.world {
        return Err("Post-midnight restore mismatch".into());
    }
    Ok(
        json!({"population":target,"pages":city.world.journals.entries(),"save_bytes":saved.len(),"elapsed_us":elapsed,"replay":true}),
    )
}
#[test]
fn social_replay() {
    large_midnight(256).unwrap();
}
pub fn lantern_check() -> Result<Value, String> {
    let street = street_check()?;
    let customs = trade_check()?;
    let utilities = utility_check()?;
    let mut trials = vec![];
    for target in [256, 1000, 10000] {
        trials.push(measure(target)?);
    }
    Ok(
        json!({"midnight":large_midnight(10000)?,"street":street,"customs":customs,"utilities":utilities,"trials":trials}),
    )
}
#[test]
fn full_load_fits_without_overcrowding() -> Result<(), String> {
    let mut c = lantern_town()?;
    populate(&mut c, 10_000)?;
    assert!(!c.short_on_housing());
    Ok(())
}

#[test]
fn mixed_load_replay() {
    measure(256).unwrap();
}
