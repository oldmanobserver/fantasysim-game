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
            for c in self.others.values_mut() {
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
        let mut towns: Vec<_> = self.others.values_mut().collect();
        let batch = towns.len().div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            let mut groups = towns.chunks_mut(batch);
            let local = groups.next();
            for group in groups {
                scope.spawn(move || {
                    for c in group {
                        c.step();
                    }
                });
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
