//! Parcel stores supplement the existing household meal ledger.
use super::*;
mod holdings;
mod industry;
mod orders;
mod porter;
mod stock;
pub use holdings::{Animal, Holding, Soil, Species};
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
    Wedge,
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
    Rags,
    Offcut,
    Table,
    RoofTile,
    Armour,
    Nail,
    Axle,
    Dye,
}
use Good::*;
/// Local lot identity and upstream workshops travel with parts and the finished chassis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct BuildTrace {
    pub serial: u64,
    makers: BTreeSet<u64>,
    sources: BTreeSet<(Good, Id)>,
}
impl BuildTrace {
    pub(in crate::meadow) fn valid(&self) -> bool {
        self.serial > 0
            && !self.sources.is_empty()
            && self.sources.iter().all(|(_, site)| *site < SIZE)
            && !self.makers.contains(&0)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LotStock {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::meadow) trace: Option<Box<BuildTrace>>,
    #[serde(default)]
    price: i64,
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
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    enquiries: VecDeque<orders::Enquiry>,
    waiting: BTreeSet<Id>,
    credit: BTreeMap<Id, (Id, i64, u64)>,
    supplier_events: VecDeque<SupplierEvent>,
    batches: BTreeMap<Id, Batch>,
    pub written_off: u64,
    trading_day: u64,
    transport: BTreeMap<u64, porter::Booking>,
    hauls: BTreeMap<u64, u64>,
    receipts: BTreeMap<Id, VecDeque<Receipt>>,
    picked: BTreeSet<u64>,
    pub(in crate::meadow) tended: BTreeMap<Id, u16>,
    pub auctions: u64,
    pub refunded: u64,
    pub output: u64,
    pub supplied: u64,
    pub shared_meals: u64,
    training: BTreeMap<u64, u8>,
    pub lessons: BTreeMap<Id, (u64, u64)>,
    pub finished: BTreeMap<Id, Good>,
    orders: BTreeMap<Id, u32>,
    pub tailoring: BTreeMap<u64, Id>,
    mended: BTreeMap<Id, u64>,
    pub herds: BTreeMap<Id, Vec<Animal>>,
    pub deaths: u64,
    tags: u64,
    region: u16,
    pub soil: BTreeMap<Id, Soil>,
    pub farms: BTreeMap<Id, Holding>,
    pub sales: u64,
    sheds: BTreeSet<Id>,
    patches: BTreeMap<Id, BTreeMap<Good, Patch>>,
    next: u64,
    pub lots: BTreeMap<u64, LotStock>,
    pub consumed: u64,
    /// Construction units embedded in paid expansions, and rubble left on site.
    embedded: BTreeMap<Id, u32>,
    rubble: BTreeMap<Id, u32>,
    pub debris: u64,
    pub reused: u64,
    pub lost: u64,
    pub exposure_losses: u64,
    pub storage_losses: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct SupplierEvent {
    day: u64,
    buyer: Id,
    seller: Id,
    paid: i64,
    remaining: i64,
    purchase: Option<(Good, u16)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Receipt {
    day: u64,
    from: Id,
    units: u16,
    good: Good,
    paid: i64,
    courier: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Batch {
    output: Good,
    day: u64,
    inputs: Vec<(Good, Id, u16)>,
}
impl Production {
    pub(in crate::meadow) fn body_lot(
        &self,
        site: Id,
        good: Good,
    ) -> Option<(Id, Option<Box<BuildTrace>>)> {
        let lot = self.lots.values().find(|l| {
            l.place == site && l.good == good && l.reserved.is_none() && l.carrier.is_none()
        })?;
        Some((lot.origin, lot.trace.clone()))
    }
    /// Visit free stock once for the whole directory. Match the rules in available().
    pub fn available_lots(&self) -> impl Iterator<Item = &LotStock> {
        self.lots
            .values()
            .filter(|l| l.reserved.is_none() && l.carrier.is_none())
    }
    /// Direct sellers and received shipments, excluding a repaid loan by itself.
    pub fn supplier_sites(&self, site: Id) -> impl Iterator<Item = Id> + '_ {
        self.receipts
            .get(&site)
            .into_iter()
            .flatten()
            .map(|r| r.from)
            .chain(
                self.supplier_events.iter().filter_map(move |e| {
                    (e.buyer == site && e.purchase.is_some()).then_some(e.seller)
                }),
            )
    }
    pub fn waiting_for_materials(&self, site: Id) -> bool {
        self.waiting.contains(&site)
    }
    pub fn latest_output(&self, site: Id) -> Option<Good> {
        self.batches.get(&site).map(|b| b.output)
    }
    pub fn latest_batch(&self, site: Id) -> Option<String> {
        let batch = self.batches.get(&site)?;
        let sources = batch
            .inputs
            .iter()
            .map(|(g, origin, n)| format!("{n} {g:?} #{origin}"))
            .collect::<Vec<_>>();
        Some(format!(
            "D{} {:?} / {}",
            batch.day,
            batch.output,
            sources.join(", ")
        ))
    }
    /// Physical occupancy excludes freight already loaded, even before
    /// ownership changes at delivery. Reservations still occupy space.
    pub(crate) fn floor_stock(&self, site: Id) -> [u32; 4] {
        let mut counts = [0u32; 4];
        for lot in self
            .lots
            .values()
            .filter(|l| l.place == site && l.carrier.is_none())
        {
            let n = u32::from(lot.units);
            let role = usize::from(lot.origin == site);
            counts[role] = counts[role].saturating_add(n);
            if lot.reserved.is_some() {
                counts[2] = counts[2].saturating_add(n);
            }
            if lot.owner != site {
                counts[3] = counts[3].saturating_add(n);
            }
        }
        counts
    }
    pub fn available(&self, at: Id, g: Good) -> u32 {
        self.lots
            .values()
            .filter(|l| l.place == at && l.good == g && l.reserved.is_none() && l.carrier.is_none())
            .map(|l| u32::from(l.units))
            .sum()
    }
    pub(in crate::meadow) fn deposit(&mut self, at: Id, g: Good, n: u16, day: u64) -> u64 {
        assert!(n > 0);
        self.next += 1;
        self.output += u64::from(n);
        self.lots.insert(
            self.next,
            LotStock {
                price: 0,
                trace: None,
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
        let mut tags = BTreeSet::new();
        self.balanced()
            && self.valid_bookings()
            && self.valid_enquiries(c.day())
            && self
                .embedded
                .iter()
                .all(|(id, n)| c.world.plots.contains_key(id) && *n > 0)
            && self.rubble.iter().all(|(id, n)| *id < SIZE && *n > 0)
            && self.batches.iter().all(|(site, b)| {
                c.world.plots.contains_key(site)
                    && b.day <= c.day()
                    && !b.inputs.is_empty()
                    && b.inputs.len() <= 64
                    && b.inputs
                        .iter()
                        .all(|(_, source, n)| *source < SIZE && *n > 0)
            })
            && self.tags < (1 << 48)
            && self.tended.values().all(|&n| n <= 720)
            && self
                .hauls
                .iter()
                .all(|(&id, key)| self.lots.get(key).is_some_and(|l| l.carrier == Some(id)))
            && self
                .picked
                .iter()
                .all(|key| self.lots.get(key).is_some_and(|l| l.carrier.is_some()))
            && self.credit.iter().all(|(&id, &(seller, due, _))| {
                id != seller
                    && due > 0
                    && due <= finance::LIMIT
                    && c.world.plots.contains_key(&id)
                    && c.world.plots.contains_key(&seller)
            })
            && self.supplier_events.len() <= 256
            && self.supplier_events.iter().all(|e| {
                e.day <= c.day()
                    && e.buyer < SIZE
                    && e.seller < SIZE
                    && e.buyer != e.seller
                    && (1..=finance::LIMIT).contains(&e.paid)
                    && (0..=finance::LIMIT).contains(&e.remaining)
                    && e.purchase.is_none_or(|(_, n)| n > 0)
            })
            && self.receipts.values().all(|v| {
                v.len() <= 8
                    && v.iter()
                        .all(|r| r.day <= c.day() && r.from < SIZE && r.units > 0 && r.paid > 0)
            })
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
                        a.serial != 0
                            && tags.insert(a.serial)
                            && a.origin < SIZE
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
                    && l.trace
                        .as_ref()
                        .is_none_or(|t| t.serial == key && t.valid())
                    && l.day <= c.day()
                    && l.origin < SIZE
                    && (c.world.plots.contains_key(&l.place) || self.picked.contains(&key))
                    && l.carrier.is_none_or(|id| self.hauls.get(&id) == Some(&key))
                    && c.world.plots.contains_key(&l.owner)
                    && (l.carrier.is_some() == (l.place != l.owner))
                    && !(l.carrier.is_some() && l.reserved.is_some())
            })
    }
    pub(super) fn retain(&mut self, sites: &BTreeMap<Id, Use>) {
        self.batches.retain(|site, _| sites.contains_key(site));
        self.herds.retain(|id, v| {
            if sites.get(id) == Some(&Farms) {
                true
            } else {
                self.deaths += v.len() as u64;
                false
            }
        });
        self.tailoring
            .retain(|_, client| sites.get(client) == Some(&Homes));
        self.orders.retain(|id, _| sites.get(id) == Some(&Homes));
        self.mended.retain(|id, _| sites.get(id) == Some(&Homes));
        self.credit.retain(|buyer, (seller, amount, _)| {
            if sites.contains_key(buyer) && sites.contains_key(seller) {
                true
            } else {
                self.written_off = self.written_off.saturating_add(*amount as u64);
                false
            }
        });
        self.receipts.retain(|site, _| sites.contains_key(site));
        self.waiting.retain(|id| sites.contains_key(id));
        self.embedded.retain(|&id, n| {
            if sites.contains_key(&id) {
                return true;
            }
            let salvage = *n / 2;
            if salvage > 0 {
                let avail = self.rubble.entry(id).or_default();
                *avail = avail.saturating_add(salvage);
            }
            self.debris = self.debris.saturating_add(u64::from(*n - salvage));
            false
        });
        self.finished.retain(|id, _| sites.contains_key(id));
        self.soil.retain(|id, _| sites.get(id) == Some(&Farms));
        self.tended.retain(|id, _| sites.get(id) == Some(&Farms));
        self.farms.retain(|id, _| sites.get(id) == Some(&Farms));
        self.sheds.retain(|id| sites.contains_key(id));
        self.lots.retain(|key, l| {
            if sites.contains_key(&l.owner)
                && (sites.contains_key(&l.place) || self.picked.contains(key))
            {
                true
            } else {
                self.lost += u64::from(l.units);
                false
            }
        });
        self.clean_hauls();
    }
}
impl City {
    /// Same transfer on both sides of a sale. Payment dates can differ
    /// from delivery and from later instalments on supplier credit.
    pub fn supplier_history(&self, id: Id) -> Vec<String> {
        let requests = self.world.economy.production.enquiry_lines(id);
        requests
            .into_iter()
            .chain(
                self.world
                    .economy
                    .production
                    .supplier_events
                    .iter()
                    .filter_map(|event| {
                        let (verb, other) = if id == event.buyer {
                            ("paid", event.seller)
                        } else if id == event.seller {
                            ("from", event.buyer)
                        } else {
                            return None;
                        };
                        let item = event.purchase.map_or_else(
                            || "Debt".to_string(),
                            |(good, n)| format!("{n} {good:?}"),
                        );
                        let balance = if event.remaining == 0 {
                            String::new()
                        } else {
                            format!(" / {} due", event.remaining)
                        };
                        Some(format!(
                            "D{} {item} / {} {verb} #{other}{balance}",
                            event.day, event.paid
                        ))
                    }),
            )
            .take(8)
            .collect()
    }
    pub fn production_summary(&self, id: Id) -> String {
        let p = &self.world.economy.production;
        if (self.world.ticks / 12).is_multiple_of(3) {
            match self.world.lots.get(&id).map(|l| l.kind) {
                Some(School) => {
                    return format!(
                        "Classroom / {} books / {} paper",
                        p.available(id, Book),
                        p.available(id, Paper)
                    )
                }
                Some(Clinic) => {
                    return format!(
                        "Clinic / {} candles / {} pots",
                        p.available(id, Candle),
                        p.available(id, Pot)
                    )
                }
                _ => {}
            }
        }
        if let Some(n) = p
            .embedded
            .get(&id)
            .filter(|_| (self.world.ticks / 12) % 5 == 4)
        {
            return format!("{} structural units / {} recoverable", n, n / 2);
        }
        if p.waiting.contains(&id) {
            return "Builder needs boards, clay or stone".into();
        }
        if (self.world.ticks / 12) % 3 == 1 {
            let history = self.supplier_history(id);
            if !history.is_empty() {
                return history[(self.world.ticks / 36) as usize % history.len()].clone();
            }
        }
        if let Some(&(seller, due, date)) = p.credit.get(&id) {
            return format!("Owes {} to lot {} · due D{}", due, seller, date);
        }
        if let Some((&who, _)) = p
            .hauls
            .iter()
            .find(|(_, key)| p.lots.get(key).is_some_and(|l| l.owner == id))
        {
            if let Some(line) = p.order_line(who) {
                return line;
            }
        }
        if let Some(v) = p.receipts.get(&id).filter(|v| !v.is_empty()) {
            let slot = self.world.ticks as usize / 10 % (v.len() + 1);
            if let Some(r) = v.get(slot) {
                return format!(
                    "D{} +{} {:?} from {} · {} crowns",
                    r.day, r.units, r.good, r.from, r.paid
                );
            }
        }
        if let Some(&(mentor, student)) = p.lessons.get(&id) {
            return format!(
                "{} teaching {} · {} / 8",
                mentor,
                student,
                p.training.get(&student).copied().unwrap_or_default()
            );
        }
        if (self.world.ticks / 12) % 3 == 2 {
            if let Some(line) = p.latest_batch(id) {
                return line;
            }
        }
        if let Some(g) = p.finished.get(&id) {
            return format!("Last made {:?} · {} free", g, p.available(id, *g));
        }
        if let Some(n) = p.orders.get(&id) {
            return format!("Home tailor · {} orders", n);
        }
        if let Some(f) = p.farms.get(&id) {
            if self.world.finance.leases.contains_key(&id)
                && (self.world.ticks / 12).is_multiple_of(3)
            {
                return format!(
                    "Tenant / {} fields / {} pasture / {} barn",
                    f.fields, f.pasture, f.barn
                );
            }
            if (self.world.ticks / 12) % 3 == 2 {
                if let Some(a) = p
                    .herds
                    .get(&id)
                    .and_then(|animals| animals.iter().find(|a| a.species == Species::Horse))
                {
                    return format!(
                        "{} horse / {} days / {} health / {} of 60",
                        a.temperament(),
                        a.age,
                        a.health,
                        a.training
                    );
                }
            }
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
        if limit == 0 || n == 0 {
            return None;
        }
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
        self.region = c.district_number();
        self.lessons.clear();
        self.training.retain(|id, _| e.residents.contains_key(id));

        self.trading_day = day;
        self.collect(&mut c.world.finance);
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
                        + 16 * u32::from(self.sheds.contains(&id))
                        + self
                            .farms
                            .get(&id)
                            .map_or(0, |f| u32::from(f.pasture.min(f.barn * 8)) * 100),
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
                && (c.world.settlement_source.is_none()
                    || (c.can_work(id, r.ancestry)
                        && !c.recovering(id)
                        && !self.hauls.contains_key(&id)))
            {
                crews.entry(job).or_default().push(id);
            }
        }
        // Missing couriers cannot deliver. Reassign uncollected paid goods
        // to an available worker at the receiving firm, or leave the order waiting.
        self.lots.retain(|k, l| {
            if self.picked.contains(k) && l.carrier.is_some_and(|id| !e.residents.contains_key(&id))
            {
                self.lost += u64::from(l.units);
                false
            } else {
                true
            }
        });
        self.clean_hauls();
        for (&key, l) in &mut self.lots {
            let Some(who) = l.carrier else { continue };
            if e.residents.contains_key(&who) {
                continue;
            }
            if let Some(&replacement) = crews
                .get(&l.owner)
                .into_iter()
                .flatten()
                .find(|id| !self.hauls.contains_key(*id))
            {
                self.hauls.remove(&who);
                self.hauls.insert(replacement, key);
                l.carrier = Some(replacement);
            }
        }
        self.shop_day(c, &crews, e, &capacity);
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
            if matches!(kind, School | Clinic) {
                let supplies = if kind == School {
                    [Book, Paper]
                } else {
                    [Candle, Pot]
                };
                // Only a staffed site uses delivered stock, never goods still in transit.
                if day.is_multiple_of(7) {
                    self.use_units(site, supplies[1], 1);
                }
                if day.is_multiple_of(90) {
                    self.use_units(site, supplies[0], 1);
                }
                self.order(
                    c,
                    site,
                    people[0],
                    &supplies,
                    capacity[&site].saturating_sub(self.occupied(site)),
                );
            }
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
                (
                    Timber,
                    c.world
                        .camp
                        .as_ref()
                        .map_or(s.timber, |camp| camp.standing_wood(site, s.timber)),
                )
            };
            // Without a working axe a crew can only pick up loose windfall.
            let load = if g == Timber && self.available(site, Axe) == 0 {
                1
            } else {
                hands
            };
            if self.available(site, g) < 12 {
                self.harvest(site, g, u16::from(limit), day, load);
            }

            if g == Timber {
                if self.available(site, Timber) < 2 {
                    if let Some((source, max)) = c
                        .property(site)
                        .into_iter()
                        .filter(|&i| i != site)
                        .filter_map(|i| {
                            let s = survey::scout(c, site, i, day as u32)?;
                            let max = c
                                .world
                                .camp
                                .as_ref()
                                .map_or(s.timber, |camp| camp.standing_wood(i, s.timber));
                            // Rank by remaining yield, so a depleted stand cannot starve a second plot.
                            let mut remaining =
                                self.patches.get(&i).and_then(|r| r.get(&Timber)).cloned();
                            let supply = remaining.as_mut().map_or(u16::from(max), |p| {
                                p.gather(day, u16::from(max), 20, u16::MAX)
                            });
                            (supply > 0).then_some((i, max))
                        })
                        .max_by_key(|&(_, n)| n)
                        .filter(|&(_, n)| n > 0)
                    {
                        if let Some(key) = self.harvest(source, Timber, u16::from(max), day, load) {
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
                        Axle,
                        Nail,
                        Clay,
                        Wool,
                        Flax,
                        Hide,
                        Tallow,
                        Grain,
                        Fruit,
                        Timber,
                    ],
                    capacity[&site].saturating_sub(self.occupied(site)),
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
                    .and_modify(|f| f.expand(area))
                    .or_insert_with(|| Holding::new(area, grazing));
            }
            if kind == Farms {
                if let std::collections::btree_map::Entry::Vacant(ent) = self.soil.entry(site) {
                    ent.insert(Soil {
                        fertility: u16::from(s.soil),
                        ..Default::default()
                    });
                    let reserved = e
                        .deliveries
                        .get(&site)
                        .filter(|d| !d.picked)
                        .map_or(0, |d| d.cargo);
                    if let Some(n) = e.stock.get_mut(&site).filter(|n| **n > reserved + 12) {
                        *n -= 1;
                        e.consumed += 1;
                        self.deposit(site, Seed, 1, day);
                    }
                }
                if c.world.finance.leases.contains_key(&site)
                    && (day - 1).is_multiple_of(seasons::YEAR)
                {
                    self.tenant_rotation(site);
                }
                // Set aside one real portion of planting stock per staffed day.
                if c.world.works.is_some()
                    && (day - 1) % seasons::YEAR < 90
                    && self.soil[&site].planted < self.farms[&site].fields
                    && self.available(site, Seed) == 0
                {
                    if let Some(camp) = c.world.camp.as_mut().filter(|camp| camp.stores.seed > 0) {
                        camp.stores.seed -= 1;
                        self.deposit(site, Seed, 1, day);
                    } else if self.use_units(site, Fruit, 1) {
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
                let mut watered = s.water > 0;
                if c.world.works.is_some() && self.herds.get(&site).is_some_and(|h| !h.is_empty()) {
                    if let Some(camp) = c.world.camp.as_mut() {
                        self.move_hay(site, day, camp);
                    }
                    if !watered || c.weather() == "Drought" {
                        watered = self.use_units(site, Water, 1);
                    }
                }
                self.husbandry(site, day, watered, hands);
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
            }
            if kind == Farms {
                self.preserve(site, day, matches!(c.weather(), "Heavy rain" | "Storm"));
                if c.world.works.is_some() {
                    self.hand_mill(site, day);
                }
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
                if !self.lessons.contains_key(&site) {
                    let previous = self.next;
                    self.commission(site, day, grade);
                    for lot in self.lots.range_mut(previous + 1..).map(|(_, l)| l) {
                        if let Some(trace) = &mut lot.trace {
                            trace.makers.extend(people.iter().copied());
                        }
                    }
                }
                if e.spares < 12
                    && self.pack_repair(site, c.world.settlement_source.is_some(), e.spares == 0)
                {
                    e.spares += 1;
                    self.supplied += 1;
                }
            }
            if kind == Farms
                && s.soil > 20
                && (day - 1) % seasons::YEAR < 270
                && (self.farms[&site].garden > 0
                    || self.farms[&site].fields > self.soil[&site].planted)
                && (c.weather() != "Drought" || self.use_units(site, Water, 1))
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

#[test]
fn staffed_town_produces_and_reloads() {
    let mut c = super::tests::town();
    for _ in 0..850 {
        c.step();
    }
    assert!(!c.world.economy.production.farms.is_empty());
    for (&id, holding) in &c.world.economy.production.farms {
        let places = c.building_places(id);
        assert!(places.contains(&("Pasture tiles", u32::from(holding.pasture))));
        let stock = &c.world.economy.production;
        let [a, b, r, o] = stock.floor_stock(id);
        assert!(r <= a + b && o <= a + b);
    }
    assert!(c
        .world
        .economy
        .production
        .lots
        .values()
        .any(|l| l.good == Flax));
    let save = serde_json::to_string(&c.world.economy).unwrap();
    assert_eq!(c.world.economy, serde_json::from_str(&save).unwrap());
    assert!(c.validate_economy());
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
fn purchased_load_survives_seller_demolition() {
    let mut p = Production::default();
    let key = p.deposit(2, Wagon, 1, 1);
    let l = p.lots.get_mut(&key).unwrap();
    l.owner = 4;
    l.carrier = Some(7);
    p.hauls.insert(7, key);
    let mut waiting = p.clone();
    waiting.retain(&BTreeMap::from([(4, Commerce)]));
    assert_eq!(waiting.lost, 1);
    assert!(waiting.hauls.is_empty());
    p.picked.insert(key);
    p.retain(&BTreeMap::from([(4, Commerce)]));
    assert_eq!(p.available(4, Wagon), 0);
    assert!(p.carrying(7));
    assert_eq!(p.lots[&key].origin, 2);
    p.retain(&BTreeMap::new());
    assert_eq!(p.lost, 1);
    assert!(p.balanced());
}

#[test]
fn protected_and_exhausted_patches_cannot_supply_orders() {
    let mut p = Production::default();
    assert!(p.harvest(1, Timber, 3, 1, 1).is_some());
    assert!(p.harvest(1, Timber, 0, 2, 2).is_none());
    assert!(p.harvest(2, Ore, 1, 1, 1).is_some());
    let mut p: Production = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert!(p.harvest(2, Ore, 10, 400, 1).is_none());
    assert_eq!(p.available(1, Timber), 1);
    assert!(p.balanced());
}

impl Production {
    pub(in crate::meadow) fn build_with(
        &mut self,
        at: Id,
        day: u64,
        need: u16,
        ground: &[(Id, u16, u16)],
    ) -> bool {
        let mut trial = self.clone();
        let mut left = need;
        // Salvage stays on the demolished plot. Trial state is committed only after the full order fits.
        for &(cell, _, _) in ground {
            if let Some(n) = trial.rubble.get_mut(&cell) {
                let units = (*n).min(u32::from(left));
                left -= units as u16;
                *n -= units;
                trial.reused = trial.reused.saturating_add(u64::from(units));
                if *n == 0 {
                    trial.rubble.remove(&cell);
                }
            }
        }
        for g in [RoofTile, Boards, Good::Stone, Clay] {
            let units = trial.available(at, g).min(u32::from(left)) as u16;
            if units > 0 && trial.take_goods(at, g, units) {
                left -= units;
            }
        }
        // The paid crew can work the actual foundation for clay or stone.
        for &(cell, stone, clay) in ground {
            for (good, max) in [(Good::Stone, stone), (Clay, clay)] {
                if left == 0 {
                    break;
                }
                if let Some(key) = trial.harvest(cell, good, max, day, left) {
                    let n = trial.lots.remove(&key).unwrap().units;
                    trial.consumed += u64::from(n);
                    left -= n;
                }
            }
            if left == 0 {
                break;
            }
        }
        if left > 0 {
            self.waiting.insert(at);
            return false;
        }
        trial.waiting.remove(&at);
        if need > 0 {
            let stored = trial.embedded.entry(at).or_default();
            *stored = stored.saturating_add(u32::from(need));
        }
        *self = trial;
        true
    }
    pub(in crate::meadow) fn relocate(&mut self, old: Id, new: Id) {
        fn move_entry<T>(m: &mut BTreeMap<Id, T>, old: Id, new: Id) {
            if let Some(v) = m.remove(&old) {
                m.insert(new, v);
            }
        }
        for l in self.lots.values_mut() {
            if l.owner == old {
                l.owner = new;
            }
            if l.place == old {
                l.place = new;
            }
        }
        for (seller, _, _) in self.credit.values_mut() {
            if *seller == old {
                *seller = new;
            }
        }
        move_entry(&mut self.credit, old, new);
        move_entry(&mut self.herds, old, new);
        move_entry(&mut self.embedded, old, new);
        move_entry(&mut self.batches, old, new);
        move_entry(&mut self.farms, old, new);
        move_entry(&mut self.receipts, old, new);
        move_entry(&mut self.finished, old, new);
        move_entry(&mut self.lessons, old, new);
        self.tended.remove(&old);
    }
}
#[test]
fn exhausted_ground_waits_for_delivered_materials() {
    let mut p = Production::default();
    assert!(p.build_with(1, 1, 2, &[(1, 1, 1)]));
    assert!(!p.build_with(1, 2, 1, &[(1, 1, 1)]));
    p.deposit(1, Boards, 2, 2);
    assert!(p.build_with(1, 3, 1, &[(1, 1, 1)]));
    p.relocate(1, 2);
    assert_eq!(p.available(2, Boards), 1);
    assert_eq!(p.lots.values().next().unwrap().origin, 1);
    assert!(p.balanced());
}

#[test]
fn demolition_salvage_stays_on_site_and_is_reused_once() {
    let mut p = Production::default();
    p.deposit(5, RoofTile, 5, 1);
    assert!(p.build_with(5, 1, 5, &[]));
    p.retain(&BTreeMap::new());
    assert_eq!((p.rubble[&5], p.debris), (2, 3));
    assert!(!p.build_with(4, 2, 2, &[(4, 0, 0)]));
    assert!(!p.build_with(5, 2, 3, &[(5, 0, 0)]));
    assert_eq!(p.reused, 0);
    assert!(p.build_with(5, 2, 2, &[(5, 0, 0)]));
    assert_eq!(p.reused, 2);
    assert!(!p.build_with(5, 3, 1, &[(5, 0, 0)]));
    assert!(p.balanced());
}

impl Production {
    /// A roadside axle replacement includes a packed fitting kit. Reserve the
    /// last pair of axles for a chassis unless the repair depot is empty.
    fn pack_repair(&mut self, site: Id, paced: bool, urgent: bool) -> bool {
        if !paced {
            return self.take_goods(site, Kit, 1);
        }
        if self.available(site, Kit) == 0
            || self.available(site, Axle) <= if urgent { 0 } else { 2 }
        {
            return false;
        }
        // Both counts above exclude freight and reserved batches.
        self.take_goods(site, Kit, 1) && self.take_goods(site, Axle, 1)
    }
}
#[test]
fn phase400_stock_a_roadside_axle() {
    let mut p = Production::default();
    p.deposit(10, Kit, 1, 1);
    assert!(!p.pack_repair(10, true, true));
    let key = p.deposit(10, Axle, 1, 1);
    assert!(p.reserve(key, 5));
    assert!(!p.pack_repair(10, true, true));
    assert_eq!(p.available(10, Kit), 1);
    assert!(p.cancel(key, 5));
    assert!(!p.pack_repair(10, true, false));
    assert!(p.pack_repair(10, true, true));
    assert_eq!(p.available(10, Axle) + p.available(10, Kit), 0);
    assert!(p.balanced());
}
