//! Two-level Alder Vale. Run cargo run --release --locked -p observer-sim --example metro
//! Optional row count per level (1..19) permits smaller comparison runs.
use observer_sim::meadow::{Use::*, *};
use std::time::Instant;
#[path = "support/memory.rs"]
mod profile_memory;
const CAP: [u32; 5] = [36, 12, 16, 30, 24];
fn main() -> Result<(), String> {
    let rows = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "19".into())
        .parse::<i32>()
        .map_err(|e| e.to_string())?;
    if !(1..=19).contains(&rows) {
        return Err("Use 1..19 rows per level".into());
    }
    let mut c = City::new(46, CAP);
    let start = Instant::now();
    for layer in 0..2 {
        let at = |x, z| layer * PLANE + tile(x, z).unwrap();
        if layer == 1 {
            c.build_layer(at(0, 0), at(95, rows * 5 - 1), Build::Dig)?;
        }
        for row in 0..rows {
            let z = 5 * row + 3;
            for x in [0, 48] {
                for (a, b, y, k) in [
                    (0, 46, 0, Road),
                    (0, 43, 1, Homes),
                    (0, 10, -3, Farms),
                    (11, 18, -1, Commerce),
                    (19, 28, -1, Industry),
                    (29, 36, -1, Commerce),
                    (37, 46, -3, Farms),
                ] {
                    let end = if y < 0 { -1 } else { y };
                    if c.edit(at(x + a, z + y), at(x + b, z + end), k) == 0 {
                        return Err(format!("layer {layer} empty {k:?} at {x},{z}"));
                    }
                }
            }
        }
    }
    let setup = start.elapsed();
    let mut low = c.world.finance.cash;
    let mut missing = 0u64;
    let mut shortages = Vec::new();
    let mut step = |c: &mut City| {
        c.step();
        assert!(!c.world.finance.unlimited);
        if c.world.ticks.is_multiple_of(MEAL_INTERVAL) {
            let missed = c.world.economy.relief.missed;
            missing += u64::from(missed);
            if missed > 0 {
                shortages.push((c.world.ticks, missed));
            }
        }
        low = low.min(c.world.finance.cash);
    };
    let start = Instant::now();
    // The next 720 ticks after this checkpoint include a weekly regional review.
    for i in 1..=4320 {
        step(&mut c);
        if i % 360 == 0 {
            eprintln!(
                "tick {i} residents {} cash {} elapsed {:?}",
                c.total.people,
                c.world.finance.cash,
                start.elapsed()
            );
        }
    }
    let growth = start.elapsed();
    let start = Instant::now();
    let data = c.encode()?;
    let encoded = start.elapsed();
    let mut other = City::new(46, CAP);
    let start = Instant::now();
    other.restore(&data)?;
    let restored = start.elapsed();
    assert!(other.world == c.world);
    println!(
        "Two copies and save, working set and process peak bytes {:?}",
        profile_memory::memory()
    );
    let mut times = Vec::new();
    for _ in 0..720 {
        let start = Instant::now();
        step(&mut c);
        times.push(start.elapsed().as_micros());
        other.step();
    }
    let review_us = times[479];
    times.sort_unstable();
    assert!(other.world == c.world && c.valid_finance() && c.world.economy.conserved());
    let e = &c.world.economy;
    let count = e.residents.len();
    assert_eq!(count, c.total.people as usize);
    let f = &c.world.finance;
    println!("shortages (tick, portions) {shortages:?}");
    println!("weekly_review_us={review_us} rows={rows} residents={count} households={} jobs={} cash={} floor={low} arrears={} imports={} delivered={} missed={missing} setup={setup:?} growth={growth:?} bytes={} encode={encoded:?} restore={restored:?} median_us={} p95_us={} max_us={} replay=true unlimited=false",c.total.households,e.residents.values().filter(|r|r.job.is_some()).count(),f.cash,f.arrears,e.relief.imported,e.received,data.len(),times[times.len()/2],times[times.len()*95/100],times.last().unwrap());
    assert!(f.arrears == 0 && low > 0);
    if rows == 19 && count < 10_000 {
        return Err(format!("Only {count} residents"));
    }
    Ok(())
}
