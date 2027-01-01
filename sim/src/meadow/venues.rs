//! Civic life above market stalls. Business identity is attached to the plot,
//! never to the current worker. All sites retain their grocery counter.
use super::*;
use sports::{competition::Contest, Sport};

mod founders;
pub(in crate::meadow) mod inventory;
pub mod places;

const TYPES: [&str; 10] = [
    "Market",
    "Pub",
    "Restaurant",
    "Bakery",
    "Inn",
    "Tavern",
    "Tea house",
    "Brewery",
    "Banquet hall",
    "Market",
];
fn style(id: Id) -> usize {
    // Alternate the mix along even-width frontages too.
    let x = id % SIDE;
    let y = id / SIDE;
    usize::from((x + 9 * y + x / 10 + 7) % 10)
}
pub fn kind(id: Id) -> &'static str {
    TYPES[style(id)]
}
/// The same places are reserved during the walk and drawn at the destination.
/// One guest can take the darts line or the storytelling spot.
#[derive(Clone, Copy, Debug)]
pub struct Taproom {
    pub wide: bool,
    pub deep: bool,
}
impl Taproom {
    pub fn indoor_pairs(self) -> usize {
        1 + usize::from(self.deep)
    }
    pub fn patio_pairs(self) -> usize {
        if self.deep {
            1 + usize::from(self.wide)
        } else {
            0
        }
    }
    pub fn stools(self) -> usize {
        2 * usize::from(self.wide)
    }
    pub fn capacity(self) -> usize {
        2 * (self.indoor_pairs() + self.patio_pairs()) + self.stools() + 1
    }
}
impl City {
    pub fn taproom(&self, id: Id) -> Option<Taproom> {
        if !matches!(kind(id), "Pub" | "Tavern") || self.world.lots.get(&id)?.kind != Commerce {
            return None;
        }
        let plot = self.world.plots.get(&id)?;
        Some(Taproom {
            wide: plot.width > 1,
            deep: plot.depth > 1,
        })
    }
    fn social_capacity(&self, id: Id) -> u32 {
        if let Some(t) = self.taproom(id) {
            return t.capacity() as u32;
        }
        // Diners hold a seat through the outward trip. Stalls and tasting
        // counters instead reserve the one clear customer approach.
        self.dining_seats(id).max(1)
    }
}
fn event(id: Id) -> &'static str {
    match style(id) {
        1 => "Darts league",
        2 => "Family supper",
        3 => "Pastry tasting",
        4 => "Travelers' stories",
        5 => "Bard night",
        6 => "Tea ceremony",
        7 => "Harvest fair",
        8 => "Community dance",
        _ => "Night market",
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    visitors: u64,
    returning: u64,
    meals: u64,
    receipts: u64,
    fixtures: u64,
    spectators: u64,
    #[serde(default)]
    peak: u32,
    #[serde(default)]
    gate: i64,
    #[serde(default)]
    gate_day: u64,
    #[serde(default)]
    partner: i64,
    #[serde(default)]
    cup_day: u64,
    #[serde(default)]
    score: [u8; 2],
    #[serde(default)]
    contest: Contest,
    #[serde(default)]
    round: u16,
    #[serde(default)]
    roster: [u64; 4],
    // Alternating sides. An empty away slot belongs to the visiting roster.
    #[serde(default)]
    wings: Vec<u64>,
    #[serde(default)]
    completed: u64,
    #[serde(default)]
    guest: Option<usize>,
    #[serde(default)]
    league: sports::regional::League,
    latest: Option<(u64, Id)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Goods {
    Tableware,
    Lanterns,
    Benches,
}
impl Goods {
    fn label(self) -> &'static str {
        match self {
            Self::Tableware => "tableware",
            Self::Lanterns => "lanterns",
            Self::Benches => "benches",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Consignment {
    maker: Id,
    customer: Id,
    item: Goods,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StreetLife {
    ledgers: BTreeMap<Id, Ledger>,
    #[serde(default)]
    careers: BTreeMap<u64, [u32; 2]>,
    last_visit: BTreeMap<u64, Id>,
    parcels: BTreeMap<u64, Consignment>,
    issued: u64,
    delivered: u64,
    returned: u64,
}

impl StreetLife {
    pub(super) fn event_result(&self, id: Id, day: u64) -> Option<(u32, i64, bool)> {
        let b = self.ledgers.get(&id)?;
        (b.cup_day == day.saturating_sub(1) && b.round == 15).then_some((
            b.peak,
            b.partner,
            b.guest.is_some(),
        ))
    }
    pub(super) fn admitting(&self, id: Id, s: Sport, day: u64, minute: u16) -> bool {
        let (_, start, end) = s.schedule();
        let interval = (end - start) / 15;
        let prior = (minute - start).div_ceil(interval);
        prior == 0
            || self
                .ledgers
                .get(&id)
                .is_some_and(|b| b.cup_day == day && b.round == prior)
    }
    // Keep assignments on the resident's normal route, including across reloads.
    pub(super) fn call_teams(
        &self,
        city: &City,
        e: &Economy,
        sites: &std::collections::BTreeSet<Id>,
        shifts: &mut BTreeMap<u64, (Id, Id)>,
    ) {
        for &site in sites {
            let Some(sport) = city.sport_at(site) else {
                continue;
            };
            let Some(gate) = city.service_road(site) else {
                continue;
            };
            let (day, start, end) = sport.schedule();
            let now = city.minute();
            if city.day() % 7 != day || !(start - 100..end).contains(&now) {
                continue;
            }
            let mut required = match city.world.services.sites[&site].kind {
                services::Kind::Stadium => 14,
                services::Kind::Arena => 6,
                services::Kind::RuneField => 2,
                _ => 4usize,
            };
            if city
                .world
                .away_club
                .is_some_and(|(d, s, _)| d == city.day() && s == site)
            {
                required /= 2;
            }
            let mut candidates = Vec::new();
            for (&who, r) in &e.residents {
                if r.shopping
                    || r.basket > 0
                    || r.leisure
                    || city.riding(who)
                    || city.on_duty(who)
                    || shifts.contains_key(&who)
                    || self.shipment(who).is_some()
                    || e.production.carrying(who)
                    || !city.can_work(who, r.ancestry)
                    || city.district(r.home) != city.district(site)
                    || self.careers.get(&who).is_some_and(|c| c[0] >= 32)
                {
                    continue;
                }
                if r.target == Some(site) {
                    shifts.insert(who, (site, gate));
                    required = required.saturating_sub(1);
                } else if now < start
                    && !r.blocked
                    && !r.target.is_some_and(|s| city.sport_at(s).is_some())
                {
                    candidates.push((
                        Sport::favorite(who) != sport,
                        (r.at % SIDE).abs_diff(gate % SIDE) + (r.at / SIDE).abs_diff(gate / SIDE),
                        who,
                    ));
                }
            }
            candidates.sort_unstable();
            for (_, _, who) in candidates.into_iter().take(required) {
                shifts.insert(who, (site, gate));
            }
        }
    }
    // Fifteen possessions per fixture. A crowded court brings a home advantage.
    pub(super) fn play(
        &mut self,
        day: u64,
        minute: u16,
        active: &std::collections::BTreeSet<Id>,
        residents: &BTreeMap<u64, Resident>,
        city: &City,
    ) {
        if active.is_empty() || !Sport::ALL.iter().any(|s| s.round(day, minute).is_some()) {
            return;
        }
        let mut stands = BTreeMap::<Id, u32>::new();
        for r in residents.values().filter(|r| r.leisure) {
            if let Some(id) = r
                .target
                .filter(|&i| active.contains(&i) && city.door(i) == Some(r.at))
            {
                *stands.entry(id).or_default() += 1;
            }
        }
        let mut selected = std::collections::BTreeSet::new();
        for &arena in active {
            let Some(sport) = city.sport_at(arena) else {
                continue;
            };
            let Some(round) = sport.round(day, minute) else {
                continue;
            };
            let l = self.ledgers.entry(arena).or_default();
            if l.cup_day != day {
                if round != 1 {
                    continue;
                }
                // Only established clubs host visitors. Travel is fixed at kickoff.
                let route = |i: usize| {
                    city.corridor(i)
                        && !city.world.alliances.excluded(i)
                        && !city.world.neighbors.states[i].isolated
                };
                l.guest = if !city.region_independent() && l.completed > 0 {
                    l.league
                        .opponent(route(0), route(1))
                        .map(|name| usize::from(name == "Copperdeep"))
                } else {
                    None
                };
                l.cup_day = day;
                l.peak = 0;
                l.partner = 0;
                l.score = [0, 0];
                l.round = 0;
                l.contest = Contest::default();
                {
                    let mut entrants = [0; 4];
                    let mut pool: Vec<_> = residents
                        .iter()
                        .filter(|(who, r)| {
                            r.target == Some(arena)
                                && !r.leisure
                                && !r.shopping
                                && city.service_road(arena) == Some(r.at)
                                && r.at == r.next
                                && !city.world.services.sites[&arena].crew().contains(*who)
                                && !city.riding(**who)
                                && !r.blocked
                                && city.can_work(**who, r.ancestry)
                                && !city.on_duty(**who)
                                && !selected.contains(*who)
                                && self.careers.get(*who).is_none_or(|c| c[0] < 32)
                                && city.district(r.home) == city.district(arena)
                        })
                        .map(|(&who, _)| who)
                        .collect();
                    pool.sort_by_key(|&id| Sport::favorite(id) != sport);
                    let mut eligible = pool.into_iter();
                    let lanes = if matches!(sport, Sport::Skyball | Sport::Rune) {
                        2
                    } else {
                        4
                    };
                    // Visiting clubs occupy the second half of the start list.
                    let visiting = city
                        .world
                        .away_club
                        .is_some_and(|(d, i, _)| d == day && i == arena);
                    let local = if l.guest.is_some() || visiting {
                        lanes / 2
                    } else {
                        lanes
                    };
                    for (slot, who) in entrants[..local].iter_mut().zip(eligible.by_ref()) {
                        *slot = who;
                    }
                    l.wings.clear();
                    if sport == Sport::Skyball {
                        let pro = city.world.services.sites[&arena].kind == services::Kind::Stadium;
                        l.wings.resize(if pro { 12 } else { 4 }, 0);
                        for (i, wing) in l.wings.iter_mut().enumerate() {
                            if i % 2 < local {
                                *wing = eligible.next().unwrap_or_default();
                            }
                        }
                    }
                    if entrants[..local].contains(&0)
                        || l.wings
                            .iter()
                            .enumerate()
                            .any(|(i, &who)| i % 2 < local && who == 0)
                    {
                        l.wings.clear();
                        l.roster = [0; 4];
                        continue;
                    }
                    selected.extend(l.wings.iter().copied());
                    selected.extend(entrants);
                    l.roster = entrants;
                    if sport != Sport::Skyball {
                        l.contest.prepare(city.weather(), entrants);
                        l.contest.train(entrants.map(|who| {
                            self.careers
                                .get(&who)
                                .map_or(0, |c| (c[0] / 4).min(3) as u16)
                        }));
                    }
                }
            }
            // Never award a result for missed rounds after closure.
            if round != l.round + 1 {
                continue;
            }
            l.round = round;
            let seed = (day ^ (u64::from(arena) << 32) ^ (u64::from(minute) << 12))
                .wrapping_mul(0x9e3779b97f4a7c15);
            let roll = (seed >> 32) % 100;
            let present = stands.get(&arena).copied().unwrap_or_default();
            l.peak = l
                .peak
                .max(present.min(city.world.services.sites[&arena].stadium_seats()));
            let bonus = present.min(12);
            if sport != Sport::Skyball {
                l.contest.advance(sport, round, seed, bonus);
            } else if roll < 30 + u64::from(bonus) {
                l.score[0] += 1;
            } else if roll >= 70 {
                l.score[1] += 1;
            }
            if round == 15 {
                let winner = if sport == Sport::Skyball {
                    (l.score[0] != l.score[1]).then_some(usize::from(l.score[0] < l.score[1]))
                } else {
                    l.contest.winner(sport)
                };
                l.completed += 1;
                // Regional broadcast rights for a completed game, tied to real peak attendance.
                let premium = i64::from(l.guest.is_some()) + i64::from(l.completed >= 4);
                let price = match sport {
                    Sport::Drake => 9,
                    Sport::Skyball => 7,
                    Sport::Rune => 6,
                    _ => 5,
                };
                if !city.world.trade.closed && !city.world.society.embargo() {
                    l.partner = i64::from(l.peak) * (price + premium);
                }
                if let Some(guest) = l.guest {
                    let split = if matches!(sport, Sport::Skyball | Sport::Rune) {
                        1
                    } else {
                        2
                    };
                    l.league.record(
                        day.div_ceil(7),
                        winner.map(|slot| usize::from(slot >= split)),
                        alliances::NAMES[guest],
                    );
                }
                for (i, who) in l
                    .roster
                    .into_iter()
                    .chain(l.wings.iter().copied())
                    .enumerate()
                {
                    let i = if sport == Sport::Skyball { i % 2 } else { i };
                    if who != 0 && residents.contains_key(&who) {
                        let stats = self.careers.entry(who).or_default();
                        stats[0] += 1;
                        stats[1] += u32::from(Some(i) == winner);
                    }
                }
            }
        }
    }
    pub(super) fn retain(
        &mut self,
        arenas: &std::collections::BTreeSet<Id>,
        sites: &BTreeMap<Id, Use>,
        people: &BTreeMap<u64, Resident>,
    ) {
        self.careers.retain(|who, _| people.contains_key(who));
        self.ledgers
            .retain(|id, _| arenas.contains(id) || sites.get(id) == Some(&Commerce));
        self.last_visit.retain(|id, shop| {
            people.contains_key(id) && (arenas.contains(shop) || sites.get(shop) == Some(&Commerce))
        });
        self.parcels.retain(|id, p| {
            let keep = sites.get(&p.maker) == Some(&Industry)
                && sites.get(&p.customer) == Some(&Commerce)
                && people
                    .get(id)
                    .is_some_and(|r| r.job == Some(p.maker) && r.target == Some(p.customer));
            if !keep {
                self.returned += 1;
            }
            keep
        });
    }
    pub(super) fn valid(&self, city: &City) -> bool {
        let e = &city.world.economy;
        let commerce = |i: Id| {
            city.world
                .lots
                .get(&i)
                .is_some_and(|l| l.kind == Commerce && l.built())
        };
        self.careers.iter().all(|(&who, &[starts, wins])| {
            who > 0 && who <= e.next_id && wins <= starts && starts <= 32
        }) && self.issued <= u64::MAX / 4
            && self
                .delivered
                .checked_add(self.returned)
                .and_then(|v| v.checked_add(self.parcels.len() as u64))
                == Some(self.issued)
            && self.ledgers.iter().all(|(&id, l)| {
                (commerce(id) || city.sport_at(id).is_some())
                    && l.visitors < u64::MAX / 4
                    && l.meals <= e.consumed
                    && l.returning <= l.visitors
                    && l.receipts <= l.visitors
                    && l.spectators <= l.visitors
                    && l.peak
                        <= if city
                            .world
                            .services
                            .sites
                            .get(&id)
                            .is_some_and(|s| s.kind == services::Kind::Stadium)
                        {
                            240
                        } else {
                            144
                        }
                    && l.gate_day <= city.day()
                    && (0..=finance::LIMIT).contains(&l.gate)
                    && (0..=11 * i64::from(l.peak)).contains(&l.partner)
                    && l.fixtures <= self.delivered
                    && l.cup_day <= city.day()
                    && l.round <= 15
                    && l.guest.is_none_or(|i| i < 2)
                    && l.completed <= l.cup_day.div_ceil(7)
                    && l.league.valid()
                    && l.roster.iter().enumerate().all(|(i, &who)| {
                        who == 0 || (who <= e.next_id && !l.roster[..i].contains(&who))
                    })
                    && (l.wings.is_empty()
                        || l.wings.len()
                            == if city
                                .world
                                .services
                                .sites
                                .get(&id)
                                .is_some_and(|s| s.kind == services::Kind::Stadium)
                            {
                                12
                            } else {
                                4
                            })
                    && l.wings.iter().enumerate().all(|(i, &who)| {
                        who == 0
                            || (city.sport_at(id) == Some(Sport::Skyball)
                                && who <= e.next_id
                                && (i % 2 == 0 || l.guest.is_none())
                                && !l.roster.contains(&who)
                                && !l.wings[..i].contains(&who))
                    })
                    && city.sport_at(id).map_or_else(
                        || l.contest == Contest::default() && l.round == 0,
                        |sport| l.contest.valid(sport),
                    )
                    && l.score.iter().all(|&n| n <= 15)
                    && l.latest.is_none_or(|(d, h)| d <= city.day() && h < SIZE)
            })
            && self.last_visit.iter().all(|(&who, &id)| {
                who <= e.next_id && (commerce(id) || city.sport_at(id).is_some())
            })
            && self.parcels.iter().all(|(&who, p)| {
                commerce(p.customer)
                    && city
                        .world
                        .lots
                        .get(&p.maker)
                        .is_some_and(|l| l.kind == Industry && l.built())
                    && e.residents.get(&who).is_some_and(|r| {
                        r.job == Some(p.maker)
                            && r.target == Some(p.customer)
                            && !r.shopping
                            && !r.leisure
                            && r.basket == 0
                    })
            })
    }
    pub(super) fn dining(
        &mut self,
        residents: &BTreeMap<u64, Resident>,
        city: &City,
        stock: &mut BTreeMap<Id, u32>,
    ) -> BTreeMap<Id, u32> {
        let mut diners = BTreeMap::new();
        let mut stands = BTreeMap::new();
        for r in residents.values().filter(|r| r.leisure && !r.blocked) {
            let Some(site) = r.target else { continue };
            if city.door(site) != Some(r.next)
                || city.district(site) != city.district(r.home)
                || !city.world.society.open(site)
                || !city.world.enterprises.open(site)
            {
                continue;
            }
            // Contract one nearby market per ground and meal. The usual
            // household settlement counts this meal in place of eating at home.
            let supplier = if let Some(sport) = city.sport_at(site) {
                if !city.sport_open(site)
                    || !sport.live(city.day(), city.minute())
                    || r.at != r.next
                {
                    continue;
                }
                let Some(shop) = *stands
                    .entry(site)
                    .or_insert_with(|| city.concession_supplier(site, residents, stock))
                else {
                    continue;
                };
                shop
            } else {
                site
            };
            // Protect the grocery counter's last dozen portions.
            if let Some(n) = stock.get_mut(&supplier).filter(|n| **n > 12) {
                *n -= 1;
                self.ledgers.entry(site).or_default().meals += 1;
                *diners.entry(r.home).or_default() += 1;
            }
        }
        diners
    }
    pub(super) fn visit(
        &mut self,
        who: u64,
        home: Id,
        site: Id,
        day: u64,
        vendor: Id,
        world: &mut World,
    ) {
        let book = self.ledgers.entry(site).or_default();
        book.visitors += 1;
        book.returning += u64::from(self.last_visit.insert(who, site) == Some(site));
        book.spectators += u64::from(
            world
                .services
                .sites
                .get(&site)
                .and_then(|s| Sport::from_kind(s.kind))
                .is_some_and(|s| s.next_day(day, 0) == day),
        );
        if let Some((d, other)) = book.latest {
            if day == d && other != home {
                world.society.introduce(home, other, day)
            }
        }
        book.latest = Some((day, home));
        // Voluntary admission comes from discretionary spending only. New
        // households and those without a month's reserve enter for free.
        let f = &mut world.finance;
        if world
            .services
            .sites
            .get(&site)
            .and_then(|s| Sport::from_kind(s.kind))
            .is_some_and(|sport| sport.live(day, (480 + 2 * (world.ticks % 720) as u16) % 1440))
        {
            if book.gate_day != day {
                book.gate_day = day;
                book.gate = 0;
            }
            if let Some(h) = f.households.get_mut(&home) {
                let spare = h.cash - 30 * f.price.max(h.sales);
                let price = if spare >= 120 {
                    5
                } else if spare >= 2 {
                    2
                } else {
                    0
                };
                h.cash -= price;
                f.cash += price;
                f.pending_gate += price;
                book.gate += price;
            }
        }
        if let (Some(h), Some(v)) = (f.households.get_mut(&home), f.firms.get_mut(&vendor)) {
            if h.cash > 30 * f.price.max(h.sales) && v.cash < finance::LIMIT {
                h.cash -= 1;
                v.cash += 1;
                book.receipts += 1;
            }
        }
    }
    pub(super) fn choose(
        &self,
        who: u64,
        shops: &[Id],
        booked: &mut BTreeMap<Id, u32>,
        city: &City,
        preferred: Option<Id>,
    ) -> Option<Id> {
        let free = |s: Id| booked.get(&s).copied().unwrap_or_default() < city.social_capacity(s);
        let slot = who as usize % shops.len();
        let route = || shops[slot..].iter().chain(&shops[..slot]).copied().take(24);
        let fav = self.last_visit.get(&who).copied();
        let place = preferred
            .into_iter()
            .chain(fav)
            .find(|s| shops.binary_search(s).is_ok() && free(*s))
            .or_else(|| route().find(|&s| free(s)))?;
        *booked.entry(place).or_default() += 1;
        Some(place)
    }
    pub(super) fn dispatch(&mut self, who: u64, maker: Id, customer: Id) {
        let item = [Goods::Tableware, Goods::Lanterns, Goods::Benches][self.issued as usize % 3];
        self.parcels.insert(
            who,
            Consignment {
                maker,
                customer,
                item,
            },
        );
        self.issued += 1;
    }
    pub(super) fn shipment(&self, who: u64) -> Option<(Id, Id)> {
        self.parcels.get(&who).map(|p| (p.maker, p.customer))
    }
    pub(super) fn finish(&mut self, who: u64, delivered: bool) {
        if let Some(p) = self.parcels.remove(&who) {
            if delivered {
                self.delivered += 1;
                self.ledgers.entry(p.customer).or_default().fixtures += 1;
            } else {
                self.returned += 1;
            }
        }
    }
}

impl City {
    pub fn is_arena(&self, id: Id) -> bool {
        self.world.services.sites.get(&id).is_some_and(|s| {
            matches!(s.kind, services::Kind::Arena | services::Kind::Stadium) && s.progress == 6
        })
    }
    pub fn arena_open(&self, id: Id) -> bool {
        self.is_arena(id)
            && self.world.services.sites[&id].staff > 0
            && self.service_road(id).is_some()
    }
    pub fn venue_kind(&self, id: Id) -> &'static str {
        if self.sport_at(id).is_some() {
            self.world.services.sites[&id].kind.label()
        } else {
            kind(id)
        }
    }
    pub fn venue_ids(&self) -> Vec<Id> {
        self.world
            .plots
            .keys()
            .copied()
            .filter(|i| {
                self.world
                    .lots
                    .get(i)
                    .is_some_and(|l| l.kind == Commerce && l.built())
            })
            .chain(
                self.world
                    .services
                    .sites
                    .keys()
                    .copied()
                    .filter(|&i| self.sport_at(i).is_some()),
            )
            .collect()
    }
    pub fn next_arena(&self, after: Option<Id>) -> Option<Id> {
        self.next_sport(Sport::Skyball, after)
    }
    pub fn fixture_live(&self, id: Id) -> bool {
        let Some(s) = self.sport_at(id) else {
            return false;
        };
        if !self.sport_open(id) || !s.live(self.day(), self.minute()) {
            return false;
        }
        let (_, start, end) = s.schedule();
        let expected = 1 + (self.minute() - start) / ((end - start) / 15);
        self.world
            .economy
            .life
            .ledgers
            .get(&id)
            .is_some_and(|b| b.cup_day == self.day() && b.round == expected)
    }
    pub(super) fn final_skyball(&self, id: Id) -> Option<[u8; 2]> {
        let b = self.world.economy.life.ledgers.get(&id)?;
        (self.is_arena(id) && b.cup_day == self.day() && b.round == 15).then_some(b.score)
    }
    pub fn sport_marks(&self, id: Id) -> Option<([u16; 4], [u16; 4])> {
        let b = self.world.economy.life.ledgers.get(&id)?;
        (b.cup_day == self.day()).then(|| b.contest.marks())
    }
    pub fn last_sport_day(&self, id: Id) -> Option<u64> {
        self.world
            .economy
            .life
            .ledgers
            .get(&id)
            .map(|b| b.cup_day)
            .filter(|&d| d > 0)
    }
    pub fn match_day(&self) -> bool {
        sports::Sport::Skyball.next_day(self.day(), 0) == self.day()
    }
    pub fn skyball_status(&self) -> String {
        if self.next_arena(None).is_none() {
            return "Build an arena in Civic".into();
        }
        if !self
            .world
            .services
            .sites
            .keys()
            .any(|&id| self.arena_open(id))
        {
            return "Arena needs staff and a road".into();
        }
        if self.match_day() && self.minute() < 1260 {
            if self.minute() < 1080 {
                "Skyball today at 18:00"
            } else {
                "Skyball ends at 21:00"
            }
            .into()
        } else {
            format!(
                "Next cup day {} at 18:00",
                self.day() + 7 - (self.day() - 1) % 7
            )
        }
    }
    pub fn venue_name(&self, id: Id) -> String {
        let title = [
            "Red Fox",
            "Rose",
            "Ember",
            "Owl",
            "Moon",
            "Copper Stag",
            "Laurel",
            "Star",
            "Oak",
            "Griffin",
            "Wolf",
            "Swan",
        ];
        format!(
            "{} {}",
            title[usize::from(id) * 37 / 7 % title.len()],
            self.venue_kind(id)
        )
    }
    pub fn club_line(&self, who: u64) -> String {
        if let Some(&(site, slot)) = self.active_players().get(&who) {
            if self.world.services.sites[&site].kind == services::Kind::Stadium {
                let side = if slot.is_multiple_of(2) {
                    "Kites"
                } else {
                    "Drakes"
                };
                return format!("Skyball / {side} / Locker {}", slot / 2 + 1);
            }
        }
        let s = Sport::favorite(who);
        let [starts, wins] = self
            .world
            .economy
            .life
            .careers
            .get(&who)
            .copied()
            .unwrap_or_default();
        let role = match starts {
            0 => "Fan",
            1..=3 => "Amateur",
            4..=31 => "Pro",
            _ => "Coach",
        };
        format!("{}   {role}   {wins}/{starts} wins", s.name())
    }
    /// Map local participants to their live competition slot, preserving alternating sides.
    pub fn active_players(&self) -> BTreeMap<u64, (Id, usize)> {
        let mut active = BTreeMap::new();
        for (&site, book) in &self.world.economy.life.ledgers {
            if !self.fixture_live(site) {
                continue;
            }
            let count = if book.wings.is_empty() { 4 } else { 2 };
            for (slot, &who) in book.roster[..count].iter().chain(&book.wings).enumerate() {
                if who != 0 && self.world.economy.residents.contains_key(&who) {
                    active.insert(who, (site, slot));
                }
            }
        }
        active
    }
    fn concession_supplier(
        &self,
        site: Id,
        residents: &BTreeMap<u64, Resident>,
        stock: &BTreeMap<Id, u32>,
    ) -> Option<Id> {
        let city = self;
        let gate = self.service_road(site)?;
        if !self.sport_open(site)
            || !self.world.services.sites[&site].crew().iter().any(|who| {
                residents.get(who).is_some_and(|r| {
                    !r.blocked
                        && r.target == Some(site)
                        && r.at == gate
                        && r.next == gate
                        && !self.riding(*who)
                        && !self.on_duty(*who)
                })
            })
        {
            return None;
        }
        let net = city.district(site)?;
        stock
            .iter()
            .filter_map(|(&id, &n)| {
                (n > 12
                    && city
                        .world
                        .lots
                        .get(&id)
                        .is_some_and(|l| l.kind == Commerce && l.built())
                    && city.world.society.open(id)
                    && city.world.enterprises.open(id)
                    && city.district(id) == Some(net))
                .then_some(id)
            })
            .min_by_key(|id| (site % SIDE).abs_diff(id % SIDE) + (site / SIDE).abs_diff(id / SIDE))
    }
    pub fn concessions_open(&self, id: Id) -> bool {
        let e = &self.world.economy;
        self.fixture_live(id)
            && self
                .concession_supplier(id, &e.residents, &e.stock)
                .is_some()
    }
    pub fn venue_attendance(&self, id: Id) -> u32 {
        self.venue_guests(id).count() as u32
    }
    /// Only count people who have completed their approach to the door.
    /// A ticket or a next waypoint does not constitute attendance.
    pub fn venue_guests(&self, id: Id) -> impl Iterator<Item = u64> + '_ {
        let place = self.door(id);
        let players = self.active_players();
        self.world
            .economy
            .residents
            .iter()
            .filter_map(move |(&who, r)| {
                (!players.contains_key(&who)
                    && r.leisure
                    && r.target == Some(id)
                    && Some(r.at) == place
                    && r.at == r.next
                    && !r.blocked
                    && !self.riding(who))
                .then_some(who)
            })
    }
    pub fn venue_lines(&self, id: Id) -> Vec<String> {
        if let Some(sport) = self.sport_at(id) {
            let site = &self.world.services.sites[&id];
            let e = &self.world.economy;
            let concessions = if !self.fixture_live(id) {
                "Concessions closed".to_string()
            } else {
                self.concession_supplier(id, &e.residents, &e.stock)
                    .map_or_else(
                        || "Concessions need crew or supplies".into(),
                        |shop| {
                            format!(
                                "{} · {} spare portions",
                                self.venue_name(shop),
                                e.stock[&shop].saturating_sub(12)
                            )
                        },
                    )
            };
            let mut lines = vec![
                self.venue_name(id),
                concessions,
                format!("Civic building    {} staff", site.staff),
                self.sport_status(id),
                format!(
                    "Guests {} of {}",
                    self.venue_attendance(id),
                    self.world.services.sites[&id].stadium_seats()
                ),
            ];
            if let Some(b) = self.world.economy.life.ledgers.get(&id) {
                if b.cup_day > 0 {
                    let state = if b.round == 0 && self.sport_at(id) == Some(Sport::Skyball) {
                        "Short of players"
                    } else if b.round == 15 {
                        "Final"
                    } else if self.fixture_live(id) {
                        "Live"
                    } else {
                        "Interrupted"
                    };
                    let region = b.guest.map_or("Local", |i| alliances::NAMES[i]);
                    if let Some((_, _, away)) = self
                        .world
                        .away_club
                        .filter(|&(d, i, _)| d == b.cup_day && i == id)
                    {
                        lines.push(format!(
                            "Day {}   {state}   vs {}",
                            b.cup_day,
                            self.town_name(away)
                                .unwrap_or_else(|| format!("District {}", u32::from(away) + 1))
                        ));
                    } else {
                        lines.push(format!("Day {}   {state}   {region}", b.cup_day));
                    }
                    if sport == Sport::Skyball {
                        lines.push(format!(
                            "Kites {} - {} Drakes   {}",
                            b.score[0],
                            b.score[1],
                            if site.kind == services::Kind::Stadium {
                                "7v7"
                            } else {
                                "3v3"
                            }
                        ));
                    } else {
                        lines.extend(b.contest.lines(sport));
                        if let Some(who) = b
                            .contest
                            .winner(sport)
                            .and_then(|slot| b.contest.entrant(slot))
                        {
                            lines.push(format!("Winner  {}", self.resident_name(who)));
                        }
                    }
                }
                lines.push(format!(
                    "{} events   {} visits   {} meals   {} shop cr",
                    b.completed, b.spectators, b.meals, b.receipts
                ));
                if b.cup_day > 0 {
                    let gate = if b.gate_day == b.cup_day { b.gate } else { 0 };
                    let site = &self.world.services.sites[&id];
                    let cost = 7 * i64::from(
                        (site.daily_upkeep() + 12 * u32::from(site.staff)) * self.finance_budget(),
                    ) / 100;
                    lines.push(format!(
                        "Gate {gate}   Sponsors {}   Peak {}",
                        b.partner, b.peak
                    ));
                    lines.push(format!(
                        "7d cost ~{cost}   Event less cost {:+}",
                        gate + b.partner - cost
                    ));
                }
                lines.extend(b.league.lines());
            }
            return lines;
        }
        if !self
            .world
            .lots
            .get(&id)
            .is_some_and(|l| l.built() && l.kind == Commerce)
        {
            return vec![];
        }
        let e = &self.world.economy;
        let blank = Ledger::default();
        let book = e.life.ledgers.get(&id).unwrap_or(&blank);
        let staff = e.residents.values().filter(|r| r.job == Some(id)).count();
        let start = if e.short_shifts || self.feast_host(e, id) {
            16
        } else {
            18
        };
        let serving = e.residents.iter().any(|(&who, r)| {
            r.job == Some(id)
                && r.target == Some(id)
                && r.at == r.next
                && !r.blocked
                && !r.shopping
                && !r.leisure
                && self.door(id) == Some(r.at)
                && self
                    .working_hours(who)
                    .is_some_and(|hours| hours.contains(&self.minute()))
        });
        let status = if self.district(id).is_none() {
            "Needs a road"
        } else if staff == 0 {
            "Needs staff"
        } else if self.minute() >= 1260 || self.minute() < start * 60 {
            "Social hours closed"
        } else if self.taproom(id).is_some() && !serving {
            "Bar and patio waiting for staff"
        } else {
            "Welcoming guests"
        };
        vec![
            self.venue_name(id),
            format!("{status}  /  {staff} staff"),
            format!(
                "{}  {start}:00-21:00",
                if self.feast_host(e, id) {
                    "Founders' Day"
                } else if self.day() % 7 == 4 && self.visitor_event() == Some((id, "Festival")) {
                    "Harvest festival"
                } else {
                    event(id)
                }
            ),
            format!(
                "Guests {} of {}",
                self.venue_attendance(id),
                self.social_capacity(id)
            ),
            format!(
                "Groceries   {} portions",
                e.stock.get(&id).copied().unwrap_or_default()
            ),
            format!("Visits {}   Repeat {}", book.visitors, book.returning),
            format!(
                "Meals served {}   Tips {} crowns",
                book.meals, book.receipts
            ),
            format!("Furnishings delivered {}", book.fixtures),
            self.taproom(id).map_or_else(
                || "Groceries sold all day".into(),
                |room| {
                    format!(
                        "{} inside   {} at bar   {} patio   1 performer",
                        2 * room.indoor_pairs(),
                        room.stools(),
                        2 * room.patio_pairs()
                    )
                },
            ),
        ]
    }
    pub fn carrying_goods(&self, id: u64) -> bool {
        let e = &self.world.economy;
        e.production.carrying(id)
            || e.life.parcels.contains_key(&id)
            || e.residents.get(&id).is_some_and(|r| r.basket > 0)
    }
    pub fn carrying_line(&self, id: u64) -> Option<String> {
        let e = &self.world.economy;
        if let Some(line) = e.production.order_line(id) {
            return Some(line);
        }
        let r = e.residents.get(&id)?;
        if r.basket > 0 {
            Some(format!("Taking {} portions home", r.basket))
        } else {
            e.life
                .parcels
                .get(&id)
                .map(|p| format!("{} to {}", p.item.label(), kind(p.customer)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn village() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (k, x, z, x2, z2) in [
            (Road, 32, 46, 65, 46),
            (Homes, 36, 47, 48, 49),
            (Farms, 44, 42, 47, 45),
            (Commerce, 55, 47, 56, 48),
            (Industry, 60, 47, 61, 48),
        ] {
            assert!(c.edit(tile(x, z).unwrap(), tile(x2, z2).unwrap(), k) > 0);
        }
        c
    }

    #[test]
    fn workshop_shipment_survives_reload_and_cancels_after_road_loss() {
        let mut c = village();
        while c.world.ticks < 1750 && c.world.economy.life.parcels.is_empty() {
            c.step();
        }
        let who = *c
            .world
            .economy
            .life
            .parcels
            .keys()
            .next()
            .expect("worker leaving workshop");
        assert!(c.carrying_line(who).is_some());
        let mut cut = village();
        cut.restore(&c.encode().unwrap()).unwrap();
        let middle = tile(58, 46).unwrap();
        cut.edit(middle, middle, Erase);
        assert_eq!(cut.world.economy.life.returned, 1);
        assert!(cut.validate_economy());
        for _ in 0..12 {
            c.step();
            cut.step();
        }
        assert_eq!(c.world.economy.life.delivered, 1);
        assert_eq!(cut.world.economy.life.delivered, 0);
        assert_eq!(cut.world.economy.life.returned, 1);
    }

    #[test]
    fn all_grounds_fill_finish_and_empty() {
        for sport in Sport::ALL {
            let mut c = village();
            let id = tile(51, 46 - i32::from(sport.kind().size())).unwrap();
            c.place_service(id, sport.kind()).unwrap();
            let (day, start, end) = sport.schedule();
            while c.day() < day || c.minute() < start + 60 {
                c.step();
            }
            assert!(c.sport_open(id), "{sport:?}");
            assert!(c.venue_attendance(id) > 0, "{sport:?}");
            assert!(c.venue_attendance(id) <= sport.kind().capacity());
            let mut loaded = village();
            loaded.restore(&c.encode().unwrap()).unwrap();
            while c.minute() < end {
                c.step();
                loaded.step();
            }
            assert_eq!(c.world, loaded.world);
            assert_eq!(c.venue_attendance(id), 0);
            let book = &c.world.economy.life.ledgers[&id];
            assert_eq!(book.round, 15, "{sport:?}");
            assert!(book.spectators > 0);
            let sponsor = book.partner;
            assert!(sponsor > 0);
            let gate = c.world.finance.pending_gate;
            let today = c.day();
            while c.day() == today {
                c.step();
                loaded.step();
            }
            assert_eq!(c.world, loaded.world);
            assert_eq!(c.world.finance.breakdown.events, gate + sponsor);
            assert_eq!(c.world.finance.pending_gate, 0);
            assert!(c.valid_finance());
            c.project(1, None);
            assert_eq!(c.world.finance.breakdown.events, 0);
            assert!(c.validate_economy());
        }
    }

    #[test]
    fn simultaneous_cups_and_interruption_do_not_award_false_wins() {
        let mut c = village();
        let a = tile(51, 43).unwrap();
        let b = tile(56, 43).unwrap();
        for id in [a, b] {
            c.place_service(id, services::Kind::Arena).unwrap();
        }
        while c.minute() < 1130 {
            c.step();
        }
        assert_eq!(c.next_arena(Some(a)), Some(b));
        assert!(
            c.venue_attendance(a) > 0 && c.venue_attendance(b) > 0,
            "{:?} {:?}",
            c.venue_lines(a),
            c.venue_lines(b)
        );
        let mut life = c.world.economy.life.clone();
        for minute in (1140..1260).step_by(12) {
            let venues = if minute == 1140 {
                [a].into_iter().collect()
            } else {
                [a, b].into_iter().collect()
            };
            life.play(1, minute, &venues, &c.world.economy.residents, &c);
        }
        assert_eq!(life.ledgers[&a].round, 15);
        assert_eq!(life.ledgers[&b].round, 5);
        assert!(life.valid(&c));
        life.ledgers.get_mut(&a).unwrap().round = 16;
        assert!(!life.valid(&c));
    }
    #[test]
    fn local_debut_then_four_visits_make_a_regional_championship() {
        let mut c = village();
        let id = tile(51, 43).unwrap();
        c.place_service(id, services::Kind::Arena).unwrap();
        while c.minute() < 1260 {
            c.step();
        }
        let mut life = c.world.economy.life.clone();
        assert_eq!(life.ledgers[&id].guest, None);
        // This ledger-only replay skips the approach walk. Place the home side at the gate.
        let gate = c.service_road(id).unwrap();
        for r in c.world.economy.residents.values_mut() {
            r.target = Some(id);
            r.at = gate;
            r.next = gate;
            r.leisure = false;
            r.shopping = false;
        }
        c.world.finance.exports = true;
        c.world.realms.founded = Some(1);
        let active = [id].into_iter().collect();
        for week in 1..=4 {
            for minute in (1080..1260).step_by(12) {
                life.play(
                    week * 7 + 1,
                    minute,
                    &active,
                    &c.world.economy.residents,
                    &c,
                );
            }
            let b = &life.ledgers[&id];
            assert_eq!(b.guest, Some(0));
            assert!(b.league.valid());
            life = serde_json::from_str(&serde_json::to_string(&life).unwrap()).unwrap();
        }
        assert!(life.ledgers[&id]
            .league
            .lines()
            .iter()
            .any(|s| s.starts_with("Cup 1")));
        c.world.finance.exports = false;
        life.play(36, 1080, &active, &c.world.economy.residents, &c);
        assert_eq!(life.ledgers[&id].guest, None);
    }
    #[test]
    fn late_opening_waits_for_the_following_fixture() {
        let mut c = evening();
        let id = tile(51, 43).unwrap();
        c.place_service(id, services::Kind::Arena).unwrap();
        while c.minute() < 1200 {
            c.step();
        }
        assert!(c.sport_open(id));
        assert!(!c.fixture_live(id));
        assert_eq!(c.last_sport_day(id), None);
        assert!(c.sport_status(id).contains("Day 8"));
        village().restore(&c.encode().unwrap()).unwrap();
    }
    fn evening() -> City {
        let mut c = village();
        while c.minute() < 1080 {
            c.step();
        }
        c
    }

    #[test]
    fn cup_fills_then_empties_and_save_resumes_a_live_score() {
        let mut c = village();
        assert!(c.next_arena(None).is_none());
        let arena = tile(51, 43).unwrap();
        c.place_service(arena, services::Kind::Arena).unwrap();
        assert!(c.next_arena(None).is_none());
        while c.minute() < 1170 {
            c.step();
        }
        assert!(c.venue_attendance(arena) > 0);
        let mut loaded = evening();
        loaded.restore(&c.encode().unwrap()).unwrap();
        while c.minute() < 1260 {
            c.step();
            loaded.step();
        }
        assert_eq!(c.world, loaded.world);
        assert_eq!(c.venue_attendance(arena), 0);
        let book = &c.world.economy.life.ledgers[&arena];
        assert!(book.spectators > 0);
        assert!(book.score.iter().sum::<u8>() > 0);
        assert!(c.validate_economy());
        assert!(c.valid_finance());
        assert!(!c.venue_lines(arena).is_empty());
    }

    #[test]
    fn empty_rosters_cannot_score() {
        let mut c = village();
        let id = tile(51, 43).unwrap();
        c.place_service(id, services::Kind::Arena).unwrap();
        for _ in 0..40 {
            c.step();
        }
        assert!(c.is_arena(id));
        let mut life = c.world.economy.life.clone();
        let venues = [id].into_iter().collect();
        for minute in (1080..1260).step_by(12) {
            life.play(1, minute, &venues, &BTreeMap::new(), &c);
        }
        let book = &life.ledgers[&id];
        assert_eq!((book.round, book.completed), (0, 0));
    }

    #[test]
    fn skyball_sides_share_the_result() -> Result<(), String> {
        verify_teams(City::neighborhood_match([36, 12, 16, 30, 24])?, 6)?;
        verify_teams(City::festival([36, 12, 16, 30, 24])?, 14)
    }

    fn verify_teams(mut c: City, count: usize) -> Result<(), String> {
        let id = c.next_arena(None).unwrap();
        let b = &c.world.economy.life.ledgers[&id];
        let lineup = [b.roster[..2].to_vec(), b.wings.clone()].concat();
        assert_eq!(lineup.len(), count);
        let players = c.active_players();
        for (i, who) in lineup.iter().enumerate() {
            assert_eq!(players.get(who), Some(&(id, i)));
            if count == 14 {
                assert!(c
                    .club_line(*who)
                    .ends_with(&format!("Locker {}", i / 2 + 1)));
            }
        }
        assert_eq!(
            players.values().filter(|(site, _)| *site == id).count(),
            count
        );
        assert!(lineup.iter().all(|&who| who != 0), "{lineup:?}");
        c.restore(&c.encode()?)?;
        while c.minute() < 1260 {
            c.step();
        }
        let life = &c.world.economy.life;
        let score = life.ledgers[&id].score;
        for (i, who) in lineup.into_iter().enumerate() {
            assert_eq!(
                life.careers[&who],
                [1, u32::from(score[i % 2] > score[1 - i % 2])]
            );
        }
        Ok(())
    }

    #[test]
    fn concessions_depend_on_crew_stock_and_a_working_gate() -> Result<(), String> {
        for mut c in [
            City::neighborhood_match([36, 12, 16, 30, 24])?,
            City::festival([36, 12, 16, 30, 24])?,
        ] {
            let venue = c.next_arena(None).unwrap();
            while c.minute() < 1160 {
                c.step();
            }
            let road = c.service_road(venue).unwrap();
            let stock = c.world.economy.stock.clone();
            let shops: Vec<_> = stock
                .keys()
                .copied()
                .filter(|i| c.world.lots[i].kind == Commerce)
                .collect();
            for &s in &shops {
                c.world.economy.stock.insert(s, 12);
            }
            assert!(!c.concessions_open(venue));
            for &s in &shops {
                c.world.economy.stock.insert(s, 23);
            }
            assert!(c.concessions_open(venue), "no concessions at {venue}");
            c.world.economy.stock = stock;
            c.edit(road, road, Erase);
            for _ in 0..4 {
                c.step();
            }
            assert!(!c.concessions_open(venue));
            assert_eq!(c.venue_attendance(venue), 0);
            assert!(!c.active_players().values().any(|&(site, _)| site == venue));
            c.restore(&c.encode()?)?;
        }
        Ok(())
    }
    #[test]
    fn spectators_eat_from_the_connected_stall() -> Result<(), String> {
        let mut c = City::neighborhood_match([36, 12, 16, 30, 24])?;
        let arena = c.next_arena(None).unwrap();
        let shop = tile(50, 47).unwrap();
        let mut e = std::mem::take(&mut c.world.economy);
        let mut guests = e.residents.clone();
        guests.retain(|_, r| r.target == Some(arena));
        assert!(guests.len() > 1);
        e.stock.insert(shop, 13);
        let mut unstaffed = guests.clone();
        for who in c.world.services.sites[&arena].crew() {
            unstaffed.remove(who);
        }
        assert!(e.life.dining(&unstaffed, &c, &mut e.stock).is_empty());
        assert_eq!(e.stock[&shop], 13);
        let diners = e.life.dining(&guests, &c, &mut e.stock);
        assert_eq!(diners.values().sum::<u32>(), 1);
        assert_eq!(e.stock[&shop], 12);
        assert_eq!(e.life.ledgers[&arena].meals, 1);
        e.stock.insert(shop, 24);
        c.world.services.sites.get_mut(&arena).unwrap().staff = 0;
        assert!(e.life.dining(&guests, &c, &mut e.stock).is_empty());
        Ok(())
    }

    #[test]
    fn dinner_debits_one_portion_per_guest_and_respects_grocery_reserve() {
        let mut c = evening();
        while c.minute() < 1246 {
            c.step();
        }
        assert_eq!(c.next_arena(None), None);
        let arena = c.venue_ids()[0];
        let guests = c.venue_attendance(arena);
        assert!(guests > 0);
        let mut e = std::mem::take(&mut c.world.economy);
        e.stock.insert(arena, 13);
        let served = e.life.dining(&e.residents, &c, &mut e.stock);
        assert_eq!(served.values().sum::<u32>(), 1);
        assert_eq!(e.stock[&arena], 12);
        assert_eq!(e.life.ledgers[&arena].meals, 1);
    }

    #[test]
    fn parcel_arrives_once_or_is_recalled_once() {
        let mut life = StreetLife::default();
        life.dispatch(2, 10, 19);
        life.finish(2, true);
        life.finish(2, true);
        life.dispatch(2, 10, 19);
        life.retain(
            &Default::default(),
            &[(19, Commerce)].into(),
            &BTreeMap::new(),
        );
        assert_eq!((life.issued, life.delivered, life.returned), (2, 1, 1));
        assert_eq!(life.ledgers[&19].fixtures, 1);
    }
    #[test]
    fn taproom_booking_holds_each_seat_on_the_walk_to_the_venue() -> Result<(), String> {
        let city = City::living_street([36, 12, 16, 30, 24])?;
        let site = city
            .venue_ids()
            .into_iter()
            .find(|&i| city.taproom(i).is_some())
            .unwrap();
        let life = StreetLife::default();
        let mut booked = BTreeMap::new();
        let places = city.taproom(site).unwrap().capacity();
        for i in 0..places {
            assert_eq!(
                life.choose(i as u64, &[site], &mut booked, &city, Some(site)),
                Some(site)
            );
        }
        assert_eq!(
            life.choose(9999, &[site], &mut booked, &city, Some(site)),
            None
        );
        assert_eq!(booked[&site], places as u32);
        Ok(())
    }
}
