use super::*;
use std::time::{Duration, Instant};

fn sample(city: &mut City, ticks: u64) -> BTreeMap<&'static str, Duration> {
    let mut sums = BTreeMap::new();
    for _ in 0..ticks {
        let mut timestamp = Instant::now();
        city.step_marked(|stage| {
            *sums.entry(stage).or_insert(Duration::ZERO) += timestamp.elapsed();
            timestamp = Instant::now();
        });
    }
    sums
}

#[test]
fn tick_probe_preserves_the_world() -> Result<(), String> {
    let mut city = metro(1)?;
    let mut control = city.clone();
    let measured = sample(&mut city, 24);
    assert_eq!(measured.len(), 7);
    for _ in 0..24 {
        control.step();
    }
    assert_eq!(city.encode()?, control.encode()?);
    Ok(())
}

#[test]
#[ignore = "release simulation stage timings"]
fn tick_probe_large() -> Result<(), String> {
    for rows in [1, 4, 19] {
        let mut city = metro(rows)?;
        for _ in 0..1440 {
            city.step();
        }
        for (stage, total) in sample(&mut city, 120) {
            println!(
                "people={} {stage} ns/step={}",
                city.total.people,
                total.as_nanos() / 120
            );
        }
    }
    Ok(())
}
