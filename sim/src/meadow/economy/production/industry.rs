//! Household occupations, local retail and workshop recipes.
use super::*;
impl Production {
    pub(super) fn alterations(&mut self, c: &mut City, e: &Economy) {
        let tick = c.world.ticks;
        self.tailoring.clear();
        let mut available = BTreeMap::<Id, Vec<(Id, u64)>>::new();
        let mut homes = BTreeMap::new();
        for (&who, r) in &e.residents {
            let hands = homes.entry(r.home).or_insert(0usize);
            if *hands >= self.benches(r.home, c.property(r.home).len()) {
                continue;
            }
            if r.job.is_none()
                && r.target.is_none()
                && !self.hauls.contains_key(&who)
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
                    available.entry(net).or_default().push((r.home, who));
                    *hands += 1;
                }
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
        if c.world.settlement_source.is_some() {
            // Reserved benches are not shared between paid fittings and repairs.
            for (&who, r) in &e.residents {
                if c.coat_days(who) > 0 || !(c.day() + who % 14).is_multiple_of(14) {
                    continue;
                }
                let Some(net) = c.district(r.home) else {
                    continue;
                };
                let Some(tailors) = available.get_mut(&net) else {
                    continue;
                };
                let Some(index) = tailors.iter().position(|(home, _)| *home != r.home) else {
                    continue;
                };
                let (provider, maker) = tailors[index];
                let supply = self
                    .available_lots()
                    .find(|l| {
                        l.good == Cloth
                            && c.district(l.place) == Some(net)
                            && !c.premises(l.place).closed
                            && self.available(l.place, Cloth) >= 2
                            && self.available(l.place, Thread) > 0
                            && c.world.finance.firms.contains_key(&l.place)
                            && e.residents.values().any(|seller| {
                                seller.job == Some(l.place)
                                    && seller.target == Some(l.place)
                                    && c.door(l.place) == Some(seller.at)
                                    && seller.at == seller.next
                                    && !seller.blocked
                            })
                    })
                    .map(|l| l.place);
                let Some(supplier) = supply else { continue };
                if self.sew_for(&mut c.world.finance, r.home, provider, supplier) {
                    tailors.swap_remove(index);
                    self.tailoring.insert(maker, r.home);
                    let child = !c.can_work(who, r.ancestry);
                    c.world
                        .textiles
                        .fit_piece(r.home, tick, who, child, r.ancestry);
                }
            }
        }
        for id in customers {
            let Some(providers) = c.district(id).and_then(|d| available.get_mut(&d)) else {
                continue;
            };
            let Some(index) = providers.iter().position(|&(p, _)| p != id) else {
                continue;
            };
            let (provider, who) = providers[index];
            // Repair scraps are a substitute for new cloth. Quote only open,
            // connected suppliers with unreserved materials on the premises.
            let supplier = [Rags, Thread, Cloth].into_iter().find_map(|g| {
                self.lots
                    .values()
                    .find(|lot| {
                        lot.good == g
                            && lot.carrier.is_none()
                            && lot.reserved.is_none()
                            && c.world.finance.firms.contains_key(&lot.place)
                            && c.district(lot.place) == c.district(id)
                            && !c.premises(lot.place).closed
                            && e.residents.values().any(|r| r.job == Some(lot.place))
                    })
                    .map(|l| (l.place, g))
            });
            if supplier.is_some_and(|(shop, material)| {
                self.mend(&mut c.world.finance, id, provider, shop, material)
            }) {
                providers.swap_remove(index);
                self.tailoring.insert(who, id);
                let since = c.world.textiles.worn.get_mut(&id).unwrap();
                *since = since.saturating_add(3 * 720).min(tick);
                self.mended.insert(id, *since);
            }
        }
    }
    fn benches(&self, home: Id, area: usize) -> usize {
        let demand = self.orders.get(&home).copied().unwrap_or_default();
        (1 + demand as usize / 4).min((area / 3).max(1))
    }
    fn mend(
        &mut self,
        f: &mut finance::Finance,
        client: Id,
        provider: Id,
        shop: Id,
        material: Good,
    ) -> bool {
        if client == provider
            || !f
                .households
                .get(&provider)
                .is_some_and(|a| a.cash < finance::LIMIT)
        {
            return false;
        }
        let price = if material == Cloth { 2 } else { 1 };
        if f.households.get(&client).is_none_or(|a| a.cash <= price)
            || !self.settle_sale(f, shop, client, material, price)
        {
            return false;
        }
        f.households.get_mut(&client).unwrap().cash -= 1;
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
    f.firms.insert(5, Default::default());
    assert!(!p.mend(f, 2, 3, 5, Rags));
    f.households.get_mut(&2).unwrap().cash = 8;
    assert!(!p.mend(f, 2, 3, 5, Cloth));
    let key = p.deposit(5, Rags, 4, 1);
    assert!(p.reserve(key, 11));
    assert!(!p.mend(f, 2, 3, 5, Rags));
    assert_eq!(f.households[&2].cash, 8);
    assert!(p.cancel(key, 11));
    for _ in 0..4 {
        assert!(p.mend(f, 2, 3, 5, Rags));
    }
    assert_eq!(f.firms[&5].cash, 4);
    assert_eq!(f.households[&2].cash, 0);
    assert!(p.balanced());
    assert_eq!(p.orders[&3], 4);
    assert_eq!(p.benches(3, 6), 2);
    assert_eq!(p.benches(3, 3), 1);
    assert_eq!(p.benches(2, 6), 1);
    assert_eq!(f.households[&3].cash, 4);
}

type Recipe = (Good, &'static [(Good, u16)]);
const RECIPES: &[Recipe] = &[
    (Coach, &[(Wagon, 1), (Cloth, 2), (Chair, 1), (Leather, 1)]),
    (
        Wagon,
        &[(Wheel, 4), (Iron, 2), (Boards, 4), (Axle, 2), (Nail, 1)],
    ),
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
    (Charcoal, &[(Offcut, 3)]),
    (Charcoal, &[(Timber, 1)]),
    (Leather, &[(Hide, 1)]),
    (Paper, &[(Rags, 2)]),
    (Paper, &[(Flax, 1)]),
    (Armour, &[(Iron, 3), (Leather, 1)]),
    (Nail, &[(Iron, 1)]),
    (Axle, &[(Boards, 2), (Iron, 1)]),
    (RoofTile, &[(Clay, 1), (Charcoal, 1)]),
    (Table, &[(Boards, 2), (Nail, 1)]),
    (Dye, &[(Fruit, 2)]),
    (Cloth, &[(Thread, 2)]),
    (Thread, &[(Wool, 1)]),
    (Thread, &[(Flax, 1)]),
];
impl Production {
    pub(super) fn make(&mut self, site: Id, day: u64, (good, inputs): Recipe) -> bool {
        if !inputs
            .iter()
            .all(|&(g, n)| self.available(site, g) >= u32::from(n))
        {
            return false;
        }
        let mut trace = matches!(
            good,
            Coach | Cart | Wagon | Axle | Wheel | Nail | Iron | Leather | Tack | Boards
        )
        .then(|| {
            Box::new(BuildTrace {
                serial: 0,
                makers: BTreeSet::new(),
                sources: BTreeSet::new(),
            })
        });
        let mut quality = 100;
        let mut sources = Vec::new();
        for &(g, n) in inputs {
            let mut need = n;
            for l in self.lots.values().filter(|l| {
                l.good == g && l.place == site && l.carrier.is_none() && l.reserved.is_none()
            }) {
                quality = quality.min(l.quality);
                if let Some(t) = &mut trace {
                    t.sources.insert((g, l.origin));
                    if let Some(part) = &l.trace {
                        t.sources.extend(&part.sources);
                        t.makers.extend(&part.makers);
                    }
                }
                sources.push((g, l.origin, need.min(l.units)));
                need = need.saturating_sub(l.units);
                if need == 0 {
                    break;
                }
            }
            self.use_units(site, g, n);
        }
        let key = self.deposit(site, good, 1, day);
        let lot = self.lots.get_mut(&key).unwrap();
        lot.quality = quality;
        if let Some(t) = &mut trace {
            t.serial = key;
        }
        lot.trace = trace;
        let scrap = match good {
            Coat | Tent | Shoes => Some(Rags),
            Bed | Chair | Wheel | Table | Axle => Some(Offcut),
            _ => None,
        };
        if let Some(scrap) = scrap {
            self.deposit(site, scrap, 1, day);
        }
        self.finished.insert(site, good);
        self.batches.insert(
            site,
            Batch {
                output: good,
                day,
                inputs: sources,
            },
        );
        true
    }
    pub(super) fn commission(&mut self, site: Id, day: u64, grade: u8) {
        // A wheel set waiting for its running gear has priority over spare wheels.
        if grade > 0 && self.available(site, Wheel) >= 4 && self.available(site, Wagon) == 0 {
            let mut waiting = false;
            for g in [Axle, Nail] {
                // Wait for paid parts before making duplicates.
                // Assembly itself must wait for physical receipt.
                let inbound: u32 = self
                    .lots
                    .values()
                    .filter(|l| l.owner == site && l.good == g && l.carrier.is_some())
                    .map(|l| u32::from(l.units))
                    .sum();
                let needed = if g == Axle { 2 } else { 1 };
                let here = self.available(site, g);
                if here < needed && here + inbound >= needed {
                    waiting = true;
                }
                if here + inbound < needed {
                    if let Some(&recipe) = RECIPES.iter().find(|r| r.0 == g) {
                        if self.make(site, day, recipe) {
                            return;
                        }
                    }
                }
            }
            // Keep the wheels for the paid order instead of building a cart.
            if waiting {
                return;
            }
        }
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
    p.deposit(1, Nail, 1, 2);
    p.deposit(1, Axle, 1, 2);
    assert!(!p.make(1, 2, recipe));
    assert_eq!(p.consumed, 0);
    p.deposit(1, Axle, 1, 2);
    assert!(p.make(1, 2, recipe));
    assert_eq!(p.available(1, Wagon), 1);
    assert_eq!(p.consumed, 13);
}

impl Production {
    pub(super) fn artisan_grade(
        &mut self,
        workers: &[u64],
        careers: &careers::Careers,
        site: Id,
        day: u64,
    ) -> u8 {
        let Some(&master) = workers.iter().max_by_key(|&&who| {
            careers
                .premium(who, Industry)
                .max(i64::from(self.training.get(&who) == Some(&8)))
        }) else {
            return 0;
        };
        let rank = (careers.premium(master, Industry) as u8)
            .max(u8::from(self.training.get(&master) == Some(&8)));
        if rank > 0 && day.is_multiple_of(7) {
            if let Some(&student) = workers.iter().find(|&&who| {
                who != master
                    && careers.premium(who, Industry) == 0
                    && self.training.get(&who).copied().unwrap_or_default() < 8
            }) {
                if self.use_units(site, Boards, 1) {
                    *self.training.entry(student).or_default() += 1;
                    self.lessons.insert(site, (master, student));
                    return 0;
                }
            }
        }
        rank
    }
    pub(super) fn qualified(rank: u8, g: Good) -> bool {
        match g {
            Coach => rank >= 2,
            Wagon | Blade | Shield | Book | Tack | Armour => rank >= 1,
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
    pub(super) fn retail(&mut self, c: &mut City, site: Id, driver: u64, capacity: u32) {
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
        self.order(c, site, driver, needs, capacity - usage);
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
impl Production {
    fn fits(&self, site: Id, key: u64, capacity: &BTreeMap<Id, u32>) -> bool {
        self.lots.get(&key).is_some_and(|l| {
            u32::from(l.units)
                <= capacity
                    .get(&site)
                    .copied()
                    .unwrap_or(0)
                    .saturating_sub(self.occupied(site))
        })
    }
    pub(super) fn settle_sale(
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
    pub(super) fn shop_day(
        &mut self,
        c: &mut City,
        crews: &BTreeMap<Id, Vec<u64>>,
        e: &Economy,
        capacity: &BTreeMap<Id, u32>,
    ) {
        let mut counters = BTreeMap::<Id, Vec<Id>>::new();
        let mut shops = BTreeMap::<Id, Id>::new();
        for &site in crews.keys() {
            if c.world.lots.get(&site).is_some_and(|l| l.kind == Commerce)
                && !c.premises(site).closed
            {
                if let Some(net) = c.freight_district(site) {
                    if c.world.settlement_source.is_some()
                        && !crews[&site].is_empty()
                        && c.world.enterprises.open(site)
                    {
                        counters.entry(net).or_default().push(site);
                    }
                    shops.insert(net, site);
                }
            }
        }
        for &home in e
            .stock
            .keys()
            .filter(|h| c.world.lots.get(h).is_some_and(|l| l.kind == Homes))
        {
            let net = c.freight_district(home);
            if (u64::from(home) + c.day()).is_multiple_of(14)
                && !c.world.textiles.clothed(home, c.world.ticks)
            {
                let residents: Vec<_> = e
                    .residents
                    .iter()
                    .filter(|(_, r)| r.home == home)
                    .map(|(&who, r)| (who, !c.can_work(who, r.ancestry), r.ancestry))
                    .collect();
                for &(who, child, roots) in &residents {
                    if c.coat_days(who) > 0 {
                        continue;
                    }
                    if c.world.settlement_source.is_some() {
                        let stores = net
                            .and_then(|n| counters.get(&n))
                            .map_or(&[][..], Vec::as_slice);
                        if !self.buy_coat(&mut c.world.finance, home, stores) {
                            continue;
                        }
                    } else {
                        let Some(&shop) = net.and_then(|n| shops.get(&n)) else {
                            break;
                        };
                        if !self.settle_sale(&mut c.world.finance, shop, home, Coat, 4) {
                            break;
                        }
                    }
                    c.world
                        .textiles
                        .fit_piece(home, c.world.ticks, who, child, roots);
                }
                if !residents.is_empty()
                    && residents.iter().all(|&(who, _, _)| c.coat_days(who) > 0)
                {
                    c.world.textiles.close_fitting(home, c.world.ticks);
                }
            }
        }
        // Return paid goods still in the failed supplier's yard before the estate auction.
        let pending: Vec<_> = self
            .lots
            .iter()
            .filter_map(|(&key, l)| {
                (l.carrier.is_some() && c.world.enterprises.for_sale(l.place, c.world.ticks))
                    .then_some(key)
            })
            .collect();
        for key in pending {
            self.refund_uncollected(&mut c.world.finance, key);
        }
        let mut listed = BTreeSet::new();
        let auctions: Vec<_> = self
            .lots
            .iter()
            .filter_map(|(&key, l)| {
                if l.carrier.is_some()
                    || l.reserved.is_some()
                    || !c.world.enterprises.for_sale(l.place, c.world.ticks)
                    || !listed.insert(l.place)
                {
                    return None;
                }
                let buyer = *shops.get(&c.freight_district(l.place)?)?;
                Some((key, buyer, crews[&buyer][0]))
            })
            .collect();
        for (key, buyer, who) in auctions {
            if self.fits(buyer, key, capacity)
                && self.sell(&mut c.world.finance, key, buyer, who, 0)
            {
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
fn wheel_quality_follows_iron_and_offcuts_can_replace_timber() {
    let mut p = Production::default();
    let iron = p.deposit(1, Iron, 3, 1);
    p.lots.get_mut(&iron).unwrap().quality = 74;
    p.deposit(1, Boards, 3, 1);
    for day in 1..=3 {
        assert!(p.make(1, day, (Wheel, &[(Iron, 1), (Boards, 1)])));
    }
    assert!(p
        .lots
        .values()
        .filter(|l| l.good == Wheel)
        .all(|l| l.quality == 74));
    assert_eq!(p.available(1, Offcut), 3);
    assert!(p.make(1, 4, (Charcoal, &[(Offcut, 3)])));
    assert!(p.balanced());
}

#[test]
fn new_master_teaches_instead_of_filling_order() {
    let mut p = Production::default();
    p.training.insert(2, 8);
    p.deposit(1, Boards, 1, 1);
    assert_eq!(
        p.artisan_grade(&[2, 3], &careers::Careers::default(), 1, 7),
        0
    );
    assert_eq!(p.lessons[&1], (2, 3));
    assert_eq!(p.training[&3], 1);
    assert_eq!(p.available(1, Boards), 0);
    assert_eq!(
        p.artisan_grade(&[3], &careers::Careers::default(), 1, 14),
        0
    );
    assert_eq!(p.training[&3], 1);
}

#[test]
fn estate_auction_must_fit_before_payment() {
    let mut p = Production::default();
    let key = p.deposit(1, Boards, 4, 1);
    p.deposit(3, Iron, 2, 1);
    let capacity = BTreeMap::from([(3, 5)]);
    assert!(!p.fits(3, key, &capacity));
    assert!(p.take_goods(3, Iron, 1));
    assert!(p.fits(3, key, &capacity));
    assert!(p.balanced());
}

#[test]
fn production_batch_traces_ingredients_after_consumption() {
    let mut p = Production::default();
    let key = p.deposit(1, Boards, 1, 1);
    p.lots.get_mut(&key).unwrap().origin = 12;
    assert!(p.make(1, 3, (Chair, &[(Boards, 1)])));
    let p: Production = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(p.latest_batch(1).unwrap(), "D3 Chair / 1 Boards #12");
    assert!(p.available(1, Boards) == 0 && p.balanced());
}

impl Production {
    fn refund_uncollected(&mut self, f: &mut finance::Finance, key: u64) -> bool {
        let Some(l) = self.lots.get_mut(&key) else {
            return false;
        };
        let Some(driver) = l.carrier else {
            return false;
        };
        if self.picked.contains(&key)
            || self.credit.contains_key(&l.owner)
            || l.price <= 0
            || !f
                .firms
                .get(&l.owner)
                .is_some_and(|a| a.cash <= finance::LIMIT - l.price)
            || !f.firms.get(&l.place).is_some_and(|a| a.cash >= l.price)
        {
            return false;
        }
        f.firms.get_mut(&l.place).unwrap().cash -= l.price;
        f.firms.get_mut(&l.owner).unwrap().cash += l.price;
        self.refunded += l.price as u64;
        self.hauls.remove(&driver);
        l.owner = l.place;
        l.price = 0;
        l.carrier = None;
        true
    }
}
#[test]
fn axle_supplier_can_only_refund_before_collection() {
    let mut c = City::new(1, [1; 5]);
    let f = &mut c.world.finance;
    f.firms.insert(1, Default::default());
    f.firms.entry(2).or_default().cash = 30;
    let mut p = Production::default();
    let k = p.deposit(1, Axle, 2, 1);
    assert!(p.sell(f, k, 2, 3, 1));
    p.picked.insert(k);
    assert!(!p.refund_uncollected(f, k));
    p.picked.remove(&k);
    assert!(p.refund_uncollected(f, k));
    assert!(!p.refund_uncollected(f, k));
    assert_eq!((f.firms[&1].cash, f.firms[&2].cash), (0, 30));
    assert_eq!(p.available(1, Axle), 2);
    assert!(p.hauls.is_empty());
}
#[test]
fn coachworks_completes_running_gear_before_upholstery() {
    let mut p = Production::default();
    for (good, n) in [(Wheel, 4), (Iron, 5), (Boards, 8), (Cloth, 2), (Chair, 1)] {
        p.deposit(1, good, n, 1);
    }
    for day in 1..=4 {
        p.commission(1, day, 2);
    }
    assert_eq!(p.available(1, Wagon), 1);
    assert!(!p.make(1, 5, RECIPES[0]));
    p.deposit(1, Leather, 1, 5);
    p.commission(1, 5, 2);
    assert_eq!(p.available(1, Coach), 1);
    assert_eq!(p.available(1, Wagon), 0);
    assert!(p.balanced());
}

#[test]
fn delivered_coach_keeps_chassis_and_timber_provenance() {
    let mut p = Production::default();
    p.deposit(4, Timber, 4, 1);
    for _ in 0..4 {
        assert!(p.make(4, 2, (Boards, &[(Timber, 1)])));
    }
    for l in p.lots.values_mut() {
        l.place = 5;
        l.owner = 5;
    }
    for (g, n) in [
        (Wheel, 4),
        (Iron, 2),
        (Axle, 2),
        (Nail, 1),
        (Leather, 1),
        (Cloth, 2),
        (Chair, 1),
    ] {
        p.deposit(5, g, n, 3);
    }
    assert!(p.make(5, 4, RECIPES[1]));
    assert!(p.make(5, 5, RECIPES[0]));
    let k = p.next;
    let l = p.lots.get_mut(&k).unwrap();
    l.owner = 6;
    l.place = 6;
    let mut q: Production = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    let (builder, t) = q.body_lot(6, Coach).unwrap();
    let t = t.unwrap();
    assert_eq!((builder, t.serial), (5, k));
    for source in [(Timber, 4), (Iron, 5), (Leather, 5), (Wagon, 5)] {
        assert!(t.sources.contains(&source));
    }
    assert!(q.take_goods(6, Coach, 1));
    assert!(q.body_lot(6, Coach).is_none());
    assert!(q.balanced());
}

impl Production {
    fn sew_for(&mut self, f: &mut finance::Finance, home: Id, tailor: Id, supplier: Id) -> bool {
        // Two lengths of cloth and a spool, one crown to the tailor.
        if home == tailor
            || self.available(supplier, Cloth) < 2
            || self.available(supplier, Thread) < 1
            || f.households.get(&home).is_none_or(|a| a.cash < 4)
            || f.households
                .get(&tailor)
                .is_none_or(|a| a.cash >= finance::LIMIT)
            || f.firms
                .get(&supplier)
                .is_none_or(|a| a.cash > finance::LIMIT - 3)
        {
            return false;
        }
        self.use_units(supplier, Cloth, 2);
        self.use_units(supplier, Thread, 1);
        f.households.get_mut(&home).unwrap().cash -= 4;
        f.households.get_mut(&tailor).unwrap().cash += 1;
        f.firms.get_mut(&supplier).unwrap().cash += 3;
        self.sales += 3;
        let n = self.orders.entry(tailor).or_default();
        *n = n.saturating_add(1);
        self.enquire(
            home,
            Coat,
            orders::ResultOfOrder::Booked {
                seller: tailor,
                price: 4,
                haul: 0,
            },
        );
        true
    }
}
#[test]
fn phase382_no_fabric_no_fitting() {
    let mut c = City::new(46, [1; 5]);
    let f = &mut c.world.finance;
    f.households.insert(1, Default::default());
    f.households.get_mut(&1).unwrap().cash = 4;
    f.households.insert(2, Default::default());
    f.firms.insert(3, Default::default());
    let mut p = Production::default();
    p.deposit(3, Cloth, 2, 1);
    assert!(!p.sew_for(f, 1, 2, 3));
    let spool = p.deposit(3, Thread, 1, 1);
    assert!(p.reserve(spool, 8));
    assert!(!p.sew_for(f, 1, 2, 3));
    assert!(p.cancel(spool, 8));
    assert!(p.sew_for(f, 1, 2, 3));
    assert_eq!(
        (
            f.households[&1].cash,
            f.households[&2].cash,
            f.firms[&3].cash
        ),
        (0, 1, 3)
    );
    assert_eq!(p.orders[&2], 1);
    assert!(p.balanced());
    assert_eq!(p.consumed, 3);
}

impl Production {
    fn buy_coat(&mut self, f: &mut finance::Finance, home: Id, stores: &[Id]) -> bool {
        use orders::ResultOfOrder::*;
        let outcome = if stores.is_empty() {
            NoRoute
        } else if f.households.get(&home).is_none_or(|a| a.cash < 4) {
            Unaffordable
        } else if let Some(&seller) = stores
            .iter()
            .find(|&&s| self.settle_sale(f, s, home, Coat, 4))
        {
            Booked {
                seller,
                price: 4,
                haul: 0,
            }
        } else if stores.iter().all(|&s| self.available(s, Coat) == 0) {
            Stockout
        } else {
            Unavailable
        };
        let filled = matches!(outcome, Booked { .. });
        self.enquire(home, Coat, outcome);
        filled
    }
}
#[test]
fn phase385_no_crew_no_sale() {
    let mut c = City::new(46, [1; 5]);
    let f = &mut c.world.finance;
    f.households.insert(2, Default::default());
    f.households.get_mut(&2).unwrap().cash = 8;
    f.firms.insert(3, Default::default());
    f.firms.insert(4, Default::default());
    let mut p = Production::default();
    p.deposit(4, Coat, 1, 1);
    assert!(!p.buy_coat(f, 2, &[]));
    assert!(!p.buy_coat(f, 2, &[3]));
    assert!(p.buy_coat(f, 2, &[3, 4]));
    assert!(!p.buy_coat(f, 2, &[3, 4]));
    assert_eq!(f.households[&2].cash, 4);
    assert_eq!(p.sales, 4);
    assert!(p.balanced());
}
