//! cargo run --release --locked -p observer-sim --example scale66 -- 7 10
//! Optional live days and archive years. One JSON record per regular-funds run.
//! Working sets are process-wide. The high-water mark includes earlier runs.
use observer_sim::meadow::{Use::*, *};
use serde_json::{json, Value};
use std::time::Instant;

const CAP: [u32; 5] = [36, 12, 16, 30, 24];
const DAY: u64 = 720;

#[cfg(windows)]
fn memory() -> Option<[u64; 2]> {
    let script = format!(
        "$p=Get-Process -Id {}; $p.WorkingSet64; $p.PeakWorkingSet64",
        std::process::id()
    );
    let report = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok()?;
    let s = std::str::from_utf8(&report.stdout).ok()?;
    let mut numbers = s.split_whitespace().filter_map(|n| n.parse().ok());
    Some([numbers.next()?, numbers.next()?])
}
#[cfg(target_os = "linux")]
fn memory() -> Option<[u64; 2]> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let read = |name: &str| -> Option<u64> {
        Some(
            s.lines()
                .find(|line| line.starts_with(name))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()?
                * 1024,
        )
    };
    Some([read("VmRSS:")?, read("VmHWM:")?])
}
#[cfg(not(any(windows, target_os = "linux")))]
fn memory() -> Option<[u64; 2]> {
    None
}

fn town(seed: u32, stone: bool) -> Result<City, String> {
    let mut c = City::new(seed, CAP);
    // Independent districts prevent a well-served street hiding a local failure.
    for row in 0..6 {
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

fn snapshot(c: &City) -> Value {
    let f = &c.world.finance;
    json!({"day":c.day(),"people":c.total.people,"homes":c.total.households,"cash":f.cash,"net30":f.monthly_net(),"tax":f.tax,"arrears":f.arrears,"hardship":f.hardship,"unlimited":f.unlimited})
}

fn checkpoint(c: &City) -> Result<(City, Value), String> {
    assert!(!c.world.finance.unlimited && c.valid_finance() && c.world.economy.conserved());
    let start = Instant::now();
    let save = c.encode()?;
    let write = start.elapsed().as_micros();
    let mut loaded = City::new(c.world.seed, CAP);
    let start = Instant::now();
    loaded
        .restore(&save)
        .map_err(|msg| format!("Seed {} D{}: {msg}", c.world.seed, c.day()))?;
    let read = start.elapsed().as_micros();
    if c.world != loaded.world {
        return Err(format!("Different world at D{}", c.day()));
    }
    Ok((
        loaded,
        json!({"bytes":save.len(),"encode_us":write,"restore_us":read,"crc":crc32fast::hash(&save)}),
    ))
}

fn profile(seed: u32, stone: bool, days: u64, years: u64) -> Result<(), String> {
    let mut c = town(seed, stone)?;
    let mut low = c.world.finance.cash;
    let mut missed = 0u64;
    let mut gaps = Vec::new();
    let mut samples = Vec::new();
    let mut peak = 0;
    let mut first = Value::Null;
    let mut first_memory = None;
    for day in 1..=days {
        let start = Instant::now();
        for _ in 0..DAY {
            c.step();
            let w = &c.world;
            assert!(!w.finance.unlimited);
            if w.ticks.is_multiple_of(MEAL_INTERVAL) {
                missed += u64::from(w.economy.relief.missed);
                if w.economy.relief.missed > 0 && gaps.len() < 16 {
                    gaps.push((
                        w.ticks,
                        w.economy.relief.missed,
                        c.total.people,
                        w.economy.received,
                    ));
                }
            }
            low = low.min(w.finance.cash);
            peak = peak.max(c.total.people);
        }
        samples.push(start.elapsed().as_micros());
        if day == 1 {
            first = snapshot(&c);
            first_memory = memory();
        }
    }
    if peak < 1000 {
        return Err(format!("Only {peak} residents for seed {seed}"));
    }
    let live = snapshot(&c);
    let live_memory = memory();
    let (mut copy, initial_save) = checkpoint(&c)?;
    let before = c.day();
    let start = Instant::now();
    c.project(years * 360, None);
    let projected_us = start.elapsed().as_micros();
    assert_eq!(c.day(), before + years * 360);
    copy.project(years * 360, None);
    assert!(
        c.world == copy.world,
        "archive continuation diverged for seed {seed}"
    );
    drop(copy);
    let end = snapshot(&c);
    let end_memory = memory();
    let (mut restored, final_save) = checkpoint(&c)?;
    // Cross a live midnight from the archived state.
    for _ in 0..DAY {
        c.step();
        restored.step();
    }
    assert!(
        c.world == restored.world
            && c.valid_finance()
            && c.world.economy.conserved()
            && !c.world.finance.unlimited
    );
    let startup = samples.remove(0);
    samples.sort_unstable();
    println!(
        "{}",
        json!({
            "shortfalls":gaps,"seed":seed,"stone":stone,"first":first,"live_days":days,"live":live,
            "peak_people":peak,"low_live_cash":low,"missed_portions":missed,
            "opening_us":startup,"median_day_us":samples[samples.len()/2],"slowest_day_us":samples.last(),
            "archive_years":years,"archive_us":projected_us,"archive":end,
            "save_live":initial_save,"save_archive":final_save,"continued":snapshot(&c),"replay":true,
            "working_set_and_process_peak_bytes":{"opening":first_memory,"live":live_memory,"archive":end_memory}
        })
    );
    Ok(())
}
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let days = args
        .next()
        .unwrap_or_else(|| "7".into())
        .parse::<u64>()
        .map_err(|_| "Invalid live days")?;
    let years = args
        .next()
        .unwrap_or_else(|| "10".into())
        .parse::<u64>()
        .map_err(|_| "Invalid archive years")?;
    if !(2..=3650).contains(&days) || !(1..=1000).contains(&years) {
        return Err("Use 2-3650 live days and 1-1000 archive years".into());
    }
    for (seed, stone) in [(46, false), (91, true)] {
        profile(seed, stone, days, years)?;
    }
    Ok(())
}
