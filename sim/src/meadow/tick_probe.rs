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
#[test]
fn warm_and_restored_indexes_agree() -> Result<(), String> {
    let mut city = metro(1)?;
    for _ in 0..72 {
        city.step();
    }
    let mut restored = City::new(city.world.seed, city.capacity);
    restored.restore(&city.encode()?)?;
    for _ in 0..36 {
        city.step();
        restored.properties = None;
        restored.step();
        assert!(city.encode()? == restored.encode()?);
    }
    Ok(())
}

#[test]
#[ignore = "compare with pre-change metro archives from OBSERVER_REFERENCE_DIR"]
fn match_reference_archives() -> Result<(), String> {
    let dir = std::path::PathBuf::from(
        std::env::var_os("OBSERVER_REFERENCE_DIR")
            .ok_or("Select the baseline archive directory")?,
    );
    for rows in [1, 19] {
        let files = [1440, 1512].map(|tick| (tick, dir.join(format!("ref{rows}-{tick}"))));
        if rows == 19 && std::env::var_os("OBSERVER_SMALL_ONLY").is_some() {
            continue;
        }
        let mut city = metro(rows)?;
        for (tick, file) in files {
            while city.world.ticks < tick {
                city.step();
            }
            let before = std::fs::read(&file).map_err(|e| format!("{} {e}", file.display()))?;
            let bytes = city.encode()?;
            assert!(
                before == bytes,
                "Different simulation state at rows={rows} tick={tick}"
            );
            println!("Exact match rows={rows} tick={tick} bytes={}", bytes.len());
        }
    }
    Ok(())
}
#[test]
#[ignore = "create a new set of local deterministic performance fixtures"]
fn capture_reference_archives() -> Result<(), String> {
    use std::fs;
    let dir = std::path::PathBuf::from(
        std::env::var_os("OBSERVER_REFERENCE_DIR")
            .ok_or("Set OBSERVER_REFERENCE_DIR to a new directory")?,
    );
    fs::create_dir(&dir).map_err(|e| format!("Create fresh fixture folder: {e}"))?;
    for rows in [1, 19] {
        let mut city = metro(rows)?;
        for tick in [1440, 1512] {
            while city.world.ticks < tick {
                city.step();
            }
            let path = dir.join(format!("ref{rows}-{tick}"));
            fs::write(&path, city.encode()?).map_err(|e| e.to_string())?;
            let mut restored = City::new(city.world.seed, city.capacity);
            restored.restore(&fs::read(path).map_err(|e| e.to_string())?)?;
            assert!(restored.encode()? == city.encode()?);
            println!(
                "Captured rows={rows} tick={tick} people={}",
                city.total.people
            );
        }
    }
    Ok(())
}
