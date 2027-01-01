//! Shared simulation workers. Scope work to the current tick and keep a
//! serial fallback on constrained hosts. Worker threads never own game state.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::LazyLock;

static POOL: LazyLock<Option<ThreadPool>> = LazyLock::new(|| {
    let threads = std::thread::available_parallelism()
        .ok()?
        .get()
        .saturating_sub(1);
    if threads < 2 {
        return None;
    }
    ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|i| format!("town-{i}"))
        .build()
        .ok()
});

#[cfg(test)]
thread_local! {static REPLAY:std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};}

fn selected_pool() -> Option<&'static ThreadPool> {
    #[cfg(test)]
    if let Some(n) = REPLAY.get() {
        static TEST_POOLS: LazyLock<[ThreadPool; 2]> = LazyLock::new(|| {
            [2, 4].map(|threads| {
                ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap()
            })
        });
        return match n {
            1 => None,
            2 => Some(&TEST_POOLS[0]),
            4 => Some(&TEST_POOLS[1]),
            _ => unreachable!(),
        };
    }
    POOL.as_ref()
}

#[test]
fn worker_counts_match_serial_city_after_reload() -> Result<(), String> {
    // Force the parallel branches on a small street so debug CI exercises
    // them without building the full release metropolis.
    let mut start = super::metro(1)?;
    for _ in 0..430 {
        start.step();
    }
    let replay = |n| {
        REPLAY.set(Some(n));
        let mut c = start.clone();
        for i in 0..96 {
            c.step();
            if i == 48 {
                c.restore(&c.encode()?)?;
            }
        }
        REPLAY.set(None);
        c.encode()
    };
    let serial = replay(1)?;
    for n in [2, 4] {
        assert!(replay(n)? == serial, "workers={n}");
    }
    Ok(())
}

pub(super) fn scope<'scope, T>(
    parallel: bool,
    f: impl FnOnce(Option<&rayon::Scope<'scope>>) -> T,
) -> T {
    if parallel {
        if let Some(pool) = selected_pool() {
            return pool.in_place_scope(|scope| f(Some(scope)));
        }
    }
    f(None)
}
/// Parallelize only immutable decisions. Indexed collection preserves source
/// order, including the tie-breaks used when workers compete for a post.
pub(super) fn ordered<I, T, F>(items: I, grain: usize, decide: F) -> Vec<T>
where
    I: ExactSizeIterator,
    I::Item: Send,
    T: Send,
    F: Fn(I::Item) -> T + Send + Sync,
{
    use rayon::prelude::*;
    #[cfg(test)]
    let grain = if REPLAY.get().is_some() { 4 } else { grain };
    if items.len() >= grain * 2 {
        if let Some(pool) = selected_pool() {
            let work: Vec<_> = items.collect();
            return pool.install(|| {
                work.into_par_iter()
                    .with_min_len(grain)
                    .map(decide)
                    .collect()
            });
        }
    }
    items.map(decide).collect()
}
#[test]
fn plans_preserve_decision_order() {
    let serial = ordered(0..4000usize, 4096, |n| n % 7);
    for grain in [12, 200, 512] {
        assert_eq!(ordered(0..4000usize, grain, |n| n % 7), serial);
    }
}

/// Spread the expensive wards first. Group sizing affects timing only,
/// since no two towns can touch the same records during the local tick.
pub(super) fn balance<T>(
    mut items: Vec<T>,
    threads: usize,
    cost: impl Fn(&T) -> usize,
) -> Vec<Vec<T>> {
    let count = threads.max(1).min(items.len());
    let mut loads = vec![0; count];
    let mut groups: Vec<Vec<T>> = (0..count).map(|_| Vec::new()).collect();
    items.sort_by_key(|t| std::cmp::Reverse(cost(t)));
    for item in items {
        let at = (0..count).min_by_key(|&i| loads[i]).unwrap();
        loads[at] += cost(&item);
        groups[at].push(item);
    }
    groups
}
#[test]
fn balance_splits_neighbouring_large_towns() {
    let batches = balance(vec![900, 900, 2, 2, 1, 1], 2, |&n| n);
    assert_eq!(batches, vec![vec![900, 2, 1], vec![900, 2, 1]]);
    assert!(balance(Vec::<usize>::new(), 2, |&n| n).is_empty());
}

pub(super) fn independent<T: Send>(items: Vec<T>, grain: usize, work: impl Fn(T) + Send + Sync) {
    use rayon::prelude::*;
    #[cfg(test)]
    let grain = if REPLAY.get().is_some() { 4 } else { grain };
    if items.len() >= grain * 2 {
        if let Some(pool) = selected_pool() {
            return pool.install(|| items.into_par_iter().with_min_len(grain).for_each(work));
        }
    }
    items.into_iter().for_each(work);
}

#[test]
fn independent_jobs_visit_each_slot_once() {
    let mut values = vec![1; 3000];
    independent(values.iter_mut().collect(), 256, |x| *x += 1);
    assert!(values.iter().all(|&n| n == 2));
}

pub(super) fn join<A: Send, B: Send>(
    left: impl FnOnce() -> A + Send,
    right: impl FnOnce() -> B + Send,
) -> (A, B) {
    if let Some(pool) = selected_pool() {
        pool.join(left, right)
    } else {
        (left(), right())
    }
}

#[test]
fn shared_pool_joins_before_publication() {
    let mut slots = [0, 0];
    for _ in 0..8 {
        let [a, b] = &mut slots;
        join(|| *a += 1, || *b += 2);
    }
    assert_eq!(slots, [8, 16]);
}
