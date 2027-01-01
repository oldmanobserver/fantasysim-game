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
    Tent,
    Kit,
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
    pub auctions: u64,
    pub output: u64,
    pub supplied: u64,
    pub shared_meals: u64,
    training: BTreeMap<u64, u8>,
    pub finished: BTreeMap<Id, Good>,
    orders: BTreeMap<Id, u32>,
    mended: BTreeMap<Id, u64>,
    pub herds: BTreeMap<Id, Vec<Animal>>,
    pub deaths: u64,
    pub soil: BTreeMap<Id, Soil>,
    pub farms: BTreeMap<Id, Holding>,
    pub sales: u64,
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
        self.output += u64::from(n);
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
        self.balanced()
            && self.shared_meals <= self.consumed
            && self.farms.iter().all(|(&site, f)| {
                c.world
                    .lots
                    .get(&site)
                    .is_some_and(|l| l.kind == Farms && l.built())
                    && c.world.plots.get(&site).is_some_and(|plot| {
                        let area = u32::from(plot.width) * u32::from(plot.depth);
                        [f.fields, f.garden, f.barn, f.pasture, f.orchard, f.paths]
                            .iter()
                            .copied()
                            .map(u32::from)
                            .sum::<u32>()
                            <= area
                    })
            })
            && self.herds.iter().all(|(&site, v)| {
                v.len() <= self.space(site)
                    && v.iter().all(|a| {
                        a.origin < SIZE
                            && a.health > 0
                            && a.health <= 100
                            && a.training <= 60
                            && a.nursing <= 120
                    })
            })
            && self
                .soil
                .values()
                .all(|s| s.fertility <= 100 && s.planted <= 64 && s.harvested <= 4096)
            && self.sales <= u64::MAX / 2
            && self.deaths <= u64::MAX / 2
            && self.output < u64::MAX / 2
            && self.next < u64::MAX / 2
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
        self.herds.retain(|id, v| {
            if sites.get(id) == Some(&Farms) {
                true
            } else {
                self.deaths += v.len() as u64;
                false
            }
        });
        self.orders.retain(|id, _| sites.get(id) == Some(&Homes));
        self.mended.retain(|id, _| sites.get(id) == Some(&Homes));
        self.finished.retain(|id, _| sites.contains_key(id));
        self.soil.retain(|id, _| sites.get(id) == Some(&Farms));
        self.farms.retain(|id, _| sites.get(id) == Some(&Farms));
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
        if let Some(g) = p.finished.get(&id) {
            return format!("Last made {:?} · {} free", g, p.available(id, *g));
        }
        if let Some(n) = p.orders.get(&id) {
            return format!("Home tailor · {} orders", n);
        }
        if let Some(f) = p.farms.get(&id) {
            return if let Some(days) = p.feed_days(id) {
                format!(
                    "{} grazing · {} draft · {}d feed",
                    f.pasture,
                    p.spare_horses(id),
                    days
                )
            } else {
                format!(
                    "{} fields · {} seed · {} dried",
                    f.fields,
                    p.available(id, Seed),
                    p.available(id, Dried)
                )
            };
        }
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
        if let Some(cycles) = day.saturating_sub(self.last).checked_div(interval) {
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
    fn harvest(&mut self, site: Id, g: Good, limit: u16, day: u64, n: u16) -> Option<u64> {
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
        (taken > 0).then(|| self.deposit(site, g, taken, day))
    }
    pub(super) fn shift(&mut self, c: &mut City, e: &mut Economy) {
        let day = c.day();
        self.training.retain(|id, _| e.residents.contains_key(id));
        self.arrivals(c);
        self.alterations(c, e);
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
        self.shop_day(c, &crews, e);
        let untended: Vec<_> = self
            .herds
            .keys()
            .filter(|&site| !crews.contains_key(site))
            .copied()
            .collect();
        for site in untended {
            self.husbandry(site, day, false, 0);
        }
        for (&site, people) in &crews {
            let Some(lot) = c.world.lots.get(&site) else {
                continue;
            };
            let kind = lot.kind;
            if kind == Commerce {
                self.retail(c, site, people[0], capacity[&site]);
            }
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
                if self.available(site, Timber) < 2 {
                    if let Some((source, max)) = c
                        .property(site)
                        .into_iter()
                        .filter(|&i| i != site)
                        .filter_map(|i| {
                            survey::scout(c, site, i, day as u32).map(|s| (i, s.timber))
                        })
                        .max_by_key(|&(_, n)| n)
                        .filter(|&(_, n)| n > 0)
                    {
                        if let Some(key) = self.harvest(source, Timber, u16::from(max), day, hands)
                        {
                            let l = self.lots.get_mut(&key).unwrap();
                            l.place = site;
                            l.owner = site;
                        }
                    }
                }
                self.sawmill(site, day);
                if self.available(site, Good::Stone) == 0 && self.available(site, Boards) > 0 {
                    self.harvest(site, Good::Stone, u16::from(s.stone), day, 1);
                }
            }
            if kind == Industry && !c.extraction(site) {
                self.order(
                    c,
                    site,
                    people[0],
                    &[
                        Good::Stone,
                        Ore,
                        Clay,
                        Wool,
                        Flax,
                        Hide,
                        Tallow,
                        Grain,
                        Timber,
                    ],
                );
            }
            if kind == Farms {
                let plot = c.world.plots[&site];
                let area = u16::from(plot.width) * u16::from(plot.depth);
                let grazing = if c
                    .world
                    .camp
                    .as_ref()
                    .is_some_and(|camp| camp.stores.horses > 0 || camp.stores.livestock > 0)
                    && s.pasture > 0
                {
                    area / 2
                } else {
                    0
                };
                self.farms
                    .entry(site)
                    .or_insert_with(|| Holding::new(area, grazing));
            }
            if kind == Farms {
                if let std::collections::btree_map::Entry::Vacant(ent) = self.soil.entry(site) {
                    ent.insert(Soil {
                        fertility: u16::from(s.soil),
                        ..Default::default()
                    });
                    if let Some(n) = e.stock.get_mut(&site).filter(|n| **n > 12) {
                        *n -= 1;
                        e.consumed += 1;
                        self.deposit(site, Seed, 1, day);
                    }
                }
                self.tend(site, day, hands, c.weather());
            }
            if kind == Farms {
                if let Some(camp) = c.world.camp.as_mut() {
                    let n = camp.stores.livestock;
                    if n > 0 {
                        let species = match n % 6 {
                            0 | 5 => Species::Fowl,
                            3 | 4 => Species::Cattle,
                            _ => Species::Sheep,
                        };
                        if self
                            .receive_animal(
                                site,
                                Animal::new(species, camp.site, 720, n.is_multiple_of(2)),
                            )
                            .is_ok()
                        {
                            camp.stores.livestock -= 1;
                        }
                    }
                }
                self.husbandry(site, day, s.water > 0, hands);
            }
            if kind == Farms {
                if let Some(camp) = c.world.camp.as_mut() {
                    let n = camp.stores.horses;
                    if n > 0 {
                        let mut a =
                            Animal::new(Species::Horse, camp.site, 1080, n.is_multiple_of(2));
                        if camp.stores.wagons > 0 {
                            a.training = 60;
                        }
                        if self.receive_animal(site, a).is_ok() {
                            camp.stores.horses -= 1;
                        }
                    }
                }
                self.train(site, hands);
            }
            if kind == Farms {
                self.preserve(site, day);
                if e.relief.missed > 0 {
                    for who in people {
                        let home = e.residents[who].home;
                        if let Some(&need) = e.relief.last_shortage.get(&home) {
                            self.share(site, home, need, e);
                        }
                    }
                }
            }

            if kind == Industry && !c.extraction(site) {
                let grade = self.artisan_grade(people, &c.world.careers, site, day);
                self.commission(site, day, grade);
                if e.spares < 12 && self.take_goods(site, Kit, 1) {
                    e.spares += 1;
                    self.supplied += 1;
                }
            }
            if kind == Farms
                && s.soil > 20
                && day % 360 < 270
                && day.is_multiple_of(7)
                && self.available(site, Flax) < 12
            {
                self.deposit(site, Flax, 1, day);
            }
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
    pub fn take_goods(&mut self, site: Id, good: Good, n: u16) -> bool {
        n > 0 && self.use_units(site, good, n)
    }
    pub fn balanced(&self) -> bool {
        let remaining = self
            .lots
            .values()
            .map(|l| u128::from(l.units))
            .sum::<u128>();
        u128::from(self.output) == remaining + u128::from(self.lost) + u128::from(self.consumed)
    }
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

impl Production {
    fn sell(
        &mut self,
        f: &mut finance::Finance,
        key: u64,
        buyer: Id,
        driver: u64,
        haul: i64,
    ) -> bool {
        let Some(lot) = self.lots.get(&key) else {
            return false;
        };
        let from = lot.place;
        if from == buyer || lot.reserved.is_some() || lot.carrier.is_some() {
            return false;
        }
        let price =
            i64::from(lot.units) * (1 + i64::from(self.available(from, lot.good) < 4)) + haul;
        let Some(seller) = f.firms.get(&from) else {
            return false;
        };
        if seller.cash > finance::LIMIT - price {
            return false;
        }
        let Some(b) = f.firms.get_mut(&buyer).filter(|b| b.cash >= price) else {
            return false;
        };
        b.cash -= price;
        f.firms.get_mut(&from).unwrap().cash += price;
        let l = self.lots.get_mut(&key).unwrap();
        l.carrier = Some(driver);
        l.owner = buyer;
        self.sales += price as u64;
        true
    }
    fn arrivals(&mut self, c: &City) {
        for l in self.lots.values_mut().filter(|l| l.carrier.is_some()) {
            if !c.world.plots.contains_key(&l.owner) {
                l.owner = l.place;
                l.carrier = None;
                continue;
            }
            if c.freight_district(l.place)
                .is_some_and(|n| Some(n) == c.freight_district(l.owner))
            {
                l.place = l.owner;
                l.carrier = None;
            }
        }
    }
    fn order(&mut self, c: &mut City, site: Id, driver: u64, wants: &[Good]) {
        let Some(net) = c.freight_district(site) else {
            return;
        };
        for &good in wants {
            if self.available(site, good) >= 2 {
                continue;
            }
            let offer = self
                .lots
                .iter()
                .filter(|(_, l)| {
                    l.good == good
                        && l.place != site
                        && l.carrier.is_none()
                        && l.reserved.is_none()
                        && c.freight_district(l.place) == Some(net)
                })
                .map(|(&key, l)| {
                    let dist = (l.place % SIDE).abs_diff(site % SIDE)
                        + (l.place / SIDE).abs_diff(site / SIDE);
                    (i64::from(dist / 12), key)
                })
                .min();
            if let Some((haul, key)) = offer {
                if self.sell(&mut c.world.finance, key, site, driver, haul) {
                    return;
                }
            }
        }
    }
}
#[test]
fn paid_lot_waits_in_custody() {
    let mut c = City::new(4, [1; 5]);
    let f = &mut c.world.finance;
    f.firms.insert(1, Default::default());
    f.firms.insert(2, Default::default());
    let mut p = Production::default();
    let key = p.deposit(1, Boards, 2, 1);
    assert!(!p.sell(f, key, 2, 1, 1));
    f.firms.get_mut(&2).unwrap().cash = 10;
    assert!(p.sell(f, key, 2, 1, 1));
    assert!(!p.sell(f, key, 2, 1, 1));
    assert_eq!(f.firms[&1].cash + f.firms[&2].cash, 10);
    assert_eq!(p.available(1, Boards) + p.available(2, Boards), 0);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holding {
    pub fields: u16,
    pub garden: u16,
    pub barn: u16,
    pub pasture: u16,
    pub orchard: u16,
    pub paths: u16,
}
impl Holding {
    fn new(area: u16, pasture: u16) -> Self {
        let paths = u16::from(area >= 4);
        let barn = u16::from(area >= 6);
        let garden = u16::from(area >= 8);
        let orchard = u16::from(area >= 12);
        let grow = area - (paths + barn + garden + orchard);
        let pasture = pasture.min(grow);
        Self {
            fields: grow - pasture,
            garden,
            barn,
            pasture,
            orchard,
            paths,
        }
    }
    pub fn graze(&mut self, tiles: u16) -> bool {
        let usable = self.pasture + self.fields;
        if tiles > usable {
            return false;
        }
        self.fields = usable - tiles;
        self.pasture = tiles;
        true
    }
}
impl Production {
    pub(super) fn crop_share(&self, site: Id, rate: u64) -> u64 {
        let Some(f) = self.farms.get(&site) else {
            return rate;
        };
        let food = u64::from(f.fields + f.garden + f.orchard);
        rate * food / (food + u64::from(f.pasture)).max(1)
    }
}
#[test]
fn pasture_competes_with_fields() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 0));
    assert_eq!(p.crop_share(2, 140), 140);
    assert!(p.farms.get_mut(&2).unwrap().graze(7));
    assert_eq!(p.crop_share(2, 140), 70);
    assert!(!p.farms.get_mut(&2).unwrap().graze(20));
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soil {
    pub planted: u16,
    pub fertility: u16,
    pub water: u16,
    pub harvested: u16,
}
impl Production {
    fn tend(&mut self, site: Id, day: u64, workers: u16, weather: &str) {
        let date = (day - 1) % seasons::YEAR;
        let f = &self.farms[&site];
        let fields = f.fields;
        let grazing = f.pasture;
        if date < 270
            && grazing > 0
            && weather != "Drought"
            && self.available(site, Hay) < u32::from(grazing) * 14
        {
            self.deposit(site, Hay, grazing, day);
        }
        let mut soil = self.soil.remove(&site).unwrap_or_default();
        if date < 90 && soil.planted < fields {
            let n = workers
                .min(fields - soil.planted)
                .min(self.available(site, Seed) as u16);
            if n > 0 && self.use_units(site, Seed, n) {
                soil.planted += n;
            }
        }
        if date < 180 && soil.planted > 0 {
            if weather != "Drought" || self.use_units(site, Water, 1) {
                soil.water = soil.water.saturating_add(1);
            }
            if self.use_units(site, Manure, 1) {
                soil.fertility = (soil.fertility + 1).min(100);
            }
        }
        if (180..270).contains(&date) && soil.planted > 0 {
            let n = workers.min(soil.planted);
            soil.planted -= n;
            let yield_n = n * (soil.fertility / 20 + 1) * soil.water.min(90) / 90;
            if yield_n > 0 {
                self.deposit(site, Grain, yield_n, day);
                soil.harvested += yield_n;
                soil.fertility = soil.fertility.saturating_sub(n);
            }
        }
        if date >= 270 {
            soil.planted = 0;
            soil.water = 0;
        }
        if date == 0 {
            soil.harvested = 0;
            soil.fertility = (soil.fertility + 5).min(100);
        }
        if self.available(site, Seed) < u32::from(fields) && self.use_units(site, Grain, 1) {
            self.deposit(site, Seed, 1, day);
        }
        self.soil.insert(site, soil);
    }
}
#[test]
fn seed_and_irrigation_limit_crop() {
    for (seed, weather, success) in [
        (1, "Showers", true),
        (0, "Showers", false),
        (1, "Drought", false),
    ] {
        let mut p = Production::default();
        p.farms.insert(4, Holding::new(2, 0));
        if seed > 0 {
            p.deposit(4, Seed, seed, 1);
        }
        for d in 1..=200 {
            p.tend(4, d, 1, weather);
        }
        assert_eq!(p.soil[&4].harvested > 0, success);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    Cattle,
    Sheep,
    Fowl,
    Horse,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animal {
    pub species: Species,
    pub origin: Id,
    pub age: u32,
    pub health: u8,
    pub female: bool,
    pub training: u16,
    pub nursing: u16,
}
impl Animal {
    fn new(species: Species, origin: Id, age: u32, female: bool) -> Self {
        Self {
            species,
            origin,
            age,
            health: 100,
            female,
            training: 0,
            nursing: 0,
        }
    }
}
impl Production {
    pub fn space(&self, site: Id) -> usize {
        self.farms.get(&site).map_or(0, |f| {
            usize::from(
                f.pasture
                    .saturating_add(f.fields.saturating_sub(1))
                    .min(8u16.saturating_mul(f.barn)),
            )
        })
    }
    pub fn receive_animal(&mut self, farm: Id, animal: Animal) -> Result<(), Animal> {
        if self.herds.get(&farm).map_or(0, Vec::len) >= self.space(farm) {
            return Err(animal);
        }
        // A newly imported animal can convert uncommitted field area into grazing.
        let herd = self.herds.entry(farm).or_default();
        let f = self
            .farms
            .get_mut(&farm)
            .expect("space requires existing farm");
        if usize::from(f.pasture) <= herd.len() {
            f.graze((herd.len() + 1) as u16);
            if let Some(soil) = self.soil.get_mut(&farm) {
                soil.planted = soil.planted.min(f.fields);
            }
        }
        herd.push(animal);
        Ok(())
    }
    pub fn butcher(&mut self, farm: Id, index: usize, day: u64) -> bool {
        let Some(a) = self.herds.get_mut(&farm).filter(|v| v.len() > index) else {
            return false;
        };
        let small = a.remove(index).species == Species::Fowl;
        self.deposit(farm, Meat, if small { 1 } else { 6 }, day);
        if !small {
            self.deposit(farm, Hide, 1, day);
            self.deposit(farm, Tallow, 1, day);
        }
        true
    }
    fn husbandry(&mut self, site: Id, day: u64, water: bool, workers: u16) {
        let capacity = self.farms.get(&site).map_or(0, |f| usize::from(f.pasture));
        let Some(mut herd) = self.herds.remove(&site) else {
            return;
        };
        let mut births = vec![];
        let sires: Vec<_> = herd
            .iter()
            .filter(|a| !a.female && a.age >= 720 && a.health > 80)
            .map(|a| a.species)
            .collect();
        let count = herd.len();
        for (i, a) in herd.iter_mut().enumerate() {
            a.age = a.age.saturating_add(1);
            if i >= usize::from(workers) * 8 || !water || !self.use_units(site, Hay, 1) {
                a.health = a.health.saturating_sub(4);
                continue;
            }
            a.health = a.health.saturating_add(1).min(100);
            if day.is_multiple_of(7) && self.available(site, Manure) < 12 {
                self.deposit(site, Manure, 1, day);
            }
            if a.age < 720 || a.health < 70 {
                continue;
            }
            a.nursing = a.nursing.saturating_sub(1);
            if day % 360 == 40
                && a.female
                && sires.contains(&a.species)
                && count + births.len() < capacity
            {
                a.nursing = 120;
                births.push(Animal::new(
                    a.species,
                    site,
                    0,
                    (day + u64::from(site) + i as u64).is_multiple_of(2),
                ));
            }
            let output = match a.species {
                Species::Cattle if a.nursing > 0 => Some(Milk),
                Species::Fowl if a.female => Some(Eggs),
                Species::Sheep if day % 180 == 60 => Some(Wool),
                _ => None,
            };
            if let Some(g) = output {
                if self.available(site, g) < 12 {
                    self.deposit(site, g, 1, day);
                }
            }
        }
        herd.retain(|a| {
            if a.health == 0 {
                self.deaths += 1;
                false
            } else {
                true
            }
        });
        herd.extend(births);
        self.herds.insert(site, herd);
    }
}
#[test]
fn cow_cannot_be_both_meat_and_milk() {
    let mut p = Production::default();
    p.farms.insert(3, Holding::new(16, 6));
    for female in [true, false] {
        p.receive_animal(3, Animal::new(Species::Cattle, 3, 720, female))
            .unwrap();
    }
    p.deposit(3, Hay, 6, 1);
    p.husbandry(3, 40, true, 1);
    assert_eq!(p.herds[&3].len(), 3);
    assert_eq!(p.available(3, Milk), 1);
    assert!(p.butcher(3, 0, 41));
    p.husbandry(3, 41, true, 1);
    assert_eq!(p.available(3, Milk), 1);
    assert_eq!(p.available(3, Meat), 6);
}

impl Animal {
    pub fn ready(&self) -> bool {
        self.species == Species::Horse
            && self.training >= 60
            && self.health >= 85
            && self.age >= 720
            && self.nursing == 0
    }
}
impl Production {
    pub fn spare_horses(&self, farm: Id) -> usize {
        self.herds
            .get(&farm)
            .into_iter()
            .flatten()
            .filter(|a| a.ready())
            .count()
    }
    pub fn take_horse(&mut self, farm: Id) -> Option<Animal> {
        let herd = self.herds.get_mut(&farm)?;
        let i = herd.iter().position(Animal::ready)?;
        Some(herd.remove(i))
    }
    fn train(&mut self, site: Id, hands: u16) {
        let Some(herd) = self.herds.get_mut(&site) else {
            return;
        };
        for a in herd
            .iter_mut()
            .filter(|a| {
                a.species == Species::Horse
                    && a.age >= 660
                    && a.health >= 85
                    && a.nursing == 0
                    && a.training < 60
            })
            .take(usize::from(hands))
        {
            a.training += 1;
        }
    }
}
#[test]
fn transfer_removes_a_real_horse() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 6));
    p.receive_animal(2, Animal::new(Species::Horse, 2, 700, true))
        .unwrap();
    for _ in 0..60 {
        p.train(2, 1);
    }
    assert_eq!(p.spare_horses(2), 0);
    p.herds.get_mut(&2).unwrap()[0].age = 750;
    let horse = p.take_horse(2).unwrap();
    assert!(p.take_horse(2).is_none());
    let horse = p.receive_animal(5, horse).unwrap_err();
    assert_eq!(horse.origin, 2);
    p.receive_animal(2, horse).unwrap();
    p.herds.get_mut(&2).unwrap()[0].nursing = 5;
    assert_eq!(p.spare_horses(2), 0);
}

impl Production {
    fn preserve(&mut self, site: Id, day: u64) {
        if self.available(site, Dried) < 32
            && [Fish, Meat, Game, Fruit]
                .into_iter()
                .any(|g| self.use_units(site, g, 1))
        {
            self.deposit(site, Dried, 1, day);
        }
        if self.available(site, Cheese) < 8 && self.use_units(site, Milk, 2) {
            self.deposit(site, Cheese, 1, day);
        }
    }
    pub fn feed_days(&self, site: Id) -> Option<u32> {
        self.available(site, Hay)
            .checked_div(self.herds.get(&site)?.len() as u32)
    }
    fn share(&mut self, site: Id, home: Id, need: u32, e: &mut Economy) {
        let Some(n) = e.stock.get_mut(&home).filter(|n| **n < need) else {
            return;
        };
        let need = need - *n;
        for g in [Dried, Cheese, Eggs, Bread] {
            let n_food = self.available(site, g).min(need);
            if n_food > 0 && self.use_units(site, g, n_food as u16) {
                *n += n_food;
                self.shared_meals += u64::from(n_food);
                break;
            }
        }
    }
}
#[test]
fn emergency_meals_debit_stock() {
    let mut p = Production::default();
    let mut e = Economy::default();
    e.stock.insert(2, 0);
    p.deposit(2, Game, 1, 1);
    p.preserve(2, 1);
    p.share(2, 2, 1, &mut e);
    p.share(2, 2, 1, &mut e);
    assert_eq!(e.stock[&2], 1);
    assert_eq!(p.available(2, Game) + p.available(2, Dried), 0);
    e.production = p;
    assert_eq!(e.produced, 0);
    assert!(e.conserved());
}

impl Production {
    fn alterations(&mut self, c: &mut City, e: &Economy) {
        let tick = c.world.ticks;
        let mut available = BTreeMap::<Id, Vec<Id>>::new();
        let mut homes = BTreeSet::new();
        for (&who, r) in &e.residents {
            if !homes.insert(r.home) {
                continue;
            }
            if r.job.is_none()
                && !r.shopping
                && !r.leisure
                && !r.blocked
                && r.at == r.next
                && c.door(r.home) == Some(r.at)
                && c.can_work(who, r.ancestry)
                && !c.recovering(who)
                && !c.riding(who)
                && !c.on_duty(who)
            {
                if let Some(net) = c.district(r.home) {
                    available.entry(net).or_default().push(r.home);
                }
            } else {
                homes.remove(&r.home);
            }
        }
        if available.is_empty() {
            return;
        }
        let customers: Vec<_> = c
            .world
            .textiles
            .worn
            .iter()
            .filter_map(|(&id, &since)| {
                (tick.saturating_sub(since) >= 12 * 720 && self.mended.get(&id) != Some(&since))
                    .then_some(id)
            })
            .collect();
        for id in customers {
            let Some(providers) = c.district(id).and_then(|d| available.get_mut(&d)) else {
                continue;
            };
            let Some(index) = providers.iter().position(|&p| p != id) else {
                continue;
            };
            let provider = providers[index];
            if self.mend(&mut c.world.finance, id, provider) {
                providers.swap_remove(index);
                let since = c.world.textiles.worn.get_mut(&id).unwrap();
                *since = since.saturating_add(3 * 720).min(tick);
                self.mended.insert(id, *since);
            }
        }
    }
    fn mend(&mut self, f: &mut finance::Finance, client: Id, provider: Id) -> bool {
        if client == provider
            || !f
                .households
                .get(&provider)
                .is_some_and(|a| a.cash < finance::LIMIT)
        {
            return false;
        }
        let Some(a) = f.households.get_mut(&client).filter(|a| a.cash >= 1) else {
            return false;
        };
        a.cash -= 1;
        f.households.get_mut(&provider).unwrap().cash += 1;
        let count = self.orders.entry(provider).or_default();
        *count = count.saturating_add(1);
        true
    }
}
#[test]
fn alterations_need_a_paying_customer() {
    let mut c = City::new(2, [1; 5]);
    let f = &mut c.world.finance;
    f.households.insert(2, Default::default());
    f.households.insert(3, Default::default());
    let mut p = Production::default();
    assert!(!p.mend(f, 2, 3));
    f.households.get_mut(&2).unwrap().cash = 4;
    for _ in 0..4 {
        assert!(p.mend(f, 2, 3));
    }
    assert_eq!(p.orders[&3], 4);
    assert_eq!(f.households[&3].cash, 4);
}

type Recipe = (Good, &'static [(Good, u16)]);
const RECIPES: &[Recipe] = &[
    (Coach, &[(Wagon, 1), (Cloth, 2), (Chair, 1)]),
    (Wagon, &[(Wheel, 4), (Iron, 2), (Boards, 4)]),
    (Cart, &[(Wheel, 2), (Boards, 2)]),
    (Tent, &[(Boards, 1), (Cloth, 1)]),
    (Kit, &[(Good::Stone, 1), (Boards, 1)]),
    (Wheel, &[(Boards, 1), (Iron, 1)]),
    (Blade, &[(Iron, 2), (Timber, 1)]),
    (Shield, &[(Iron, 1), (Boards, 1)]),
    (Tack, &[(Leather, 1), (Iron, 1)]),
    (Shoes, &[(Leather, 1), (Thread, 1)]),
    (Coat, &[(Cloth, 2), (Thread, 1)]),
    (Bed, &[(Boards, 2), (Cloth, 1)]),
    (Chair, &[(Boards, 1)]),
    (Barrel, &[(Iron, 1), (Boards, 2)]),
    (Book, &[(Paper, 2), (Leather, 1)]),
    (Candle, &[(Tallow, 1)]),
    (Pot, &[(Clay, 1)]),
    (Bread, &[(Flour, 1)]),
    (Ale, &[(Grain, 1), (Barrel, 1)]),
    (Flour, &[(Grain, 1)]),
    (Iron, &[(Ore, 1), (Charcoal, 1)]),
    (Charcoal, &[(Timber, 1)]),
    (Leather, &[(Hide, 1)]),
    (Paper, &[(Flax, 1)]),
    (Cloth, &[(Thread, 2)]),
    (Thread, &[(Wool, 1)]),
    (Thread, &[(Flax, 1)]),
];
impl Production {
    fn make(&mut self, site: Id, day: u64, (good, inputs): Recipe) -> bool {
        if !inputs
            .iter()
            .all(|&(g, n)| self.available(site, g) >= u32::from(n))
        {
            return false;
        }
        for &(g, n) in inputs {
            self.use_units(site, g, n);
        }
        self.deposit(site, good, 1, day);
        self.finished.insert(site, good);
        true
    }
    fn commission(&mut self, site: Id, day: u64, grade: u8) {
        for &recipe in RECIPES {
            let cap = match recipe.0 {
                Iron | Wheel | Thread | Charcoal => 6,
                _ => 2,
            };
            if Self::qualified(grade, recipe.0)
                && self.available(site, recipe.0) < cap
                && self.make(site, day, recipe)
            {
                break;
            }
        }
    }
}
#[test]
fn wagon_requires_all_parts() {
    let mut p = Production::default();
    p.deposit(1, Boards, 4, 1);
    p.deposit(1, Wheel, 4, 1);
    let recipe = RECIPES[1];
    assert!(!p.make(1, 1, recipe));
    assert_eq!(p.available(1, Boards), 4);
    p.deposit(1, Iron, 2, 1);
    assert!(p.make(1, 2, recipe));
    assert_eq!(p.available(1, Wagon), 1);
    assert_eq!(p.consumed, 10);
}

impl Production {
    fn artisan_grade(
        &mut self,
        workers: &[u64],
        careers: &careers::Careers,
        site: Id,
        day: u64,
    ) -> u8 {
        let Some(&master) = workers
            .iter()
            .max_by_key(|&&who| careers.premium(who, Industry))
        else {
            return 0;
        };
        let rank = careers.premium(master, Industry) as u8;
        if rank > 0 && day.is_multiple_of(7) {
            if let Some(&student) = workers.iter().find(|&&who| {
                who != master
                    && careers.premium(who, Industry) == 0
                    && self.training.get(&who).copied().unwrap_or_default() < 8
            }) {
                if self.use_units(site, Boards, 1) {
                    *self.training.entry(student).or_default() += 1;
                    return 0;
                }
            }
        }
        rank.max(u8::from(
            workers.iter().any(|w| self.training.get(w) == Some(&8)),
        ))
    }
    fn qualified(rank: u8, g: Good) -> bool {
        match g {
            Coach => rank >= 2,
            Wagon | Blade | Shield | Book | Tack => rank >= 1,
            _ => true,
        }
    }
}
#[test]
fn workshop_requires_present_mentor() {
    assert!(!Production::qualified(0, Wagon));
    assert!(Production::qualified(0, Chair));
    assert!(!Production::qualified(1, Coach));
    assert!(Production::qualified(2, Coach));
    let mut p = Production::default();
    p.training.insert(3, 8);
    assert_eq!(p.artisan_grade(&[3], &careers::Careers::default(), 2, 1), 1);
    assert_eq!(p.artisan_grade(&[], &careers::Careers::default(), 2, 1), 0);
}

impl Production {
    fn retail(&mut self, c: &mut City, site: Id, driver: u64, capacity: u32) {
        let usage: u32 = self
            .lots
            .values()
            .filter(|l| l.owner == site)
            .map(|l| u32::from(l.units))
            .sum();
        if usage >= capacity || c.premises(site).closed {
            return;
        }
        let needs: &[Good] = match venues::kind(site) {
            "Bakery" => &[Flour, Bread],
            "Brewery" => &[Barrel, Grain],
            "Tavern" | "Pub" => &[Ale, Cheese, Chair],
            "Inn" => &[Bed, Candle, Bread],
            "Restaurant" | "Banquet hall" | "Tea house" => &[Cheese, Bread, Eggs, Pot],
            _ => &[Coat, Shoes, Book, Tack, Cart, Wagon, Coach, Blade, Shield],
        };
        self.order(c, site, driver, needs);
    }
}
#[test]
fn loft_stock_is_separate() {
    let mut p = Production::default();
    let upper = 2 + 3 * PLANE;
    p.deposit(2, Bread, 3, 1);
    p.deposit(upper, Coat, 1, 1);
    p.retain(&BTreeMap::from([(upper, Commerce)]));
    assert_eq!(p.lost, 3);
    assert_eq!(p.available(upper, Coat), 1);
}
#[test]
fn staffed_town_produces_and_reloads() {
    let mut c = super::tests::town();
    for _ in 0..850 {
        c.step();
    }
    assert!(!c.world.economy.production.farms.is_empty());
    let save = serde_json::to_string(&c.world.economy).unwrap();
    assert_eq!(c.world.economy, serde_json::from_str(&save).unwrap());
    assert!(c.validate_economy());
}

impl Production {
    fn settle_sale(
        &mut self,
        f: &mut finance::Finance,
        shop: Id,
        home: Id,
        g: Good,
        price: i64,
    ) -> bool {
        if price <= 0
            || !f.households.get(&home).is_some_and(|a| a.cash >= price)
            || !f
                .firms
                .get(&shop)
                .is_some_and(|a| a.cash <= finance::LIMIT - price)
            || !self.use_units(shop, g, 1)
        {
            return false;
        }
        f.households.get_mut(&home).unwrap().cash -= price;
        f.firms.get_mut(&shop).unwrap().cash += price;
        self.sales += price as u64;
        true
    }
    fn shop_day(&mut self, c: &mut City, crews: &BTreeMap<Id, Vec<u64>>, e: &Economy) {
        let mut shops = BTreeMap::<Id, Id>::new();
        for &site in crews.keys() {
            if c.world.lots.get(&site).is_some_and(|l| l.kind == Commerce)
                && !c.premises(site).closed
            {
                if let Some(net) = c.freight_district(site) {
                    shops.insert(net, site);
                }
            }
        }
        for &home in e
            .stock
            .keys()
            .filter(|h| c.world.lots.get(h).is_some_and(|l| l.kind == Homes))
        {
            let Some(&shop) = c.freight_district(home).and_then(|net| shops.get(&net)) else {
                continue;
            };
            if (u64::from(home) + c.day()).is_multiple_of(14)
                && !c.world.textiles.clothed(home, c.world.ticks)
                && self.settle_sale(&mut c.world.finance, shop, home, Coat, 4)
            {
                c.world.textiles.worn.insert(home, c.world.ticks);
            }
        }
        let mut listed = BTreeSet::new();
        let auctions: Vec<_> = self
            .lots
            .iter()
            .filter_map(|(&key, l)| {
                if l.carrier.is_some()
                    || l.reserved.is_some()
                    || c.world.enterprises.open(l.place)
                    || !listed.insert(l.place)
                {
                    return None;
                }
                let buyer = *shops.get(&c.freight_district(l.place)?)?;
                Some((key, buyer, crews[&buyer][0]))
            })
            .collect();
        for (key, buyer, who) in auctions {
            if self.sell(&mut c.world.finance, key, buyer, who, 0) {
                self.auctions += 1;
            }
        }
    }
}
#[test]
fn retail_neither_mints_cash_nor_duplicates_clothing() {
    let mut c = City::new(1, [1; 5]);
    let f = &mut c.world.finance;
    f.households.insert(2, Default::default());
    f.firms.insert(3, Default::default());
    let mut p = Production::default();
    p.deposit(3, Coat, 1, 2);
    assert!(!p.settle_sale(f, 3, 2, Coat, 4));
    assert_eq!(p.available(3, Coat), 1);
    f.households.get_mut(&2).unwrap().cash = 10;
    assert!(p.settle_sale(f, 3, 2, Coat, 4));
    assert!(!p.settle_sale(f, 3, 2, Coat, 4));
    assert_eq!(f.households[&2].cash, 6);
    assert_eq!(f.firms[&3].cash, 4);
}

#[test]
fn working_month() {
    let mut c = super::tests::town();
    for _ in 0..30 {
        for _ in 0..720 {
            c.step();
        }
        let e = &c.world.economy;
        assert!(e.conserved());
        assert!(e.production.balanced());
        assert!(c.validate_economy());
    }
    let p = &c.world.economy.production;
    assert!(p.consumed > 0 && p.sales > 0 && !p.finished.is_empty());
    assert!(p.supplied > 0);
    let site = *p.finished.keys().next().unwrap();
    let save = serde_json::to_vec(&c.world.economy).unwrap();
    let mut loaded = c.clone();
    loaded.world.economy = serde_json::from_slice(&save).unwrap();
    assert!(loaded.validate_economy());
    for _ in 0..720 {
        loaded.step();
        c.step();
    }
    assert_eq!(c.world.economy, loaded.world.economy);
    let old = c.world.economy.production.lost;
    c.edit(site, site, Erase);
    let p = &c.world.economy.production;
    assert!(p.lost > old && p.balanced() && c.world.economy.conserved());
}

#[test]
fn market_farm_converts_field_only_on_arrival() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 0));
    assert!(p.space(2) > 0);
    assert_eq!(p.farms[&2].pasture, 0);
    let old = p.farms[&2].fields;
    p.receive_animal(2, Animal::new(Species::Horse, 7, 1000, true))
        .unwrap();
    assert_eq!(p.farms[&2].fields + 1, old);
    assert_eq!(p.farms[&2].pasture, 1);
    for day in 1..=25 {
        p.husbandry(2, day, false, 0);
    }
    assert_eq!(p.deaths, 1);
}
#[test]
fn settlers_keep_horse_custody_on_arrival() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let mut party = settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap();
    for _ in 0..8 {
        party.advance_hour(&c);
    }
    assert_eq!(party.stores.horses, 2);
    c.world.camp = Some(party);
    for (k, x, z, x2, z2) in [
        (Road, 1, 5, 45, 5),
        (Homes, 1, 6, 12, 8),
        (Farms, 1, 1, 4, 4),
        (Commerce, 18, 3, 19, 4),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(x2, z2).unwrap(), k) > 0);
    }
    for _ in 0..720 * 6 {
        c.step();
    }
    let p = &c.world.economy.production;
    let transferred = p
        .herds
        .values()
        .flatten()
        .filter(|a| a.species == Species::Horse)
        .count();
    assert_eq!(transferred, 2);
    assert_eq!(c.world.camp.as_ref().unwrap().stores.horses, 0);
    assert_eq!(p.deaths, 0);
    assert!(c.validate_economy());
    assert!(p.balanced());
}
