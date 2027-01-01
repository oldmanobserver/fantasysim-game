//! Daily textile batches. One unit at each stage represents one family order.
//! Transfers settle on connected freight networks, independently of food carts.
use super::*;
#[path = "cloth_trade.rs"]
mod exchange;
use std::collections::BTreeSet;
const LIMIT: u32 = 12;
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Textiles {
    exchange: exchange::Exchange,
    pub(super) stock: BTreeMap<Id, u32>,
    #[serde(default)]
    pub(super) realm_out: u64,
    #[serde(default)]
    realm_in: u64,
    made: [u64; 3],
    pub(super) worn: BTreeMap<Id, u64>,
    #[serde(default)]
    coats: BTreeMap<u64, Coat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    wardrobe: Vec<Coat>,
    #[serde(default)]
    issued: BTreeMap<Id, u64>,
    served: u64,
    lost: u64,
    last: [Option<(Id, Id)>; 3],
}
impl Textiles {
    pub(super) fn cleanup(&mut self, sites: &BTreeMap<Id, Use>) {
        self.stock.retain(|id, n| {
            if matches!(sites.get(id), Some(Farms | Industry | Commerce)) {
                true
            } else {
                self.lost += u64::from(*n);
                false
            }
        });
        self.wardrobe
            .retain(|coat| sites.get(&coat.home) == Some(&Homes));
        self.worn.retain(|h, _| sites.get(h) == Some(&Homes));
    }
    pub(super) fn clothed(&self, h: Id, tick: u64) -> bool {
        self.worn
            .get(&h)
            .is_some_and(|t| tick.saturating_sub(*t) < 720 * 14)
    }
    // A single workshop garment is distinct from a textile family order.
    pub(super) fn fit_piece(&mut self, home: Id, tick: u64, who: u64, child: bool, roots: u8) {
        self.coats.insert(
            who,
            Coat {
                cut: 0,
                home,
                issued: tick,
                through: tick,
                child,
                roots,
                first: who,
            },
        );
    }
    pub(super) fn close_fitting(&mut self, home: Id, tick: u64) {
        self.worn.insert(home, tick);
        self.issued.insert(home, tick);
    }
    fn level(&self, id: Id) -> u32 {
        self.stock.get(&id).copied().unwrap_or_default()
    }
}
impl City {
    pub(super) fn textile_day(&mut self) {
        let mut t = std::mem::take(&mut self.world.textiles);
        let tick = self.world.ticks;
        let jobs: BTreeSet<_> = self
            .world
            .economy
            .residents
            .values()
            .filter_map(|r| r.job)
            .collect();
        let mut queues = BTreeMap::<(Id, usize), VecDeque<Id>>::new();
        let mut plants = Vec::new();
        for &id in &jobs {
            let stage = match self.world.lots[&id].kind {
                Farms => 0,
                Industry if !self.extraction(id) => 1,
                Commerce => 2,
                _ => continue,
            };
            let Some(net) = self.freight_district(id) else {
                continue;
            };
            if stage == 2 {
                if let Some(row) = self.world.zoning.imports.get_mut(&id) {
                    let n = u32::from(row[3]).min(LIMIT - t.level(id));
                    if n > 0 {
                        row[3] -= n as u16;
                        *t.stock.entry(id).or_default() += n;
                        t.realm_in += u64::from(n);
                    }
                }
            }
            plants.push((id, stage, net));
            if t.level(id) > 0 {
                queues.entry((net, stage)).or_default().push_back(id);
            }
        }
        // Work downstream first. Fresh output cannot be processed twice today.
        plants.sort_by_key(|&(_, stage, _)| std::cmp::Reverse(stage));
        for (id, stage, net) in plants {
            if t.level(id) >= LIMIT {
                continue;
            }
            if stage == 0
                && !self
                    .world
                    .economy
                    .production
                    .take_goods(id, economy::production::Good::Flax, 1)
                && !self
                    .world
                    .economy
                    .production
                    .take_goods(id, economy::production::Good::Wool, 1)
            {
                continue;
            }
            if stage != 0 {
                let Some(src) = queues
                    .get_mut(&(net, stage - 1))
                    .and_then(VecDeque::pop_front)
                else {
                    if stage == 1 && self.buy_flax(&mut t.exchange, id, net) {
                        *t.stock.entry(id).or_default() += 1;
                        t.made[1] += 1;
                    }
                    continue;
                };
                *t.stock.get_mut(&src).unwrap() -= 1;
                if t.level(src) > 0 {
                    queues.get_mut(&(net, stage - 1)).unwrap().push_back(src);
                }
                t.last[stage - 1] = Some((src, id));
            }
            *t.stock.entry(id).or_default() += 1;
            t.made[stage] += 1;
        }
        let mut shops = BTreeMap::<Id, Vec<Id>>::new();
        for id in jobs {
            if self.world.lots[&id].kind == Commerce && t.level(id) > 0 {
                if let Some(d) = self.district(id) {
                    shops.entry(d).or_default().push(id);
                }
            }
        }
        // Oldest unfilled household order first.
        let mut due: Vec<_> = self
            .world
            .plots
            .keys()
            .copied()
            .filter(|h| {
                self.world.lots[h].kind == Homes
                    && self.world.lots[h].built()
                    && !t.clothed(*h, tick)
            })
            .collect();
        due.sort_by_key(|h| t.worn.get(h).copied());
        for h in due {
            let Some(list) = self.district(h).and_then(|d| shops.get_mut(&d)) else {
                continue;
            };
            let Some(&id) = list.last() else { continue };
            let f = &mut self.world.finance;
            let Some(shop) = f
                .firms
                .get_mut(&id)
                .filter(|a| a.cash <= finance::LIMIT - 4)
            else {
                continue;
            };
            let Some(customer) = f.households.get_mut(&h).filter(|a| a.cash >= 4) else {
                continue;
            };
            customer.cash -= 4;
            shop.cash += 4;
            shop.sales += 4;
            *t.stock.get_mut(&id).unwrap() -= 1;
            if t.level(id) == 0 {
                list.pop();
            }
            t.served += 1;
            t.worn.insert(h, tick);
            t.last[2] = Some((id, h));
        }
        self.sell_coats(&mut t);
        self.fit_coats(&mut t);
        self.world.textiles = t;
    }
    pub(super) fn valid_textiles(&self) -> bool {
        let t = &self.world.textiles;
        let stock: u128 = t.stock.values().map(|n| u128::from(*n)).sum();
        let mut identities = BTreeSet::new();
        t.coats
            .iter()
            .map(|(&id, c)| (id, c))
            .chain(t.wardrobe.iter().map(|c| (c.first, c)))
            .all(|(who, c)| {
                identities.insert((c.first, c.issued))
                    && who > 0
                    && c.first > 0
                    && c.issued <= c.through
                    && c.through <= self.world.ticks
                    && c.home < SIZE
                    && c.roots != 0
                    && (c.cut == 0 || (50..=100).contains(&c.cut))
            })
            && t.issued
                .iter()
                .all(|(&h, &tick)| h < SIZE && tick <= self.world.ticks)
            && t.exchange.valid(self.world.ticks)
            && u128::from(t.realm_in) + u128::from(t.made[0]) + u128::from(t.exchange.bought)
                == stock
                    + u128::from(t.realm_out)
                    + u128::from(t.served)
                    + u128::from(t.lost)
                    + u128::from(t.exchange.sold)
            && t.made[0] <= self.world.ticks.saturating_mul(u64::from(SIZE))
            && t.made[0].saturating_add(t.exchange.bought) >= t.made[1]
            && t.made[1] >= t.made[2]
            && u128::from(t.made[2]) + u128::from(t.realm_in)
                >= u128::from(t.served) + u128::from(t.exchange.sold) + u128::from(t.realm_out)
            && t.stock.iter().all(|(i, n)| {
                *n <= LIMIT
                    && self
                        .world
                        .lots
                        .get(i)
                        .is_some_and(|l| l.built() && matches!(l.kind, Farms | Industry | Commerce))
            })
            && t.worn.iter().all(|(i, d)| {
                *d <= self.world.ticks
                    && self
                        .world
                        .lots
                        .get(i)
                        .is_some_and(|l| l.built() && l.kind == Homes)
            })
            && t.last.iter().flatten().all(|&(s, d)| s < SIZE && d < SIZE)
    }
    pub fn stockpile_at_limit(&self) -> Option<Id> {
        self.world
            .textiles
            .stock
            .iter()
            .find_map(|(&id, &n)| (n >= LIMIT).then_some(id))
    }
    pub fn textile_lines(&self, selected: Option<Id>) -> Vec<String> {
        let t = &self.world.textiles;
        let mut levels = [0; 3];
        for (&i, &n) in &t.stock {
            levels[match self.world.lots[&i].kind {
                Farms => 0,
                Industry => 1,
                _ => 2,
            }] += n;
        }
        let mut lines = vec![
            "Farm > workshop > market".into(),
            "Live midnight   Stock / made".into(),
        ];
        for (i, label) in ["Flax", "Cloth", "Coats"].iter().enumerate() {
            lines.push(format!("{label}   {} / {}", levels[i], t.made[i]));
            if let Some((from, to)) = t.last[i] {
                lines.push(format!("Last   {from} to {to}"));
            }
        }
        lines.push(format!("Family orders filled   {}", t.served));
        lines.push("Fitted coats last 14 days".into());
        if let Some(id) = selected
            .filter(|&id| id < SIZE)
            .map(|id| self.root(id))
            .filter(|id| self.world.plots.contains_key(id))
        {
            let k = self.world.lots[&id].kind;
            lines.push(format!("Site {id}   Stock {}", t.level(id)));
            let required = match k {
                Industry => Some(Farms),
                Commerce => Some(Industry),
                _ => None,
            };
            let state = if k == Homes {
                let coats: Vec<_> = self
                    .world
                    .economy
                    .residents
                    .iter()
                    .filter_map(|(&who, r)| {
                        (r.home == id && self.coat_days(who) > 0).then_some(who)
                    })
                    .collect();
                let passed = coats
                    .iter()
                    .filter(|&&who| t.coats[&who].first != who)
                    .count();
                let spare = t.wardrobe.iter().filter(|c| c.home == id).count();
                lines.push(format!(
                    "{} wearing / {} handed on / {spare} stored",
                    coats.len(),
                    passed
                ));
                if t.clothed(id, self.world.ticks) {
                    "Clothed"
                } else {
                    "Waiting for local coats"
                }
            } else if !self.staffed(id) {
                "Needs staff and road access"
            } else if t.level(id) >= LIMIT {
                "Store full / check buyers"
            } else if let Some(input) = required {
                let mut suppliers = self
                    .world
                    .economy
                    .residents
                    .values()
                    .filter_map(|r| r.job)
                    .filter(|i| {
                        self.world.lots[i].kind == input
                            && self.freight_district(*i) == self.freight_district(id)
                    })
                    .peekable();
                if suppliers.peek().is_none() {
                    if input == Farms {
                        "Connect a staffed farm"
                    } else {
                        "Connect a staffed workshop"
                    }
                } else if suppliers.any(|i| t.level(i) > 0) {
                    "Input available"
                } else {
                    "Waiting for input stock"
                }
            } else {
                "Harvesting flax"
            };
            lines.push(state.into());
        } else {
            lines.push("Select a firm to check inputs".into());
        }
        lines
    }
}
#[test]
fn fabric_survives_a_freight_cut() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    while c.day() < 6 {
        c.step();
    }
    assert!(c.world.textiles.served > 0);
    let before = c.world.textiles.made;
    let road = tile(54, 46).unwrap();
    assert!(c.edit(road, road, Erase) > 0);
    let mut other = c.clone();
    other.restore(&c.encode().unwrap()).unwrap();
    for town in [&mut c, &mut other] {
        for _ in 0..1440 {
            town.step();
        }
        assert_eq!(town.world.textiles.made[1], before[1]);
        town.edit(road, road, Road);
        for _ in 0..2160 {
            town.step();
        }
        assert!(town.world.textiles.made[1] > before[1]);
        assert!(
            town.valid_textiles() && !town.world.finance.unlimited && town.world.finance.cash > 0
        );
    }
    assert!(c.world == other.world);
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Coat {
    /// Percentage of adult length when cut. Legacy pieces are measured at first fitting.
    #[serde(default)]
    cut: u8,
    home: Id,
    issued: u64,
    through: u64,
    child: bool,
    roots: u8,
    first: u64,
}
impl City {
    fn coat_length(&self, who: u64) -> u8 {
        (100. * self.life_scale(who)).round() as u8
    }
    // The textile ledger counts one batch per household order. Record its
    // original recipients once, so newborns cannot create additional coats.
    fn fit_coats(&self, t: &mut Textiles) {
        let now = self.world.ticks;
        let residents = &self.world.economy.residents;
        let mut loose = BTreeMap::<(Id, bool, u8), Vec<Coat>>::new();
        for mut coat in std::mem::take(&mut t.wardrobe) {
            // A garment may have moved into storage *before* the tailor
            // arrives. Only adjust for an actual recipient at this address.
            if let Some(&since) = t.worn.get(&coat.home).filter(|&&s| {
                s == coat.through + 3 * 720 && now.saturating_sub(coat.through) < 14 * 720
            }) {
                if let Some((&wearer, _)) = residents.iter().find(|&(&id, r)| {
                    r.home == coat.home
                        && r.ancestry == coat.roots
                        && !t.coats.contains_key(&id)
                        && self.coat_length(id).abs_diff(coat.cut) <= 8
                }) {
                    coat.through = since;
                    coat.cut = self.coat_length(wearer);
                    coat.child = !self.working_age(wearer);
                }
            }
            if now.saturating_sub(coat.through) < 14 * 720 {
                loose
                    .entry((coat.home, coat.child, coat.roots))
                    .or_default()
                    .push(coat);
            }
        }
        let mut fitted = BTreeMap::new();
        for (who, mut coat) in std::mem::take(&mut t.coats) {
            let length = self.coat_length(who);
            if coat.cut == 0 {
                coat.cut = length;
            }
            if let Some(&since) = t.worn.get(&coat.home) {
                // Tailor repairs advance the effective purchase date by three days.
                if since == coat.through + 3 * 720 && now - coat.through < 14 * 720 {
                    coat.through = since;
                    // A tailor can let out a hem during the paid repair, within the seam allowance.
                    if residents.contains_key(&who) && length.abs_diff(coat.cut) <= 8 {
                        coat.cut = length;
                        coat.child = !self.working_age(who);
                    }
                }
            }
            if now.saturating_sub(coat.through) >= 14 * 720 {
                continue;
            }
            if let Some(r) = residents.get(&who) {
                coat.home = r.home;
                if coat.child != self.working_age(who)
                    && coat.roots == r.ancestry
                    && coat.cut.abs_diff(length) <= 4
                {
                    fitted.insert(who, coat);
                    continue;
                }
            }
            loose
                .entry((coat.home, coat.child, coat.roots))
                .or_default()
                .push(coat);
        }
        for (&who, r) in residents {
            let child = !self.working_age(who);
            if t.worn.get(&r.home).is_some_and(|&since| {
                t.issued.get(&r.home) != Some(&since)
                    && t.issued
                        .get(&r.home)
                        .is_none_or(|old| since.saturating_sub(*old) >= 14 * 720)
            }) {
                let since = t.worn[&r.home];
                fitted.insert(
                    who,
                    Coat {
                        cut: self.coat_length(who),
                        home: r.home,
                        issued: since,
                        through: since,
                        child,
                        roots: r.ancestry,
                        first: who,
                    },
                );
            } else if let std::collections::btree_map::Entry::Vacant(slot) = fitted.entry(who) {
                if let Some(coat) = loose
                    .get_mut(&(r.home, child, r.ancestry))
                    .and_then(|pieces| {
                        let i = pieces.iter().position(|coat| {
                            coat.cut == 0 || coat.cut.abs_diff(self.coat_length(who)) <= 4
                        })?;
                        Some(pieces.remove(i))
                    })
                {
                    slot.insert(coat);
                }
            }
        }
        // A garment still in good condition can wait for the next
        // suitably sized relative, even when nobody fits it today.
        t.wardrobe = loose.into_values().flatten().collect();
        t.issued.clone_from(&t.worn);
        t.coats = fitted;
    }
    pub fn coat_history(&self, id: u64) -> String {
        let Some(c) = self.world.textiles.coats.get(&id) else {
            return "No fitted coat".into();
        };
        let origin = if id == c.first { "Fitted" } else { "Inherited" };
        let mended = if c.through > c.issued {
            " / mended"
        } else {
            ""
        };
        format!(
            "{origin} coat{mended} / {}% / {} days left",
            if c.cut == 0 {
                self.coat_length(id)
            } else {
                c.cut
            },
            self.coat_days(id)
        )
    }
    pub fn coat_days(&self, id: u64) -> u64 {
        self.world.textiles.coats.get(&id).map_or(0, |c| {
            (14 * 720u64)
                .saturating_sub(self.world.ticks.saturating_sub(c.through))
                .div_ceil(720)
        })
    }
}
#[test]
fn family_order_survives_repair_and_passes_to_one_heir() {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let (&who, person) = c.world.economy.residents.first_key_value().unwrap();
    let home = person.home;
    let ancestry = person.ancestry;
    let mut t = Textiles::default();
    t.worn.insert(home, c.world.ticks);
    c.fit_coats(&mut t);
    let initial = t.coats.len();
    assert!(initial > 0);
    c.world.ticks += 12 * 720;
    *t.worn.get_mut(&home).unwrap() += 3 * 720;
    c.fit_coats(&mut t);
    assert_eq!(t.coats[&who].through, t.coats[&who].issued + 3 * 720);
    let heir = c.settle(home, 35 * 360);
    c.world.economy.residents.get_mut(&heir).unwrap().ancestry = ancestry;
    c.fit_coats(&mut t);
    assert!(!t.coats.contains_key(&heir));
    c.world.economy.residents.remove(&who);
    let guest = c.world.economy.residents.remove(&heir).unwrap();
    c.fit_coats(&mut t);
    assert!(t.wardrobe.iter().any(|coat| coat.first == who));
    t = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
    c.world.economy.residents.insert(heir, guest);
    c.fit_coats(&mut t);
    assert!(t.wardrobe.is_empty());
    assert_eq!(t.coats.len(), initial);
    assert_eq!(t.coats[&heir].first, who);
    c.world.textiles = t;
    assert_eq!(c.coat_days(heir), 5);
}

#[test]
fn single_workshop_coat_has_one_owner() {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let (&who, r) = c.world.economy.residents.first_key_value().unwrap();
    let mut t = Textiles::default();
    t.fit_piece(r.home, c.world.ticks, who, !c.working_age(who), r.ancestry);
    c.fit_coats(&mut t);
    assert_eq!(t.coats.len(), 1);
    assert_eq!(t.coats[&who].first, who);
    assert!(!t.clothed(r.home, c.world.ticks));
}

#[test]
fn outgrown_coat_requires_paid_adjustment() {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let (&who, r) = c.world.economy.residents.first_key_value().unwrap();
    let home = r.home;
    let mut t = Textiles::default();
    t.worn.insert(home, c.world.ticks);
    c.fit_coats(&mut t);
    let cut = c.coat_length(who);
    t.coats.get_mut(&who).unwrap().cut = cut - 6;
    c.world.ticks += 12 * 720;
    c.fit_coats(&mut t);
    assert!(!t.coats.contains_key(&who));
    assert!(t.wardrobe.iter().any(|piece| piece.first == who));
    *t.worn.get_mut(&home).unwrap() += 3 * 720;
    c.fit_coats(&mut t);
    assert_eq!(t.coats[&who].cut, cut);
}
