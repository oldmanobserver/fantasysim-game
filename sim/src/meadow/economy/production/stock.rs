//! Storage and accounting for daily deliveries and maintenance.
use super::*;
impl Production {
    pub(super) fn weather(&mut self, day: u64, storm: bool, capacity: &BTreeMap<Id, u32>) {
        let mut remaining = capacity.clone();
        // A partly filled barn shelters the units which actually fit. Do not split
        // an outstanding reservation into independently claimable lots.
        let mut overflow = Vec::new();
        for (&key, l) in &mut self.lots {
            if self.picked.contains(&key) {
                continue;
            }
            let room = remaining.entry(l.place).or_default();
            if *room > 0
                && *room < u32::from(l.units)
                && l.reserved.is_none()
                && l.carrier.is_none()
            {
                let mut excess = l.clone();
                excess.units -= *room as u16;
                l.units = *room as u16;
                overflow.push(excess);
            }
            *room = room.saturating_sub(u32::from(l.units));
        }
        for excess in overflow {
            self.next += 1;
            self.lots.insert(self.next, excess);
        }
        remaining.clone_from(capacity);
        self.lots.retain(|key, l| {
            let room = remaining.entry(l.place).or_default();
            // Title passes on purchase, physical custody only at pickup.
            let moving = self.picked.contains(key);
            let exposed = moving || *room < u32::from(l.units);
            if !moving {
                *room = room.saturating_sub(u32::from(l.units));
            }
            let age = day.saturating_sub(l.day);
            let decay = match l.good {
                Milk | Fish | Meat | Game => 35,
                Eggs | Fruit | Bread => 14,
                Grain | Seed | Hay | Flour | Dried if exposed => 5,
                Cheese => {
                    if exposed {
                        7
                    } else {
                        2
                    }
                }
                // Ageing pantry stores suffer periodic pest damage even under cover.
                Grain | Flour | Dried if age >= 30 && age.is_multiple_of(14) => 8,
                _ => 0,
            };
            if age > 0 {
                l.quality = l
                    .quality
                    .saturating_sub(decay * (if storm && exposed { 2 } else { 1 }));
            }
            if l.quality == 0 {
                if exposed {
                    self.exposure_losses += u64::from(l.units);
                } else {
                    self.storage_losses += u64::from(l.units);
                }
                self.lost += u64::from(l.units);
                false
            } else {
                true
            }
        });
        self.clean_hauls();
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
    pub(super) fn use_units(&mut self, site: Id, g: Good, mut n: u16) -> bool {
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
    pub(super) fn sawmill(&mut self, site: Id, day: u64) {
        if day.is_multiple_of(90) && self.sheds.contains(&site) {
            if !self.use_units(site, Boards, 1) {
                self.sheds.remove(&site);
            }
            return;
        }
        // A wooden wedge can split windfall but never enables logging.
        let tool = if self.available(site, Axe) > 0 {
            Axe
        } else if self.make(site, day, (Axe, &[(Iron, 1), (Timber, 1)])) {
            return;
        } else if self.available(site, Wedge) > 0 {
            Wedge
        } else {
            self.make(site, day, (Wedge, &[(Timber, 2)]));
            return;
        };
        if self.available(site, Boards) >= 4
            && !self.sheds.contains(&site)
            && self.use_units(site, Boards, 4)
        {
            self.sheds.insert(site);
            return;
        }
        if self.available(site, Boards) < 16 && self.make(site, day, (Boards, &[(Timber, 1)])) {
            let mut used = false;
            self.lots.retain(|_, l| {
                if !used
                    && l.place == site
                    && l.good == tool
                    && l.reserved.is_none()
                    && l.carrier.is_none()
                {
                    used = true;
                    l.quality = l.quality.saturating_sub(10);
                    if l.quality == 0 {
                        self.lost += 1;
                        if l.units == 1 {
                            return false;
                        }
                        l.units -= 1;
                        l.quality = 100;
                    }
                }
                true
            });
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
    assert_eq!(p.available(4, Wedge), 1);
    assert_eq!(p.available(4, Axe), 0);
    p.deposit(4, Iron, 1, 14);
    p.deposit(4, Timber, 1, 14);
    p.sawmill(4, 14);
    assert_eq!(p.available(4, Axe), 1);
    assert_eq!(p.available(4, Iron), 0);
    assert!(p.balanced());
}

impl Production {
    // Quotes and settlement must price the same lot in its current condition.
    fn landed_price(&self, lot: &LotStock, haul: i64) -> i64 {
        let labour = match lot.good {
            Coach => 12,
            Wagon => 8,
            Cart | Armour => 4,
            Tack | Blade | Shield | Bed | Table => 2,
            Book | Coat | Wheel | Axle | Shoes | Chair | Tent | Barrel => 1,
            _ => 0,
        };
        let scarce = i64::from(self.available(lot.place, lot.good) < 4);
        let unit = ((1 + labour + scarce) * i64::from(lot.quality) + 50) / 100;
        i64::from(lot.units) * unit.max(1) + haul
    }
    pub(super) fn sell(
        &mut self,
        f: &mut finance::Finance,
        key: u64,
        buyer: Id,
        driver: u64,
        haul: i64,
    ) -> bool {
        self.sell_to(f, key, buyer, driver, haul, false)
    }
    fn sell_to(
        &mut self,
        f: &mut finance::Finance,
        key: u64,
        buyer: Id,
        driver: u64,
        haul: i64,
        public: bool,
    ) -> bool {
        let Some(lot) = self.lots.get(&key) else {
            return false;
        };
        let from = lot.place;
        if haul < 0
            || from == buyer
            || lot.reserved.is_some()
            || lot.carrier.is_some()
            || self.lots.values().any(|l| l.carrier == Some(driver))
        {
            return false;
        }
        let price = self.landed_price(lot, haul);
        let Some(seller) = f.firms.get(&from) else {
            return false;
        };
        if seller.cash > finance::LIMIT - price {
            return false;
        }
        let cash = if public {
            if f.cash < price {
                return false;
            }
            f.cash -= price;
            price
        } else {
            let Some(b) = f.firms.get_mut(&buyer) else {
                return false;
            };
            let cash = price.min(b.cash.max(0));
            if cash < price {
                if cash < price - cash
                    || self.credit.contains_key(&buyer)
                    || !self
                        .receipts
                        .get(&buyer)
                        .is_some_and(|v| v.iter().any(|r| r.from == from))
                {
                    return false;
                }
                self.credit.insert(
                    buyer,
                    (from, price - cash, self.trading_day.saturating_add(7)),
                );
            }
            b.cash -= cash;
            cash
        };
        f.firms.get_mut(&from).unwrap().cash += cash;
        let l = self.lots.get_mut(&key).unwrap();
        l.carrier = Some(driver);
        l.price = cash;
        self.hauls.insert(driver, key);
        l.owner = buyer;
        self.sales += cash as u64;
        self.supplier_events.push_front(SupplierEvent {
            day: self.trading_day,
            buyer,
            seller: from,
            paid: cash,
            remaining: price - cash,
            purchase: Some((l.good, l.units)),
        });
        self.supplier_events.truncate(256);
        true
    }
    pub(in crate::meadow) fn carrying(&self, id: u64) -> bool {
        self.hauls
            .get(&id)
            .is_some_and(|key| self.picked.contains(key))
    }
    pub(in crate::meadow) fn order_line(&self, id: u64) -> Option<String> {
        let key = self.hauls.get(&id)?;
        let l = self.lots.get(key)?;
        let (action, to) = if self.picked.contains(key) {
            ("Delivering", l.owner)
        } else {
            ("Collecting", l.place)
        };
        let mode = self.transport.get(&id).map_or("Foot", |b| b.label());
        Some(format!(
            "{mode} / {action} {} {:?} · lot {to}",
            l.units, l.good
        ))
    }
    pub(in crate::meadow::economy) fn delivery_step(
        &mut self,
        c: &City,
        id: u64,
        r: &mut Resident,
        advance: bool,
    ) -> bool {
        let Some(&key) = self.hauls.get(&id) else {
            return false;
        };
        if r.shopping || r.basket > 0 {
            return false;
        }
        let Some(l) = self.lots.get_mut(&key) else {
            return false;
        };
        if !advance && !self.picked.contains(&key) && r.target != Some(l.place) {
            return false;
        }
        if advance && c.door(l.place) == Some(r.at) {
            self.picked.insert(key);
        }
        let loaded = self.picked.contains(&key);
        if loaded && advance && c.door(l.owner) == Some(r.at) {
            self.hauls.remove(&id);
            self.picked.remove(&key);
            let receipts = self.receipts.entry(l.owner).or_default();
            receipts.push_front(Receipt {
                day: c.day(),
                from: l.place,
                units: l.units,
                good: l.good,
                paid: l.price,
                courier: id,
            });
            receipts.truncate(8);
            l.place = l.owner;
            l.carrier = None;
            self.release_booking(id);
            return false;
        }
        let to = if loaded { l.owner } else { l.place };
        let wheels = self.transport.get(&id).is_some_and(|b| b.wheels());
        let next = c.door(to).and_then(|gate| c.route_step(r.at, gate, wheels));
        r.target = Some(to);
        r.leisure = false;
        r.blocked = next.is_none();
        r.next = next.unwrap_or(r.at);
        true
    }
    pub(super) fn collect(&mut self, f: &mut finance::Finance) {
        self.credit.retain(|buyer, (seller, due, date)| {
            if self.trading_day < *date {
                return true;
            }
            let Some(a) = f.firms.get(seller) else {
                return true;
            };
            let room = finance::LIMIT - a.cash;
            let Some(b) = f.firms.get_mut(buyer) else {
                return true;
            };
            let pay = (*due).min(room).min(b.cash).max(0);
            b.cash -= pay;
            f.firms.get_mut(seller).unwrap().cash += pay;
            *due -= pay;
            self.sales += pay as u64;
            if pay > 0 {
                self.supplier_events.push_front(SupplierEvent {
                    day: self.trading_day,
                    buyer: *buyer,
                    seller: *seller,
                    paid: pay,
                    remaining: *due,
                    purchase: None,
                });
                self.supplier_events.truncate(256);
            }
            *due > 0
        });
    }
    pub(super) fn clean_hauls(&mut self) {
        self.hauls
            .retain(|&id, k| self.lots.get(k).is_some_and(|l| l.carrier == Some(id)));
        self.clean_bookings();
        self.picked
            .retain(|k| self.lots.get(k).is_some_and(|l| l.carrier.is_some()));
    }
    pub(super) fn occupied(&self, site: Id) -> u32 {
        self.lots
            .values()
            .filter(|l| l.owner == site)
            .map(|l| u32::from(l.units))
            .sum()
    }
    pub(super) fn order(&mut self, c: &mut City, site: Id, driver: u64, wants: &[Good], room: u32) {
        let paced = c.world.settlement_source.is_some();
        let Some(net) = c.district(site) else {
            if paced {
                for &good in wants {
                    if self.available(site, good) < 2 {
                        self.enquire(site, good, orders::ResultOfOrder::NoRoute);
                    }
                }
            }
            return;
        };
        for &good in wants {
            if self.available(site, good) >= 2
                || self
                    .lots
                    .values()
                    .any(|l| l.owner == site && l.good == good && l.carrier.is_some())
            {
                continue;
            }
            let offer = self
                .lots
                .iter()
                .filter(|(_, l)| {
                    l.good == good
                        && u32::from(l.units) <= room
                        && l.place != site
                        // Allow a fully supplied coachworks one shift to finish
                        // its own wagon before releasing it for general retail.
                        && !(good == Wagon
                            && l.origin == l.place
                            && self.trading_day.saturating_sub(l.day) <= 1
                            && self.available(l.place, Cloth) >= 2
                            && self.available(l.place, Leather) >= 1
                            && self.available(l.place, Chair) >= 1
                            && c.world.lots.get(&l.place).is_some_and(|lot| lot.kind == Industry))
                        && c.world.enterprises.open(l.place)
                        && c.world.society.open(l.place)
                        && l.carrier.is_none()
                        && l.reserved.is_none()
                        && c.district(l.place) == Some(net)
                })
                .filter_map(|(&key, l)| {
                    let dist = (l.place % SIDE).abs_diff(site % SIDE)
                        + (l.place / SIDE).abs_diff(site / SIDE);
                    let wide = c
                        .freight_district(site)
                        .is_some_and(|n| c.freight_district(l.place) == Some(n));
                    let trained = self
                        .receipts
                        .get(&site)
                        .is_some_and(|rs| rs.iter().any(|r| r.courier == driver));
                    let (haul, booking) =
                        self.choose_mode(site, l.good, l.units, dist, wide, trained)?;
                    let units = i64::from(l.units);
                    let landed = self.landed_price(l, haul);
                    Some((landed * 100 / units, landed, haul, key, booking))
                })
                .min();
            if let Some((_, price, haul, key, booking)) = offer {
                let public = c
                    .world
                    .lots
                    .get(&site)
                    .is_some_and(|l| matches!(l.kind, School | Clinic));
                let seller = self.lots[&key].place;
                if self.sell_to(&mut c.world.finance, key, site, driver, haul, public) {
                    if paced {
                        self.enquire(
                            site,
                            good,
                            orders::ResultOfOrder::Booked {
                                seller,
                                price,
                                haul,
                            },
                        );
                    }
                    if let Some(b) = booking {
                        self.book(driver, b);
                    }
                    return;
                }
                if paced {
                    let cash = if public {
                        c.world.finance.cash
                    } else {
                        c.world.finance.firms.get(&site).map_or(0, |a| a.cash)
                    };
                    self.enquire(
                        site,
                        good,
                        if cash < price {
                            orders::ResultOfOrder::Unaffordable
                        } else {
                            orders::ResultOfOrder::Unavailable
                        },
                    );
                }
            } else if paced {
                let mut outcome = orders::ResultOfOrder::Stockout;
                for lot in self
                    .available_lots()
                    .filter(|l| l.place != site && l.good == good)
                {
                    if c.district(lot.place) == Some(net) {
                        outcome = orders::ResultOfOrder::Unavailable;
                        break;
                    }
                    outcome = orders::ResultOfOrder::NoRoute;
                }
                self.enquire(site, good, outcome);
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
    assert!(!p.carrying(1));
    assert!(p.order_line(1).unwrap().contains("Collecting"));
    assert!(!p.sell(f, key, 2, 1, 1));
    let second = p.deposit(1, Boards, 1, 1);
    assert!(!p.sell(f, second, 2, 1, 0));
    assert!(p.sell(f, second, 2, 2, 0));
    assert_eq!(f.firms[&1].cash + f.firms[&2].cash, 10);
    assert_eq!(p.available(1, Boards) + p.available(2, Boards), 0);
}

#[test]
fn barn_saves_its_share_of_a_split_load() {
    let mut p = Production::default();
    p.deposit(1, Grain, 5, 1);
    for day in 2..=11 {
        p.weather(day, true, &BTreeMap::from([(1, 3)]));
    }
    assert_eq!((p.available(1, Grain), p.lost, p.output), (3, 2, 5));
    assert!(p.balanced());
}

#[test]
fn sawmill_leaves_spare_tool_and_loses_unrepaired_shed() {
    let mut p = Production::default();
    let first = p.deposit(2, Axe, 1, 1);
    let spare = p.deposit(2, Axe, 1, 1);
    p.deposit(2, Timber, 1, 1);
    p.sawmill(2, 2);
    assert_eq!((p.lots[&first].quality, p.lots[&spare].quality), (90, 100));
    p.sheds.insert(2);
    p.sawmill(2, 90);
    assert!(p.sheds.contains(&2));
    p.sawmill(2, 180);
    assert!(!p.sheds.contains(&2));
    assert!(p.balanced());
}

#[test]
fn inbound_cargo_counts_toward_tenant_capacity() {
    let mut p = Production::default();
    let id = p.deposit(1, Cloth, 3, 1);
    let upper = 2 + 3 * PLANE;
    let l = p.lots.get_mut(&id).unwrap();
    l.owner = upper;
    l.carrier = Some(8);
    assert_eq!(p.occupied(2), 0);
    assert_eq!(p.occupied(upper), 3);
    assert_eq!(p.available(upper, Cloth), 0);
}

#[test]
fn street_receipts_survive_reload_and_never_repeat() {
    let mut c = super::super::tests::town();
    for _ in 0..720 * 6 {
        c.step();
    }
    let p = &c.world.economy.production;
    assert!(p
        .receipts
        .values()
        .flatten()
        .any(|r| r.paid > 0 && r.courier > 0));
    let save = c.encode().unwrap();
    c.restore(&save).unwrap();
    assert!(c.validate_economy());
}

#[test]
fn supplier_credit_requires_history_and_real_cash() {
    let mut c = City::new(1, [1; 5]);
    let f = &mut c.world.finance;
    f.firms.entry(1).or_default().cash = 0;
    f.firms.entry(2).or_default().cash = 2;
    let mut p = Production::default();
    let k = p.deposit(1, Boards, 2, 1);
    assert!(!p.sell(f, k, 2, 9, 0));
    p.receipts.entry(2).or_default().push_front(Receipt {
        day: 1,
        from: 1,
        units: 1,
        good: Boards,
        paid: 1,
        courier: 9,
    });
    assert!(p.sell(f, k, 2, 9, 0));
    assert_eq!(f.firms[&1].cash, 2);
    let mut p: Production = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    p.trading_day = 8;
    p.collect(f);
    assert_eq!(p.credit[&2].1, 2);
    assert_eq!(p.supplier_events.len(), 1);
    assert_eq!(p.supplier_events[0].purchase, Some((Boards, 2)));
    for remaining in [1, 0] {
        f.firms.get_mut(&2).unwrap().cash = 1;
        p.collect(f);
        p.collect(f);
        let event = &p.supplier_events[0];
        assert_eq!(
            (
                event.buyer,
                event.seller,
                event.paid,
                event.remaining,
                event.purchase
            ),
            (2, 1, 1, remaining, None)
        );
    }
    assert_eq!(p.supplier_events.len(), 3);
    assert_eq!(
        p.supplier_events.iter().map(|ev| ev.paid).sum::<i64>(),
        f.firms[&1].cash
    );
    assert!(p.credit.is_empty());
    assert_eq!(f.firms[&1].cash, 4);
    assert_eq!(f.firms[&2].cash, 0);
    c.world.economy.production = p;
    assert_eq!(c.supplier_history(1)[0], "D8 Debt / 1 from #2");
    assert_eq!(c.supplier_history(2)[1], "D8 Debt / 1 paid #1 / 1 due");
    assert!(c.supplier_history(2)[2].contains("2 Boards"));
    assert!(c.supplier_history(3).is_empty());
}

#[test]
fn awaiting_collection_still_occupies_the_sellers_barn() {
    let mut c = City::new(1, [1; 5]);
    let f = &mut c.world.finance;
    f.firms.entry(1).or_default().cash = 0;
    f.firms.entry(2).or_default().cash = 20;
    let mut p = Production::default();
    let paid = p.deposit(1, Grain, 2, 1);
    let surplus = p.deposit(1, Grain, 2, 1);
    assert!(p.sell(f, paid, 2, 9, 0));
    assert!(!p.reserve(paid, 10));
    let room = BTreeMap::from([(1, 2)]);
    p.weather(2, true, &room);
    assert_eq!(p.lots[&paid].quality, 100);
    assert_eq!(p.lots[&surplus].quality, 90);
    let mut p: Production = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    p.picked.insert(paid);
    for day in 3..=12 {
        p.weather(day, true, &room);
    }
    assert_eq!(p.lots[&surplus].quality, 90);
    assert_eq!(p.lost, 2);
    assert!(p.hauls.is_empty() && p.picked.is_empty() && p.balanced());
}

#[test]
fn school_order_uses_public_cash_and_waits_for_courier() {
    let mut c = City::new(1, [1; 5]);
    let f = &mut c.world.finance;
    f.firms.insert(2, Default::default());
    let mut p = Production::default();
    let k = p.deposit(2, Book, 1, 1);
    f.cash = 0;
    assert!(!p.sell_to(f, k, 3, 8, 1, true));
    f.cash = 8;
    assert!(p.sell_to(f, k, 3, 8, 1, true));
    assert_eq!(f.cash, 4);
    assert_eq!(f.firms[&2].cash, 4);
    assert_eq!(p.available(3, Book), 0);
    assert!(!p.use_units(3, Book, 1));
    assert_eq!(p.lots[&k].carrier, Some(8));
    assert!(!p.sell_to(f, k, 3, 9, 1, true));
    assert_eq!(f.cash, 4);
}

#[test]
fn lot_quote_distinguishes_condition_scarcity_and_work() {
    let mut p = Production::default();
    let k = p.deposit(1, Coach, 1, 1);
    assert_eq!(p.landed_price(&p.lots[&k], 0), 14);
    p.deposit(1, Coach, 3, 2);
    assert_eq!(p.landed_price(&p.lots[&k], 0), 13);
    p.lots.get_mut(&k).unwrap().quality = 40;
    assert_eq!(p.landed_price(&p.lots[&k], 3), 8);
    let t = p.deposit(1, Timber, 1, 1);
    assert_eq!(p.landed_price(&p.lots[&t], 3), 5);
}
