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

pub(super) fn scope<'scope, T>(
    parallel: bool,
    f: impl FnOnce(Option<&rayon::Scope<'scope>>) -> T,
) -> T {
    if parallel {
        if let Some(pool) = POOL.as_ref() {
            return pool.in_place_scope(|scope| f(Some(scope)));
        }
    }
    f(None)
}
pub(super) fn join<A: Send, B: Send>(
    left: impl FnOnce() -> A + Send,
    right: impl FnOnce() -> B + Send,
) -> (A, B) {
    if let Some(pool) = POOL.as_ref() {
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
