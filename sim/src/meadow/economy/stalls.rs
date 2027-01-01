//! Index stalls once per dispatch by freight network, walking district and door.
//! Update the incoming balance after each assignment in the original farm order.
use super::*;
pub(super) struct Stall {
    pub id: Id,
    pub district: Id,
    front: Id,
    pub level: u32,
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
pub(super) fn choose<'a>(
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
