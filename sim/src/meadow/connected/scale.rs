//! Stress full, interacting settlements. Use real plots, household admission,
//! jobs, municipal accounts and transport contracts. No population multipliers.
use super::*;
use std::time::Instant;

fn city(target: usize) -> Result<City, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let gate = tile(44, 46).unwrap();
    let edge = tile(123, 46).unwrap();
    c.author(creator::Action::Village, gate, gate)?;
    c.edit(gate, edge, Road);
    c.edit(edge, c.east_exit(), Road);
    c.trade_action(gate, TradeAction::Gate)?;
    for _ in 0..720 {
        c.step();
    }
    // As in Lantern Street, exclude construction time from the measurement.
    let mut left = target - c.world.economy.residents.len();
    for z in (1..123).step_by(3).filter(|z| !(40..=55).contains(z)) {
        if left == 0 {
            break;
        }
        c.edit(tile(0, z).unwrap(), tile(121, z).unwrap(), Road);
        for x in 0..122 {
            for id in [tile(x, z - 1).unwrap(), tile(x, z + 1).unwrap()] {
                if left == 0 || river_tile(id) {
                    continue;
                }
                let kind = if x % 7 == 0 && id / SIDE < z as u16 {
                    Industry
                } else {
                    Homes
                };
                if kind == Homes {
                    let people = c.family(id).0.min(3) as usize;
                    if people > left {
                        continue;
                    }
                    left -= people;
                    c.admit(id);
                }
                c.world.lots.insert(id, Lot { kind, progress: 0 });
                let p = c
                    .placement(id, kind)
                    .ok_or_else(|| format!("Entrance {x} {z}"))?;
                c.claim(id, p);
                c.world.lots.get_mut(&id).unwrap().progress = 6;
            }
        }
    }
    c.rebuild();
    c.undo.clear();
    c.world.economy.spares = 100;
    assert_eq!(c.world.economy.residents.len(), target);
    Ok(c)
}

fn ring(total: usize, n: usize) -> Result<(Realm, City), String> {
    let mut realm = Realm::create(92);
    let base = city(total / n)?;
    for i in 0..n {
        realm.add(
            if i == 0 && !total.is_multiple_of(n) {
                city(total / n + total % n)?
            } else {
                base.clone()
            },
            None,
        )?;
    }
    for from in 0..n {
        let to = (from + 1) % n;
        let key = Key {
            from: from as u64 + 1,
            to: to as u64 + 1,
            cargo: Cargo::Tools,
        };
        for j in [from, to] {
            realm.book.active = j;
            realm.book.adjust(key, 0, 10)?;
        }
    }
    realm.activate(0)
}

#[test]
#[ignore = "Release-mode connected population benchmark"]
fn linked_populations() -> Result<(), String> {
    for (total, n) in [(25000, 3), (50000, 5), (100000, 6)] {
        let (mut realm, mut live) = ring(total, n)?;
        let mut steps = Vec::new();
        let mut local = Vec::new();
        let mut region = Vec::new();
        for _ in 0..48 {
            let t = Instant::now();
            let mut boundary = t;
            realm.advance_towns(&mut live, true, || boundary = Instant::now());
            let end = Instant::now();
            steps.push((end - t).as_micros());
            local.push((boundary - t).as_micros());
            region.push((end - boundary).as_nanos());
        }
        let dispatch = region[0];
        steps.sort_unstable();
        local.sort_unstable();
        region.sort_unstable();
        println!(
            "REGIONAL people={total} local_p95_us={} regional_p95_ns={} dispatch_ns={dispatch}",
            local[45], region[45]
        );
        assert_eq!(realm.book.lines.len(), n);
        for line in &realm.book.lines {
            assert!(
                line.load
                    .as_ref()
                    .is_some_and(|l| l.qty == 10 && l.elapsed == 47),
                "{}",
                line.status
            );
        }
        for i in 0..n {
            assert_eq!(realm.town(&live, i).world.ticks, 768);
        }
        let bytes = realm.bytes(&live)?;
        let restored = Realm::parse(&bytes, &live)?;
        assert!((0..n).all(|i| realm.town(&live, i).world == restored.town(&live, i).world));
        println!(
            "LINKED people={total} towns={n} routes={} samples=48 p50_us={} p95_us={} bytes={}",
            realm.book.lines.len(),
            steps[23],
            steps[45],
            bytes.len()
        );
    }
    Ok(())
}
