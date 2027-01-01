//! Index stalls once per dispatch by freight network, walking district and door.
//! Update the incoming balance after each assignment in the original farm order.
use super::*;
pub(super) struct Stall {
    id: Id,
    district: Id,
    front: Id,
    level: u32,
    capacity: u32,
}
pub(super) fn index(
    city: &City,
    markets: &BTreeMap<Id, Vec<Id>>,
    e: &Economy,
    inbound: &BTreeMap<Id, u32>,
    gaps: &mut BTreeMap<Id, [u32; 2]>,
) -> BTreeMap<Id, Vec<Stall>> {
    markets
        .iter()
        .map(|(&net, shops)| {
            let stalls = shops
                .iter()
                .map(|&id| {
                    let district = city.district(id).unwrap();
                    let level = e.stock.get(&id).copied().unwrap_or_default()
                        + inbound.get(&id).copied().unwrap_or_default();
                    if let Some(row) = gaps.get_mut(&district) {
                        for n in row {
                            *n = n.saturating_sub(level);
                        }
                    }
                    Stall {
                        id,
                        district,
                        front: city.world.plots[&id].front,
                        level,
                        capacity: 72 + city.world.enterprises.storage_bonus(id),
                    }
                })
                .collect();
            (net, stalls)
        })
        .collect()
}
// Farms finish independently, then compete for the same stalls. Keep the
// chosen market and its district demand synchronized under one mutable borrow.
pub(super) fn reserve(
    stalls: &mut [Stall],
    door: Id,
    gaps: &mut BTreeMap<Id, [u32; 2]>,
    cargo: u32,
) -> Option<Id> {
    let stall = choose(stalls, door, gaps)?;
    stall.level += cargo;
    if let Some(row) = gaps.get_mut(&stall.district) {
        for n in row {
            *n = n.saturating_sub(cargo);
        }
    }
    Some(stall.id)
}

#[test]
fn competing_dispatches_cannot_claim_the_same_shortage() {
    let mut stalls = [
        Stall {
            id: 2,
            district: 1,
            front: 4,
            level: 36,
            capacity: 72,
        },
        Stall {
            id: 5,
            district: 2,
            front: 8,
            level: 36,
            capacity: 72,
        },
    ];
    let mut gaps = BTreeMap::from([(1, [1, 20]), (2, [9, 12])]);
    assert_eq!(reserve(&mut stalls, 4, &mut gaps, 36), Some(5));
    assert_eq!(gaps[&2], [0, 0]);
    assert_eq!(reserve(&mut stalls, 8, &mut gaps, 36), Some(2));
    let settled = gaps.clone();
    assert_eq!(reserve(&mut stalls, 4, &mut gaps, 36), None);
    assert_eq!(settled, gaps);
}
fn choose<'a>(
    stalls: &'a mut [Stall],
    a: Id,
    gaps: &BTreeMap<Id, [u32; 2]>,
) -> Option<&'a mut Stall> {
    stalls
        .iter_mut()
        .filter(|s| s.level < s.capacity)
        .min_by_key(|s| {
            let gap = gaps.get(&s.district).copied().unwrap_or_default();
            let b = s.front;
            let distance = (a % SIDE).abs_diff(b % SIDE)
                + (a % PLANE / SIDE).abs_diff(b % PLANE / SIDE)
                + 4 * floor(a).abs_diff(floor(b));
            (std::cmp::Reverse(gap), s.level, distance)
        })
}
#[test]
fn stalls_preserve_need_then_distance_then_stable_order() {
    let stall = |id, front, district| Stall {
        id,
        district,
        front,
        level: 0,
        capacity: 72,
    };
    let mut rows = [stall(7, 5, 1), stall(3, 3, 1), stall(6, 40, 2)];
    let gaps = BTreeMap::from([(2, [1, 0])]);
    let first = choose(&mut rows, 4, &gaps).unwrap();
    assert_eq!(first.id, 6);
    first.level = 72;
    assert_eq!(choose(&mut rows, 4, &gaps).unwrap().id, 7);
    assert_eq!(choose(&mut rows, 2, &gaps).unwrap().id, 3);
}
