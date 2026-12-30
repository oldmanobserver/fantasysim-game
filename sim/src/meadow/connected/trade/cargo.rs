//! Additional consignments share the same cart, payment and border checks.
//! Bins at receiving markets separate incoming stock from local production.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cargo {
    Grain,
    Tools,
    Stone,
    Ore,
    Resin,
    Coats,
    Wares,
}

pub(super) fn read<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Cargo, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Old(bool),
        Current(Cargo),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Old(false) => Cargo::Grain,
        Saved::Old(true) => Cargo::Tools,
        Saved::Current(g) => g,
    })
}

impl Cargo {
    pub(super) const COUNT: usize = 7;
    pub fn next(self) -> Self {
        use Cargo::*;
        [Tools, Stone, Ore, Resin, Coats, Wares, Grain][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Grain", "Tools", "Stone", "Ore", "Resin", "Coats", "Wares"][self as usize]
    }
    pub fn extra(self) -> bool {
        !matches!(self, Self::Grain | Self::Tools)
    }
    pub(super) fn bin(self) -> usize {
        self as usize - 2
    }
    pub(super) fn buffer(self, c: &City, shop: Id) -> u32 {
        c.world
            .zoning
            .imports
            .get(&shop)
            .map_or(0, |n| u32::from(n[self.bin()]))
    }
    pub(super) fn producer(self, c: &City, id: Id) -> bool {
        let k = c.world.lots[&id].kind;
        match self {
            Self::Grain => k == Farms,
            Self::Tools => k == Industry,
            Self::Coats => k == Commerce,
            Self::Wares => k == Commerce || (k == Industry && !c.extraction(id)),
            _ => k == Industry && c.extraction(id) && c.craft(id) == self.bin(),
        }
    }
    fn lots(self, c: &City, shop: Id) -> Vec<(Id, u32)> {
        let net = c.freight_district(shop);
        let connected = |id| c.freight_district(id) == net && self.producer(c, id);
        if self == Self::Coats {
            c.world
                .textiles
                .stock
                .iter()
                .filter_map(|(&i, &n)| (n > 0 && connected(i)).then_some((i, n)))
                .collect()
        } else {
            c.world
                .zoning
                .stock
                .iter()
                .filter_map(|(&i, &n)| (n > 0 && connected(i)).then_some((i, u32::from(n))))
                .collect()
        }
    }
    pub(super) fn supply(self, c: &City, shop: Id) -> u32 {
        self.lots(c, shop).iter().map(|x| x.1).sum()
    }
    pub(super) fn stored(self, c: &City, shop: Id) -> u32 {
        self.buffer(c, shop) + self.supply(c, shop)
    }
    pub(super) fn target(self, c: &City, shop: Id, days: u32) -> u32 {
        let net = c.freight_district(shop);
        let users = c
            .world
            .lots
            .iter()
            .filter(|&(&id, l)| {
                l.built()
                    && c.root(id) == id
                    && match self {
                        Self::Coats => l.kind == Homes && c.district(id) == c.district(shop),
                        Self::Wares => l.kind == Commerce && c.freight_district(id) == net,
                        _ => {
                            l.kind == Industry
                                && !c.extraction(id)
                                && c.craft(id) == self.bin()
                                && c.freight_district(id) == net
                        }
                    }
            })
            .count() as u32;
        if self == Self::Coats {
            (users * days).div_ceil(14)
        } else {
            (users * 30 * days).min(96)
        }
    }
    pub(super) fn take(self, c: &mut City, shop: Id, mut qty: u32) {
        for (id, n) in self.lots(c, shop) {
            let amount = n.min(qty);
            if self == Self::Coats {
                let t = &mut c.world.textiles;
                *t.stock.get_mut(&id).unwrap() -= amount;
                t.realm_out += u64::from(amount);
            } else {
                *c.world.zoning.stock.get_mut(&id).unwrap() -= amount as u16;
            }
            qty -= amount;
            if qty == 0 {
                return;
            }
        }
        unreachable!("dispatch capped at available inventory");
    }
}
