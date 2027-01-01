//! A city's network Arc changes whenever a road graph is rebuilt. Hold only
//! a weak reference so switching worlds does not retain abandoned street data.
use super::*;
use std::cell::RefCell;
use std::sync::Weak;

#[derive(Default)]
struct Hops {
    network: Weak<Vec<Id>>,
    table: Vec<(Id, Id, Id)>,
}
thread_local! {
    static CACHE:RefCell<Hops>=RefCell::new(Hops::default());
    static PENDING:RefCell<VecDeque<Id>>=const{RefCell::new(VecDeque::new())};
}
// A successful early exit can leave nodes behind. Clear before every search.
pub(super) fn queue<T>(search: impl FnOnce(&mut VecDeque<Id>) -> T) -> T {
    PENDING.with_borrow_mut(|buffer| {
        buffer.clear();
        search(buffer)
    })
}
#[test]
fn queue_reuses_capacity_without_stale_frontier() {
    let capacity = queue(|pending| {
        pending.extend(0..100);
        pending.capacity()
    });
    queue(|pending| {
        assert!(pending.is_empty());
        assert_eq!(pending.capacity(), capacity);
    });
}
pub(super) fn cached(
    net: &Arc<Vec<Id>>,
    from: Id,
    end: Id,
    search: impl FnOnce() -> Option<Id>,
) -> Option<Id> {
    CACHE.with_borrow_mut(|cache| {
        const SLOTS: usize = 8192;
        if cache.network.as_ptr() != Arc::as_ptr(net) {
            cache.network = Arc::downgrade(net);
            cache.table.clear();
            cache.table.resize(SLOTS, (SIZE, SIZE, SIZE));
        }
        let slot = ((usize::from(from) * 257) ^ usize::from(end)) % SLOTS;
        let (a, b, hop) = cache.table[slot];
        if (a, b) == (from, end) {
            return Some(hop);
        }
        let next = search()?;
        cache.table[slot] = (from, end, next);
        Some(next)
    })
}
#[test]
fn route_cache_is_local_to_one_street_layout() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(10, 10).unwrap();
    let b = a + 4;
    c.edit(a, b, Road);
    assert_eq!(c.route_step(a, b, false), Some(a + 1));
    assert_eq!(
        cached(&c.network, a, b, || panic!("cache miss")),
        Some(a + 1)
    );
    let original = c.clone();
    c.edit(a + SIDE, b + SIDE, Road);
    c.edit(a + 1, a + 1, Erase);
    for mode in [true, false] {
        assert_eq!(c.route_step(a, b, mode), Some(a + SIDE));
        assert_eq!(original.route_step(a, b, mode), Some(a + 1));
    }
}
