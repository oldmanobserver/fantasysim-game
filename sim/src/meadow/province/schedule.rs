//! Only occupied registries are stepped. Districts share no references while
//! advancing. Settle arrivals after all districts reach the same tick.
use super::*;
impl Province {
    pub(in crate::meadow) fn advance(&mut self) {
        if self.others.len() < 4
            || self
                .others
                .values()
                .map(|c| u64::from(c.total.people))
                .sum::<u64>()
                < 1800
        {
            for (&site, c) in &mut self.others {
                c.inactive_context = (site, self.state.capital);
                c.step();
            }
            return;
        }
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(6);
        self.advance_groups(threads);
    }
    fn advance_groups(&mut self, threads: usize) {
        let towns: Vec<_> = self
            .others
            .iter_mut()
            .map(|(&site, c)| {
                c.inactive_context = (site, self.state.capital);
                c
            })
            .collect();
        let batches = workers::balance(towns, threads, |c| {
            c.world.economy.residents.len() + c.world.plots.len() + 1
        });
        workers::scope(threads > 1, |scope| {
            let mut groups = batches.into_iter();
            let local = groups.next();
            for group in groups {
                let run = move || {
                    for c in group {
                        c.step();
                    }
                };
                if let Some(scope) = scope {
                    scope.spawn(move |_| run());
                } else {
                    run();
                }
            }
            if let Some(group) = local {
                for c in group {
                    c.step();
                }
            }
        });
    }
}

#[cfg(test)]
fn populated(n: u16) -> Result<City, String> {
    let base = City::neighborhood_match([36, 12, 16, 30, 24])?;
    let mut c = base.clone();
    c.open_province(Extent::Legendary);
    let p = c.province.as_mut().unwrap();
    for i in 0..n - 1 {
        p.state.epochs.insert(i, 0);
        p.others.insert(i, base.clone());
    }
    Ok(c)
}
/// Compare the identical stadium, village streets and farm layout on two map extents.
/// Measure the road itinerary rather than multiplying straight-line coordinates.
#[test]
fn land_and_distance_control() -> Result<(), String> {
    let mut rows = Vec::new();
    for extent in [Extent::Village, Extent::County] {
        let mut c = City::league_visit([36, 12, 16, 30, 24], extent)?;
        let home = c.district_number();
        let other = home + 1;
        let area = |town: &City| (0..PLANE).filter(|&i| town.vacant_ground(i, Farms)).count();
        let free = area(&c) + area(c.regional_city(other).unwrap());
        let people = c.region_totals();
        let legs = c.journey_path(home, other).unwrap().len() - 1;
        let trips = c.regional_links().len();
        let bytes = c.encode()?.len();
        let before = std::time::Instant::now();
        c.enter_district(other)?;
        c.enter_district(home)?;
        println!("{}m / {} people / {} free farm cells / {} crossings / {} road cells / {} min before waits / {} bytes / {} us two switches",extent.metres(),people.1,free,trips,legs,legs*2,bytes,before.elapsed().as_micros());
        assert!(free > 0 && trips > 0 && legs > 0);
        rows.push((people, legs, trips, bytes));
    }
    let (a, b) = (rows[0], rows[1]);
    assert_eq!((a.0, a.1, a.2), (b.0, b.1, b.2));
    assert!(b.3.abs_diff(a.3) < a.3 / 10);
    Ok(())
}
#[test]
fn same_books_across_worker_counts() -> Result<(), String> {
    let mut c = populated(7)?;
    let mut d = c.clone();
    for _ in 0..12 {
        c.step();
        let mut p = d.province.take().unwrap();
        p.advance_groups(3);
        d.step();
        d.province = Some(p);
    }
    assert_eq!(c.encode()?, d.encode()?);
    Ok(())
}
#[test]
#[ignore = "Regional throughput and save budget"]
fn regional_week() -> Result<(), String> {
    let mut c = populated(320)?;
    let start = std::time::Instant::now();
    let before = c.region_totals();
    for day in 1..=7 {
        for _ in 0..720 {
            c.step();
        }
        let data = c.encode()?;
        c.restore(&data)?;
        assert_eq!(data, c.encode()?);
        eprintln!(
            "day {day}, start {before:?}, now {:?}, {} bytes, {:.2?}",
            c.region_totals(),
            data.len(),
            start.elapsed()
        );
    }
    Ok(())
}

#[cfg(test)]
fn index_bytes(c: &City) -> usize {
    let mut arrays = std::collections::BTreeSet::new();
    let p = c.province.as_ref().unwrap();
    for city in std::iter::once(c).chain(p.others.values()) {
        for index in [&city.owners, &city.network, &city.freight_net] {
            arrays.insert(index.as_ptr());
        }
    }
    arrays.len() * usize::from(SIZE) * std::mem::size_of::<Id>()
}
#[test]
fn region_shares_empty_indices_but_never_mutations() -> Result<(), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.found_region(Extent::Village);
    city.extend_town(13)?;
    city.extend_town(14)?;
    let bytes = index_bytes(&city);
    assert_eq!(bytes, 2 * usize::from(SIZE) * std::mem::size_of::<Id>());
    let a = tile(44, 46).unwrap();
    city.author(creator::Action::Village, a, a)?;
    let copy = city.clone();
    assert!(Arc::ptr_eq(&city.network, &copy.network));
    assert!(Arc::ptr_eq(&city.network, &city.freight_net));
    let i = tile(20, 20).unwrap();
    assert_eq!(city.edit(i, i, Road), 1);
    assert_ne!(city.network[i as usize], SIZE);
    assert_eq!(copy.network[i as usize], SIZE);
    assert_eq!(city.regional_city(13).unwrap().network[i as usize], SIZE);
    assert!(index_bytes(&city) > bytes);
    let data = city.encode()?;
    city.restore(&data)?;
    assert_eq!(city.encode()?, data);
    Ok(())
}

/// Rebuild from an archive first so populated wards own independent indices.
/// Measure only live route/parcel arrays, not process memory or GPU resources.
#[test]
#[ignore = "Regional scaling and archive budget"]
fn compare_settlements() -> Result<(), String> {
    use std::time::Instant;
    for count in [1u16, 12] {
        for occupied in [false, true] {
            let mut city = if occupied {
                populated(count)?
            } else {
                let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
                c.found_region(Extent::Legendary);
                for i in 1..count {
                    c.extend_town(c.capital_number() + i)?;
                }
                c
            };
            city.restore(&city.encode()?)?;
            let before = city.region_totals();
            let start = Instant::now();
            for _ in 0..720 {
                city.step();
            }
            let ticks = start.elapsed();
            let start = Instant::now();
            let data = city.encode()?;
            let save = start.elapsed();
            let start = Instant::now();
            city.restore(&data)?;
            let load = start.elapsed();
            assert_eq!(city.encode()?, data);
            eprintln!("wards={count} occupied={occupied} residents={}->{} day={ticks:.2?} index_bytes={} unshared_bytes={} archive={} encode={save:.2?} restore={load:.2?}",before.1,city.region_totals().1,index_bytes(&city),usize::from(count)*3*usize::from(SIZE)*std::mem::size_of::<Id>(),data.len());
        }
    }
    Ok(())
}
