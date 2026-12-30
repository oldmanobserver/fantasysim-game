//! Optional surface approach for the paid Copperdeep order. Snapshot the
//! streets at departure so editing a road cannot teleport an existing load.
use super::*;
use std::collections::VecDeque;

impl City {
    pub fn east_exit(&self) -> Id {
        let z = (i32::from(self.reaches()[1].latitude) + i32::from(SIDE)) / 2;
        tile(i32::from(SIDE) - 1, z).unwrap()
    }
    pub(in crate::meadow) fn surface_route(&self, start: Id, end: Id) -> Option<Vec<Id>> {
        if start >= PLANE
            || end >= PLANE
            || self.freight_net[start as usize] == SIZE
            || self.freight_net[start as usize] != self.freight_net[end as usize]
        {
            return None;
        }
        let mut prev = vec![SIZE; usize::from(PLANE)];
        prev[usize::from(start)] = start;
        let mut q = VecDeque::from([start]);
        while let Some(at) = q.pop_front() {
            if at == end {
                let mut path = vec![end];
                let mut curr = end;
                while curr != start {
                    curr = prev[usize::from(curr)];
                    path.push(curr);
                }
                path.reverse();
                return Some(path);
            }
            for next in adjacent(at) {
                let index = usize::from(next);
                if prev[index] == SIZE && self.freight_net[index] != SIZE && self.cart_open(next) {
                    prev[index] = at;
                    q.push_back(next);
                }
            }
        }
        None
    }
    pub(in crate::meadow) fn approach(&self, shop: Id) -> Option<Vec<Id>> {
        let gate = self.world.trade.gate?;
        let mut path = self.surface_route(self.door(shop)?, gate)?;
        path.extend(
            self.surface_route(gate, self.east_exit())?
                .into_iter()
                .skip(1),
        );
        Some(path)
    }
    pub fn approach_blocked(&self) -> bool {
        let c = &self.world.neighbors.circuit;
        if c.approach.is_empty() || (64..320).contains(&c.position) {
            return false;
        }
        let t = if c.position < 64 {
            c.position
        } else {
            384 - c.position
        };
        let last = c.approach.len() - 1;
        let span = |v: u16| usize::from(v) * c.approach.len();
        let lo = (span(t.saturating_sub(1)) / 64).min(last);
        let hi = span((t + 1).min(64)).div_ceil(64).min(last);
        c.approach[lo..=hi]
            .iter()
            .any(|&id| self.freight_net[id as usize] == SIZE || !self.cart_open(id))
    }
}

#[test]
fn paid_order_uses_connected_streets_and_waits_for_repair() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 4 {
        c.step();
    }
    let exit = c.east_exit();
    let corner = tile(123, 46).unwrap();
    c.edit(a, corner, Road);
    c.edit(corner, exit, Road);
    c.trade_action(a, TradeAction::Gate)?;
    c.circuit_order();
    for _ in 0..720 {
        c.step();
        if c.world.neighbors.circuit.origin.is_some() {
            break;
        }
    }
    let route = &c.world.neighbors.circuit.approach;
    assert_eq!(route.last(), Some(&exit));
    assert!(route.contains(&a));
    let cut = route[route.len() / 2];
    assert!(c.edit(cut, cut, Erase) > 0);
    for _ in 0..70 {
        c.step();
    }
    assert!(c.approach_blocked());
    assert_eq!(c.world.neighbors.circuit.sold(), 0);
    let save = c.encode()?;
    c.restore(&save)?;
    assert!(c.edit(cut, cut, Road) > 0);
    for _ in 0..400 {
        c.step();
    }
    assert_eq!(c.world.neighbors.circuit.sold(), 1);
    assert!(c.world.neighbors.circuit.approach.is_empty());
    Ok(())
}
