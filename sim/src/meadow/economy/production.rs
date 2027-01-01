//! Parcel stores supplement the existing household meal ledger.
use super::*;
#[derive(PartialOrd, Ord, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    sheds: BTreeSet<Id>,
    patches: BTreeMap<Id, BTreeMap<Good, Patch>>,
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
        self.sheds.retain(|id| sites.contains_key(id));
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Patch {
    amount: u16,
    last: u64,
}
impl Patch {
    fn gather(&mut self, day: u64, limit: u16, interval: u64, want: u16) -> u16 {
        if interval > 0 {
            let cycles = day.saturating_sub(self.last) / interval;
            self.amount = self
                .amount
                .saturating_add(cycles.min(65535) as u16)
                .min(limit);
            self.last += cycles * interval;
        }
        let n = self.amount.min(want);
        self.amount -= n;
        n
    }
}
impl Production {
    fn harvest(&mut self, site: Id, g: Good, limit: u16, day: u64, n: u16) {
        let interval = match g {
            Good::Stone | Ore | Clay => 0,
            Timber => 20,
            Game => 9,
            Fish | Fruit => 3,
            _ => 1,
        };
        let patch = self
            .patches
            .entry(site)
            .or_default()
            .entry(g)
            .or_insert(Patch {
                amount: limit,
                last: day,
            });
        let taken = patch.gather(day, limit, interval, n);
        if taken > 0 {
            self.deposit(site, g, taken, day);
        }
    }
    pub(super) fn shift(&mut self, c: &mut City, e: &mut Economy) {
        let day = c.day();
        let capacity = c
            .world
            .plots
            .iter()
            .map(|(&id, plot)| {
                (
                    id,
                    u32::from(plot.width) * u32::from(plot.depth) * 4
                        + c.world.enterprises.storage_bonus(id)
                        + 16 * u32::from(self.sheds.contains(&id)),
                )
            })
            .collect();
        self.weather(
            day,
            matches!(c.weather(), "Heavy rain" | "Storm"),
            &capacity,
        );
        let mut crews = BTreeMap::<Id, Vec<u64>>::new();
        for (&id, r) in &e.residents {
            let Some(job) = r.job else { continue };
            if r.target == Some(job)
                && r.at == r.next
                && c.door(job) == Some(r.at)
                && !r.blocked
                && !r.shopping
                && !r.leisure
                && c.world.enterprises.open(job)
                && !c.riding(id)
                && !c.on_duty(id)
            {
                crews.entry(job).or_default().push(id);
            }
        }
        for (&site, people) in &crews {
            let Some(lot) = c.world.lots.get(&site) else {
                continue;
            };
            let kind = lot.kind;
            if !matches!(kind, Farms | Industry) {
                continue;
            }
            let Some(s) = survey::scout(c, site, site, day as u32) else {
                continue;
            };
            let hands = people.len().min(4) as u16;
            let (g, limit) = if kind == Farms {
                match day % 4 {
                    0 => (Fish, s.fish),
                    1 => (Game, s.game),
                    2 => (Fruit, s.forage),
                    _ => (Water, s.water),
                }
            } else if c.extraction(site) {
                match c.craft(site) {
                    0 => (Good::Stone, s.stone),
                    1 => (Ore, s.stone / 2),
                    _ => (Clay, s.clay),
                }
            } else {
                (Timber, s.timber)
            };
            if self.available(site, g) < 12 {
                self.harvest(site, g, u16::from(limit), day, hands);
            }

            if g == Timber {
                self.sawmill(site, day);
            }
            // next shift
        }
    }
}
#[test]
fn rest_helps_forest_not_ore() {
    for (rate, left) in [(0, 0), (10, 2)] {
        let mut p = Patch { amount: 4, last: 1 };
        assert_eq!(p.gather(1, 4, rate, 6), 4);
        assert_eq!(p.gather(2, 4, rate, 1), 0);
        assert_eq!(p.gather(21, 4, rate, 4), left);
    }
}

impl Production {
    fn weather(&mut self, day: u64, storm: bool, capacity: &BTreeMap<Id, u32>) {
        let mut remaining = capacity.clone();
        self.lots.retain(|_, l| {
            let room = remaining.entry(l.place).or_default();
            let exposed = *room < u32::from(l.units);
            *room = room.saturating_sub(u32::from(l.units));
            let age = day.saturating_sub(l.day);
            let decay = match l.good {
                Milk | Fish | Meat | Game => 35,
                Eggs | Fruit | Bread => 14,
                Grain | Seed | Hay | Flour | Dried if exposed => 5,
                _ => 0,
            };
            if age > 0 && l.carrier.is_none() {
                l.quality = l
                    .quality
                    .saturating_sub(decay * (if storm && exposed { 2 } else { 1 }));
            }
            if l.quality == 0 {
                self.lost += u64::from(l.units);
                false
            } else {
                true
            }
        });
    }
}
#[test]
fn rain_spares_stored_grain() {
    let mut p = Production::default();
    p.deposit(3, Grain, 2, 1);
    p.deposit(3, Grain, 3, 1);
    for day in 2..=11 {
        p.weather(day, true, &BTreeMap::from([(3, 2)]));
    }
    assert_eq!((p.available(3, Grain), p.lost), (2, 3));
}

impl Production {
    fn use_units(&mut self, site: Id, g: Good, mut n: u16) -> bool {
        if self.available(site, g) < u32::from(n) {
            return false;
        }
        self.consumed += u64::from(n);
        self.lots.retain(|_, l| {
            if n > 0
                && l.place == site
                && l.good == g
                && l.reserved.is_none()
                && l.carrier.is_none()
            {
                let take = n.min(l.units);
                l.units -= take;
                n -= take;
            }
            l.units > 0
        });
        true
    }
    fn sawmill(&mut self, site: Id, day: u64) {
        if self.available(site, Axe) == 0 {
            if self.use_units(site, Timber, 2) {
                self.deposit(site, Axe, 1, day);
            }
            return;
        }
        if self.available(site, Boards) >= 4
            && !self.sheds.contains(&site)
            && self.use_units(site, Boards, 4)
        {
            self.sheds.insert(site);
            return;
        }
        if self.available(site, Boards) < 16 && self.use_units(site, Timber, 1) {
            self.lots.retain(|_, l| {
                if l.place == site && l.good == Axe && l.reserved.is_none() && l.carrier.is_none() {
                    l.quality = l.quality.saturating_sub(10);
                    if l.quality == 0 {
                        self.lost += 1;
                        return false;
                    }
                }
                true
            });
            self.deposit(site, Boards, 1, day);
        }
    }
}
#[test]
fn sawyer_repairs_from_windfall() {
    let mut p = Production::default();
    p.deposit(4, Timber, 14, 1);
    for day in 1..=12 {
        p.sawmill(4, day);
    }
    assert!(p.sheds.contains(&4));
    assert_eq!(p.available(4, Axe), 0);
    p.sawmill(4, 13);
    assert_eq!(p.available(4, Axe), 1);
}
