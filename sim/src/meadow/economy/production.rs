//! Parcel stores supplement the existing household meal ledger.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Good {
    Timber,
    Stone,
    Clay,
    Ore,
    Water,
    Fish,
    Game,
    Fruit,
    Grain,
    Hay,
    Seed,
    Milk,
    Eggs,
    Wool,
    Meat,
    Hide,
    Manure,
    Axe,
    Boards,
    Iron,
    Tack,
    Cart,
    Wagon,
    Coach,
    Coat,
    Shoes,
    Bread,
    Flour,
    Ale,
    Barrel,
    Cloth,
    Leather,
    Thread,
    Candle,
    Paper,
    Book,
    Bed,
    Chair,
    Shield,
    Blade,
    Cheese,
    Dried,
    Wax,
    Tallow,
    Charcoal,
    Pot,
    Wheel,
    Flax,
}
use Good::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LotStock {
    pub good: Good,
    pub units: u16,
    pub origin: Id,
    pub owner: Id,
    pub place: Id,
    pub day: u64,
    pub quality: u8,
    reserved: Option<u64>,
    carrier: Option<u64>,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Production {
    next: u64,
    pub lots: BTreeMap<u64, LotStock>,
    pub consumed: u64,
    pub lost: u64,
}
impl Production {
    pub fn available(&self, at: Id, g: Good) -> u32 {
        self.lots
            .values()
            .filter(|l| l.place == at && l.good == g && l.reserved.is_none() && l.carrier.is_none())
            .map(|l| u32::from(l.units))
            .sum()
    }
    fn deposit(&mut self, at: Id, g: Good, n: u16, day: u64) -> u64 {
        assert!(n > 0);
        self.next += 1;
        self.lots.insert(
            self.next,
            LotStock {
                good: g,
                units: n,
                origin: at,
                owner: at,
                place: at,
                day,
                quality: 100,
                reserved: None,
                carrier: None,
            },
        );
        self.next
    }
    pub fn reserve(&mut self, key: u64, buyer: u64) -> bool {
        let Some(l) = self
            .lots
            .get_mut(&key)
            .filter(|l| l.reserved.is_none() && l.carrier.is_none())
        else {
            return false;
        };
        l.reserved = Some(buyer);
        true
    }
    pub fn cancel(&mut self, key: u64, buyer: u64) -> bool {
        let Some(l) = self
            .lots
            .get_mut(&key)
            .filter(|l| l.reserved == Some(buyer) && l.carrier.is_none())
        else {
            return false;
        };
        l.reserved = None;
        true
    }
    pub(super) fn valid(&self, c: &City) -> bool {
        self.next < u64::MAX / 2
            && self.lots.iter().all(|(&key, l)| {
                key > 0
                    && key <= self.next
                    && l.units > 0
                    && l.quality <= 100
                    && l.day <= c.day()
                    && l.origin < SIZE
                    && c.world.plots.contains_key(&l.place)
            })
    }
    pub(super) fn retain(&mut self, sites: &BTreeMap<Id, Use>) {
        self.lots.retain(|_, l| {
            if sites.contains_key(&l.place) {
                true
            } else {
                self.lost += u64::from(l.units);
                false
            }
        });
    }
}
impl City {
    pub fn production_summary(&self, id: Id) -> String {
        let p = &self.world.economy.production;
        p.lots
            .values()
            .find(|l| l.place == id)
            .map_or_else(String::new, |l| {
                format!(
                    "{:?} {} free · source {}",
                    l.good,
                    p.available(id, l.good),
                    l.origin
                )
            })
    }
}
#[test]
fn exclusive_order() {
    let mut p = Production::default();
    let k = p.deposit(4, Timber, 3, 1);
    assert!(p.reserve(k, 8));
    assert!(!p.reserve(k, 9));
    assert_eq!(p.available(4, Timber), 0);
    assert!(p.cancel(k, 8));
    assert!(!p.cancel(k, 8));
    assert_eq!(p.available(4, Timber), 3);
    let save = serde_json::to_string(&p).unwrap();
    assert_eq!(p, serde_json::from_str(&save).unwrap());
}
