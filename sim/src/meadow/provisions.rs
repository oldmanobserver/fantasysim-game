//! A snapshot separates carried goods and camp supplies from dinner at home.
use super::*;
use economy::production::Good;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Provisions {
    pub packed: u32,
    pub raw: u32,
    pub prepared: u32,
    pub seed: u64,
    pub feed: u64,
    pub stored: u64,
    pub freight: u64,
    pub baskets: u64,
    pub reserve: u32,
    pub lost: u64,
    pub purchased: u64,
    pub missed: u32,
    pub short_homes: usize,
}
impl City {
    pub fn provision_audit(&self) -> Provisions {
        let e = &self.world.economy;
        let mut p = Provisions {
            stored: e.stock.values().map(|&n| u64::from(n)).sum(),
            freight: e
                .deliveries
                .values()
                .filter(|d| d.picked)
                .map(|d| u64::from(d.cargo))
                .sum(),
            baskets: e.residents.values().map(|r| u64::from(r.basket)).sum(),
            reserve: e.relief.reserve,
            lost: e.lost,
            purchased: e.relief.imported,
            missed: e.relief.missed,
            short_homes: self.short_homes().len(),
            ..Default::default()
        };
        if let Some(c) = &self.world.camp {
            p.packed = c.cargo.food;
            p.raw = c.stores.food;
            p.prepared = c.cooked + c.home.dried;
            p.seed = u64::from(c.stores.seed + c.cargo.seed);
            p.feed = u64::from(c.stores.fodder + c.cargo.fodder);
        }
        for l in e.production.available_lots() {
            match l.good {
                Good::Seed => p.seed += u64::from(l.units),
                Good::Hay => p.feed += u64::from(l.units),
                _ => (),
            }
        }
        p
    }
}
#[test]
fn phase389_meals_in_motion() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut camp = settlers::Camp::new(
        settlers::Scenario::Homesteaders,
        &mut c,
        tile(48, 43).unwrap(),
        1,
    )
    .unwrap();
    camp.cargo.food = 21;
    camp.stores.food = 7;
    camp.cooked = 3;
    c.world.camp = Some(camp);
    let a = c.provision_audit();
    assert_eq!(
        (
            a.packed,
            a.raw,
            a.prepared,
            a.stored,
            a.missed,
            a.short_homes
        ),
        (21, 7, 3, 0, 0, 0)
    );
}
