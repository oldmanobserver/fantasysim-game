//! Daily reviews run after the existing agreements, on the shared clock.
use super::*;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Supply {
    #[default]
    Manual,
    Guard,
    Delegate,
}

const GOODS: [Cargo; 7] = [
    Cargo::Grain,
    Cargo::Tools,
    Cargo::Coats,
    Cargo::Stone,
    Cargo::Ore,
    Cargo::Resin,
    Cargo::Wares,
];

pub(super) fn floor(c: &City, shop: Id, g: Cargo) -> u32 {
    match g {
        Cargo::Grain => grain_target(c, shop, true),
        Cargo::Tools => tool_target(c, 3),
        Cargo::Coats => g.target(c, shop, 7),
        _ => g.target(c, shop, 1),
    }
}
fn coverage(c: &City, shop: Id, g: Cargo) -> (u32, u32) {
    match g {
        Cargo::Grain => (Realm::available(c), grain_target(c, shop, true)),
        Cargo::Tools => (c.world.economy.spares as u32, tool_target(c, 10)),
        Cargo::Coats => (g.stored(c, shop), g.target(c, shop, 14)),
        _ => (g.stored(c, shop), g.target(c, shop, 2)),
    }
}
impl Book {
    // Delayed loads still occupy warehouse and carrier capacity, but cannot
    // cover immediate demand until movement actually resumes.
    fn moving(&self, key: Key) -> u32 {
        self.lines
            .iter()
            .filter(|l| l.key.to == key.to && l.key.cargo == key.cargo && l.status == "In transit")
            .filter_map(|l| l.load.as_ref().map(|x| x.qty))
            .sum()
    }
}
impl Realm {
    fn shortage(&self, live: &City, i: usize, g: Cargo) -> u32 {
        let b = self.town(live, i);
        let Some(shop) = market(b) else { return 0 };
        let (stock, target) = coverage(b, shop, g);
        let key = Key {
            from: 0,
            to: self.book.members[i].id,
            cargo: g,
        };
        target.saturating_sub(stock + self.book.moving(key))
    }
    pub(super) fn review_supplies(&mut self, live: &mut City) {
        for i in 0..self.book.members.len() {
            if self.book.members[i].supply == Supply::Manual {
                continue;
            }
            let mut note = if market(self.town(live, i)).is_some() {
                "Reserves covered"
            } else {
                "Connect a cart market"
            }
            .to_string();
            for g in GOODS {
                let gap = self.shortage(live, i, g);
                if gap > 0 {
                    note = format!("{} short by {gap}", g.name());
                    break;
                }
            }
            self.book.members[i].bulletin = note;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::tests::village;
    use super::*;
    #[test]
    fn supply_guard() -> Result<(), String> {
        let mut a = village();
        let mut b = village();
        a.world.economy.spares = 25;
        a.world.economy.tool_use = [1; 7];
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo: Cargo::Tools,
        });
        l.offer[0] = 50;
        l.order[0] = 50;
        settle(&mut l, &mut a, &mut b, 0, [0, 0], Supply::Guard)?;
        assert_eq!(a.world.economy.spares, 3);
        assert_eq!(l.load.as_ref().unwrap().qty, 22);
        let mut w = Realm::create(88);
        w.add(a, None)?;
        w.add(b, None)?;
        w.book.members[1].supply = Supply::Guard;
        w.book.lines.push(l);
        let (mut w, mut live) = w.activate(0)?;
        assert_eq!(w.shortage(&live, 1, Cargo::Tools), 0);
        w.book.lines[0].status = "Repair seller road".into();
        assert!(w.shortage(&live, 1, Cargo::Tools) > 0);
        w.review_supplies(&mut live);
        let (again, _) = w.stage(&live)?.activate(1)?;
        assert_eq!(again.book.members[1].supply, Supply::Guard);
        Ok(())
    }
}
