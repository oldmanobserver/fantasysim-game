//! Run with cargo run --release -p observer-sim --example projection.
use observer_sim::meadow::{Use::*, *};
use std::time::Instant;
const CAP: [u32; 5] = [36, 12, 16, 30, 24];
fn town(rows: i32, width: i32) -> City {
    let mut c = City::new(46, CAP);
    for row in 0..rows {
        let z = 8 + row * 10;
        for (x, y, u, v, k) in [
            (8, z, 78, z, Road),
            (8, z + 1, 7 + width, z + 3, Homes),
            (12, z - 4, 23, z - 1, Farms),
            (24, z - 2, 31, z - 1, Commerce),
        ] {
            assert!(c.edit(tile(x, y).unwrap(), tile(u, v).unwrap(), k) > 0);
        }
    }
    c
}
fn measure(mut base: City, years: u64) {
    for _ in 0..140 {
        base.step();
    }
    assert!(!base.world.finance.unlimited);
    let mut times = [0; 3];
    let mut check = None;
    for t in &mut times {
        let mut c = base.clone();
        let start = Instant::now();
        c.project(years * 365, None);
        *t = start.elapsed().as_micros();
        assert!(!c.world.finance.unlimited);
        assert_eq!(c.day(), base.day() + years * 365);
        let hash = crc32fast::hash(&c.encode().unwrap());
        assert_eq!(*check.get_or_insert(hash), hash);
    }
    times.sort();
    println!(
        "{} homes {years} years {} us CRC {:08x}",
        base.world
            .lots
            .values()
            .filter(|l| l.kind == Homes && l.built())
            .count(),
        times[1],
        check.unwrap()
    );
}
fn main() {
    measure(town(1, 1), 1000);
    measure(neighborhood(46, CAP), 100);
    measure(town(7, 70), 10);
}
