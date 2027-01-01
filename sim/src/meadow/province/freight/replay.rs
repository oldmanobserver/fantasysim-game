//! Differential replay, with one observer changing the active district.
//! The active selection is restored before comparing the complete save.
use super::*;

fn replay(ticks: u64) -> Result<(), String> {
    let (mut control, from, to) = market::pair()?;
    control.clear_markets();
    let who = control.regional_drivers()[0].1;
    let mut watching = control.clone();
    watching.enter_district(from)?;
    let paused = watching.encode()?;
    for _ in 0..12 {
        let _ = watching.local_vehicles_at(0.5);
        let _ = watching.resident_history(who);
        let _ = watching.staffing_audit();
    }
    assert_eq!(paused, watching.encode()?);
    for start in (0..ticks).step_by(12) {
        let batch = (ticks - start).min(12);
        for _ in 0..batch {
            control.step();
        }
        for k in 0..batch {
            if start == 0 && k == 1 {
                assert!(!watching.wagons().is_empty());
                watching.restore(&watching.encode()?)?;
            }
            watching.step();
            if start < 120 {
                let _ = watching.regional_drivers();
                let _ = watching.resident_history(who);
                let _ = watching.local_vehicles_at(0.25);
            }
        }
        if start < 720 && start % 60 == 0 {
            let watched = watching.district_number();
            watching.enter_district(control.district_number())?;
            assert!(
                watching.encode()? == control.encode()?,
                "cross-border replay diverged after {} ticks",
                start + batch
            );
            watching.enter_district(if watched == from { to } else { from })?;
        }
        if start % 720 == 0 || start + batch == ticks {
            for map in [from, to] {
                let a = control.regional_city(map).unwrap();
                let b = watching.regional_city(map).unwrap();
                assert!(a.world == b.world, "map {map}, tick {}", start + batch);
                assert!(
                    b.world.economy.conserved() && b.valid_finance(),
                    "map {map}, tick {}",
                    start + batch
                );
            }
        }
    }
    watching.enter_district(to)?;
    watching.restore(&watching.encode()?)?;
    assert!(watching.world.economy.realm_in >= u64::from(LOAD));
    assert!(
        control.encode()? == watching.encode()?,
        "regional commitments diverged at {ticks}"
    );
    Ok(())
}
#[test]
fn observe_delivery() -> Result<(), String> {
    replay(720)
}
#[test]
#[ignore = "Run a full ninety-day season in release mode"]
fn observe_season() -> Result<(), String> {
    replay(720 * 90)
}

#[test]
fn interrupted_border_saves_keep_last_good_world() -> Result<(), String> {
    let (mut city, from, to) = market::pair()?;
    city.clear_markets();
    let mut reference = city.clone();
    let timer = std::time::Instant::now();
    let mut peak = 0;
    for turn in 0..12 {
        for _ in 0..60 {
            city.step();
            reference.step();
        }
        city.enter_district(if turn % 2 == 0 { from } else { to })?;
        let bytes = city.encode()?;
        peak = peak.max(bytes.len());
        assert!(city.restore(&bytes[..bytes.len() / 2]).is_err());
        assert!(city.encode()? == bytes);
        city.restore(&bytes)?;
        assert!(city.encode()? == bytes);
    }
    reference.enter_district(to)?;
    assert!(city.encode()? == reference.encode()?);
    println!(
        "12 restores with interrupted writes, peak save {peak} B, {:?}",
        timer.elapsed()
    );
    Ok(())
}
