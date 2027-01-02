//! One member per household shops, carrying purchases home. Reservations stay
//! in farm stock until pickup. Demolition writes off stock explicitly.
use super::*;
mod counter;
pub(super) mod farm_gate;
// Floor changes affect trip time, but an upstairs family shares its street's catchment.
pub(super) fn nearby_farm(home: Id, gate: Id) -> bool {
    (home % SIDE).abs_diff(gate % SIDE) + (home % PLANE / SIDE).abs_diff(gate % PLANE / SIDE) <= 24
}
mod daily;
mod gatherings;
mod habits;
mod ledger;
pub mod production;
mod routes;
mod stalls;
fn is_zero(v: &u64) -> bool {
    *v == 0
}
use std::collections::BTreeSet;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Economy {
    #[serde(default, skip_serializing_if = "ledger::Records::empty")]
    pub(super) records: ledger::Records,
    #[serde(default)]
    pub production: production::Production,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_peoples: bool,
    #[serde(default)]
    pub(super) life: venues::StreetLife,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) habits: BTreeMap<u64, habits::Habit>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) guests: BTreeMap<u64, gatherings::Guest>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) learned_crafts: BTreeMap<u64, u8>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) tickets: BTreeMap<u64, counter::Ticket>,
    pub relief: Relief,
    pub short_shifts: bool,
    pub shift_harvest: u64,
    pub residents: BTreeMap<u64, Resident>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) exchange_desks: BTreeMap<Id, u8>,
    pub deliveries: BTreeMap<Id, Delivery>,
    pub stock: BTreeMap<Id, u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub realm_in: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub realm_out: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub spares: u64,
    #[serde(default)]
    pub tool_use: [u8; 7],
    pub produced: u64,
    pub received: u64,
    pub receipts: u64,
    pub consumed: u64,
    pub starter: u64,
    pub lost: u64,
    pub tools: u64,
    pub repairs: u64,
    pub(super) next_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resident {
    /// Ancestry mask in PEOPLES order. Address and culture can change independently.
    pub ancestry: u8,
    pub home: Id,
    pub job: Option<Id>,
    pub at: Id,
    pub next: Id,
    pub shopping: bool,
    pub target: Option<Id>,
    pub blocked: bool,
    pub basket: u32,
    pub leisure: bool,
    pub leisure_day: u64,
    pub leisure_visits: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    pub farm: Id,
    pub market: Id,
    pub at: Id,
    pub next: Id,
    pub cargo: u32,
    pub blocked: bool,
    pub picked: bool,
}

impl Resident {
    pub(super) fn founder(origin: Option<&u8>, id: u64) -> u8 {
        match origin {
            Some(1) => 2,
            Some(2) => 4,
            Some(3) if id.is_multiple_of(2) => 2,
            _ => 1,
        }
    }
    pub fn heritage(&self) -> &'static str {
        heritage_label(self.ancestry)
    }
}

// Business opening routines and street movement use one timetable. Short
// shifts keep the evening closing crew and let day workers leave earlier.
fn job_hours(site: Id, role: Use, short: bool) -> std::ops::Range<u16> {
    let length = if short { 360 } else { 480 };
    let start = match role {
        Farms => 360,
        Industry => 420,
        School => 480,
        Clinic => 540,
        Commerce => match venues::kind(site) {
            "Bakery" => 360,
            "Brewery" => 420,
            "Pub" | "Tavern" | "Skyball arena" | "Banquet hall" => 1260 - length,
            "Restaurant" | "Inn" => 1200 - length,
            "Tea house" => 600,
            _ => 480,
        },
        _ => 480,
    };
    start..start + length
}
impl City {
    pub fn working_hours(&self, id: u64) -> Option<std::ops::Range<u16>> {
        let e = &self.world.economy;
        let site = e.residents.get(&id)?.job?;
        Some(job_hours(
            site,
            self.world.lots.get(&site)?.kind,
            e.short_shifts,
        ))
    }
    pub fn activity(&self, id: u64) -> &'static str {
        let r = &self.world.economy.residents[&id];
        if self.riding(id) {
            "Visiting another town"
        } else if self.recovering(id) {
            "Recovering"
        } else if self.on_duty(id) {
            "On duty"
        } else if r.blocked {
            "Blocked"
        } else if self.world.economy.life.shipment(id).is_some() {
            "Delivering furnishings"
        } else if r.basket > 0 {
            "Taking food home"
        } else if r.shopping
            && r.target
                .is_some_and(|t| self.world.lots.get(&t).is_some_and(|l| l.kind == Farms))
        {
            "Collecting food at a farm"
        } else if r.shopping {
            "Shopping"
        } else if let Some((site, service)) = r.target.and_then(|t| {
            self.world
                .services
                .sites
                .get(&t)
                .filter(|s| !s.kind.is_sport())
                .map(|s| (t, s))
        }) {
            if self.civic_guest(id, site) {
                return if r.at == r.next && self.service_road(site) == Some(r.at) {
                    self.guest_task(id, service.kind)
                } else {
                    "To a civic gathering"
                };
            }
            if r.at == r.next && self.service_road(site) == Some(r.at) {
                service.kind.task()
            } else {
                "To civic work"
            }
        } else if r.target == Some(r.home) {
            "Going home"
        } else if r.leisure {
            if r.at == r.next {
                if let Some(s) = r.target.and_then(|i| self.sport_at(i)) {
                    if !s.live(self.day(), self.minute()) {
                        return "Watching practice";
                    }
                    return match s {
                        sports::Sport::Skyball => "Watching Skyball",
                        sports::Sport::Rune => "Watching rune capture",
                        sports::Sport::Moonbow => "Watching archery",
                        sports::Sport::Craft => "Watching craft trials",
                        sports::Sport::Drake => "Watching drake racing",
                    };
                }
                match r.target.map(|id| self.venue_kind(id)) {
                    Some("Restaurant" | "Inn") => "Dining out",
                    Some("Tea house") => "Sharing tea",
                    Some("Banquet hall") => "Dancing",
                    _ => "Socializing",
                }
            } else {
                "Going out"
            }
        } else if r
            .target
            .is_some_and(|t| self.world.lots.get(&t).is_some_and(|l| l.kind == Homes))
        {
            if r.at == r.next {
                "Visiting neighbors"
            } else {
                "To a neighbor"
            }
        } else if r.job.is_none()
            && r.target
                .is_some_and(|t| self.world.lots.get(&t).is_some_and(|l| l.kind == School))
        {
            if r.at == r.next && r.target.and_then(|t| self.door(t)) == Some(r.at) {
                "Studying"
            } else {
                "To school"
            }
        } else if r.target.is_some() {
            if r.at == r.next {
                match r
                    .job
                    .filter(|j| self.world.lots[j].kind == Commerce)
                    .map(venues::kind)
                {
                    Some("Bakery") => "Baking bread",
                    Some("Restaurant") => "Serving meals",
                    Some("Tavern" | "Pub") => "Tending bar",
                    Some("Skyball arena") => "Running the arena",
                    Some("Inn") => "Welcoming guests",
                    _ => "Working",
                }
            } else {
                "To work"
            }
        } else if !(360..1320).contains(&self.minute()) {
            "Sleeping"
        } else {
            "At home"
        }
    }
}
// Workforce capacity lives for one roster pass. Dense storage keeps large
// city hiring proportional to workers and plots, without allocating a map
// of every possible plot address for a small village.
#[derive(Clone, Copy, Default)]
struct Posts {
    left: u8,
    extra: u8,
}
enum Roster {
    Dense(Vec<Posts>),
    Sparse(BTreeMap<Id, Posts>),
}
impl Roster {
    fn extra(&self, id: Id) -> u8 {
        match self {
            Self::Dense(v) => v[id as usize].extra,
            Self::Sparse(m) => m[&id].extra,
        }
    }
    fn at(&mut self, id: Id) -> &mut Posts {
        match self {
            Self::Dense(v) => &mut v[id as usize],
            Self::Sparse(m) => m.entry(id).or_default(),
        }
    }
}
impl Economy {
    pub fn conserved(&self) -> bool {
        let stored = self.stock.values().map(|&n| n as u128).sum::<u128>();
        let carried = self
            .guests
            .values()
            .filter(|g| g.meal && !g.arrived)
            .count() as u128
            + self
                .residents
                .values()
                .map(|r| r.basket as u128)
                .sum::<u128>();
        let freight = self
            .deliveries
            .values()
            .filter(|d| d.picked)
            .map(|d| d.cargo as u128)
            .sum::<u128>();
        self.starter as u128
            + self.produced as u128
            + u128::from(self.production.shared_meals)
            + self.relief.imported as u128
            + self.realm_in as u128
            == self.realm_out as u128
                + u128::from(self.relief.reserve)
                + stored
                + carried
                + freight
                + self.consumed as u128
                + self.lost as u128
    }
}

impl City {
    pub fn hungry(&self, home: Id) -> bool {
        self.world
            .economy
            .stock
            .get(&home)
            .is_some_and(|&n| n < self.family(home).0)
    }
    pub fn staffed(&self, id: Id) -> bool {
        self.world
            .economy
            .residents
            .values()
            .any(|r| r.job == Some(id))
    }
    pub fn cancel_delivery(&mut self, farm: Id) -> bool {
        let loads = &mut self.world.economy.deliveries;
        if loads.get(&farm).is_some_and(|d| !d.picked) {
            loads.remove(&farm);
            true
        } else {
            false
        }
    }

    // A removed road under a carrier strands it until that tile is restored.
    fn hop(&self, from: Id, to: Id, freight: bool) -> Option<Id> {
        self.route_step(from, self.door(to)?, freight)
    }
    pub fn route_step(&self, from: Id, end: Id, freight: bool) -> Option<Id> {
        let net = if freight {
            &self.freight_net
        } else {
            &self.network
        };
        if from >= SIZE
            || end >= SIZE
            || net[from as usize] == SIZE
            || net[from as usize] != net[end as usize]
        {
            return None;
        }
        if from == end {
            return Some(end);
        }
        // Lift power and stair access can change independently of network labels.
        if if freight {
            self.world.strata.lifts.is_empty()
        } else {
            self.world.strata.stairs.is_empty()
        } {
            return routes::cached(net, from, end, || self.find_hop(net, from, end, freight));
        }
        self.find_hop(net, from, end, freight)
    }
    fn find_hop(&self, net: &[Id], from: Id, end: Id, freight: bool) -> Option<Id> {
        routes::queue(|queue| {
            queue.push_back(end);
            let mut seen = [0u64; (SIZE as usize).div_ceil(64)];
            let mut visit = |id: Id| {
                let word = &mut seen[usize::from(id) / 64];
                let bit = 1u64 << (id % 64);
                let fresh = (*word & bit) == 0;
                *word |= bit;
                fresh
            };
            visit(end);
            while let Some(i) = queue.pop_front() {
                for n in adjacent(i).chain(self.links(i, freight)) {
                    if n == from {
                        return Some(i);
                    }
                    if net[n as usize] != SIZE && visit(n) {
                        queue.push_back(n)
                    }
                }
            }
            None
        })
    }

    // Pick a nearby inhabited doorway along a connected street. Limit the
    // search to a few local blocks even when the district spans the map.
    fn neighbor_visit(&self, r: &Resident, seed: u64) -> Option<Id> {
        let start = self.door(r.home)?;
        if r.at != start {
            return None;
        }
        let mut path = [SIZE; 8];
        path[0] = start;
        let mut destination = None;
        for i in 1..=4 + (seed % 4) as usize {
            let roads = || {
                adjacent(path[i - 1])
                    .filter(|&n| self.network[n as usize] != SIZE && !path[..i].contains(&n))
            };
            let count = roads().count();
            if count == 0 {
                break;
            }
            let next = roads().nth((seed.rotate_left(i as u32) as usize) % count)?;
            path[i] = next;
            for cell in adjacent(next) {
                let site = self.root(cell);
                if site != r.home
                    && self
                        .world
                        .lots
                        .get(&site)
                        .is_some_and(|l| l.kind == Homes && l.built())
                    && self.door(site) == Some(next)
                {
                    destination = Some(site);
                    break;
                }
            }
        }
        destination
    }

    pub fn sync_economy(&mut self) {
        self.run_economy(false)
    }
    pub fn advance_economy(&mut self) {
        self.run_economy(true)
    }
    fn run_economy(&mut self, advance: bool) {
        if advance {
            self.sample_rest();
        }
        let rounds: BTreeMap<_, _> = self
            .world
            .castle
            .estates
            .keys()
            .filter_map(|&k| Some((k, self.estate_round(k)?)))
            .collect();
        let mut e = std::mem::take(&mut self.world.economy);
        let properties = self.property_index(e.residents.len() >= 256);
        let sites = &properties.sites;
        let fronts = &properties.fronts;
        let dwelling_count = properties.dwellings;
        let built_arenas = self
            .world
            .services
            .sites
            .keys()
            .copied()
            .filter(|&id| self.sport_at(id).is_some())
            .collect::<std::collections::BTreeSet<_>>();
        let arenas = built_arenas
            .iter()
            .copied()
            .filter(|&id| self.sport_open(id))
            .collect::<std::collections::BTreeSet<_>>();
        if !advance {
            // Only edits remove sites. New lots and demographic changes are handled
            // below or by their explicit rebuild, not by rescanning every registry each tick.
            self.world.society.displaced(
                &mut self.world.finance,
                &self.world.careers,
                &e,
                sites,
                &self.world.crises.recovery,
            );
            self.world.textiles.cleanup(sites);
            self.world.rites.retain_sites(sites);
            self.world.enterprises.retain_sites(sites);
            self.world.society.retain_sites(sites);
            e.records.retire_missing(self);
            e.production.retain(sites);
            e.learned_crafts
                .retain(|who, _| e.residents.contains_key(who));
            e.stock.retain(|id, n| {
                if sites.contains_key(id) {
                    true
                } else {
                    e.lost += u64::from(*n);
                    false
                }
            });
            e.residents.retain(|_, r| {
                if sites.get(&r.home) == Some(&Homes) {
                    true
                } else {
                    e.lost += u64::from(r.basket);
                    false
                }
            });
            self.world.society.retain_population(&e, sites);
            e.life.retain(&built_arenas, sites, &e.residents);
            e.habits.retain(|id, h| {
                h.retain_site(sites);
                e.residents.contains_key(id)
            });
        }
        let mut heads = BTreeMap::new();
        for (&id, r) in &e.residents {
            // Keep an active trip, but let another resident shop while
            // the usual buyer is wounded or serving on duty.
            let head = heads.entry(r.home).or_insert(id);
            if *head != id
                && (r.shopping
                    || self.on_duty(*head)
                    || self
                        .live_age(*head)
                        .is_some_and(|age| age < 4 * lives::YEAR))
                && !self.on_duty(id)
                && self.can_work(id, r.ancestry)
            {
                *head = id;
            }
        }
        let meal = advance && self.world.ticks.is_multiple_of(MEAL_INTERVAL);
        if meal {
            e.relief.missed = 0;
            // Movement for this tick ends at next. A basket reaching the
            // front door at serving time is available before we count needs.
            for r in e.residents.values_mut() {
                if r.basket > 0 && r.target == Some(r.home) && self.door(r.home) == Some(r.next) {
                    *e.stock.get_mut(&r.home).unwrap() += std::mem::take(&mut r.basket);
                }
            }
        }
        let entrance = |city: &City, id: Id| {
            let Some(&front) = fronts.get(id as usize).filter(|&&v| v != SIZE) else {
                return city.door(id);
            };
            (city.network[front as usize] != SIZE).then_some(front)
        };
        let network_for =
            |city: &City, id| entrance(city, id).map(|road| city.network[road as usize]);
        let mut jobs = BTreeMap::<Id, Vec<Id>>::new();
        let mut openings = Vec::new();
        if self.world.society.awaiting() {
            openings = sites
                .iter()
                .filter(|(h, k)| **k == Homes && !heads.contains_key(h))
                .map(|(&h, _)| h)
                .collect();
            openings.sort_by_key(|&h| std::cmp::Reverse(self.appeal(h)));
        }
        // Allocate new resident slots in the same order as normal enrollment.
        let mut first = e.next_id + 1;
        let mut slots = BTreeMap::new();
        let mut roots = BTreeMap::new();
        for &h in &openings {
            if !self.world.society.awaiting() {
                break;
            }
            let rule = self.zone_rule(h);
            let spaces = self.household_limit(h);
            if !self.world.society.resettle(
                h,
                rule,
                spaces,
                first,
                &mut roots,
                &mut self.world.careers,
            ) {
                continue;
            }
            if let Some(&root) = roots.get(&first) {
                self.world.origins.insert(h, peoples::local_style(root));
            }
            slots.insert(h, first);
            first += u64::from(self.family(h).0);
        }
        e.next_id = first - 1;
        // Complete moves before either address is counted for a meal.
        if dwelling_count > heads.len() + slots.len() && self.world.society.has_births() {
            for (&h, &kind) in sites {
                if kind == Homes && !heads.contains_key(&h) && !slots.contains_key(&h) {
                    if let Some(id) = self.first_lease(h, &mut e, &heads) {
                        heads.insert(h, id);
                    }
                }
            }
        }
        let mut dining = if meal {
            e.life.dining(&e.residents, self, &mut e.stock)
        } else {
            BTreeMap::new()
        };
        // As with fronts, keep direct address lookups only for large towns.
        // Household size and buyer are fixed after admissions for this pass.
        let mut households = vec![(0u64, 0u32); fronts.len()];
        for (&id, &kind) in sites {
            if kind == Homes {
                let mut count = self.family(id).0;
                if let std::collections::btree_map::Entry::Vacant(slot) = heads.entry(id) {
                    let at = self.world.plots[&id].front;
                    let mut provisions = None;
                    if !slots.contains_key(&id) && self.world.camp.is_some() {
                        let owner = self
                            .world
                            .works
                            .as_mut()
                            .and_then(|w| w.handovers.remove(&id));
                        let limit = self.household_limit(id);
                        let rule = self.zone_rule(id);
                        if let Some((family, food)) = self
                            .world
                            .camp
                            .as_mut()
                            .and_then(|c| c.move_reserved(limit, rule, owner))
                        {
                            count = family.len() as u32;
                            self.world.society.grown_family(id, count);
                            slots.insert(id, family[0].0);
                            for (rid, p) in family {
                                self.world.society.founder_age(rid, p.age_days);
                                roots.insert(rid, p.ancestry);
                            }
                            if owner.is_some() && !self.world.finance.leases.contains_key(&id) {
                                let day = self.day();
                                let plot = self.world.plots[&id];
                                if let Some(m) = self.world.finance.housing.as_mut() {
                                    m.owner_build(
                                        id,
                                        day,
                                        u32::from(plot.width) * u32::from(plot.depth),
                                    );
                                }
                            }
                            provisions = Some(food);
                        }
                    }
                    let start = slots.get(&id).copied().unwrap_or_else(|| {
                        let next = e.next_id + 1;
                        e.next_id += u64::from(count);
                        next
                    });
                    slot.insert(start);
                    let meals = provisions.unwrap_or(count);
                    e.stock.insert(id, meals);
                    e.starter += u64::from(meals);
                    for rid in start..start + u64::from(count) {
                        e.residents.insert(
                            rid,
                            Resident {
                                home: id,
                                ancestry: roots
                                    .remove(&rid)
                                    .unwrap_or_else(|| self.arriving_roots(id, rid, e.all_peoples)),
                                at,
                                next: at,
                                job: None,
                                target: None,
                                shopping: false,
                                blocked: false,
                                basket: 0,
                                leisure: false,
                                leisure_day: 0,
                                leisure_visits: 0,
                            },
                        );
                    }
                }
                if !households.is_empty() {
                    households[id as usize] = (heads[&id], count);
                }
                if meal {
                    let n = e.stock.get_mut(&id).unwrap();
                    let away = dining.remove(&id).unwrap_or_default();
                    let here = (*n).min(count - away);
                    *n -= here;
                    let meals = here + away;
                    e.consumed += u64::from(meals);
                    let meals = if count > meals
                        && e.relief.reserve > 0
                        && (self.world.crises.ongoing()
                            || self.world.crises.famine()
                            || !self.world.crises.recovery.sites.is_empty())
                    {
                        meals + e.ration(count - meals)
                    } else {
                        meals
                    };
                    if count > meals {
                        if e.relief.missed == 0 {
                            e.relief.last_shortage.clear();
                            e.relief.shortage_tick = self.world.ticks;
                        }
                        e.relief.last_shortage.insert(id, count - meals);
                        e.relief.missed += count - meals;
                    }
                    self.world.society.note_meal(id, count, meals);
                }
            } else if self.world.society.open(id) && self.world.enterprises.open(id) {
                if let Some(d) = network_for(self, id) {
                    jobs.entry(d).or_default().push(id);
                }
            }
        }
        let household_size = |city: &City, home: Id| {
            households
                .get(home as usize)
                .map_or_else(|| city.family(home).0, |&(_, count)| count)
        };
        let buyer = |home: Id| {
            households
                .get(home as usize)
                .map_or_else(|| heads[&home], |&(id, _)| id)
        };
        for list in jobs.values_mut() {
            list.sort_by_cached_key(|id| std::cmp::Reverse((sites[id].service(), *id)));
        }
        // Retain workers in existing jobs whenever their positions still fit
        // the local workforce, giving food production and trade first call.
        let mut active = BTreeSet::new();
        // The resident roster stays fixed across all three allocation passes.
        // Resolve age, duty and home network once, in stable resident order.
        let protected = self.world.enterprises.hiring.then(|| {
            let mut workers = self.estate_workers();
            workers.extend(
                self.world
                    .services
                    .sites
                    .values()
                    .flat_map(|site| site.workers.iter().copied()),
            );
            workers
        });
        let mut districts = Vec::with_capacity(e.residents.len());
        // No resident or age changes between hiring and movement.
        let eligibility = workers::ordered(e.residents.iter(), 1536, |(&id, r)| {
            let age = self.live_age(id);
            let adult = age.is_none_or(|a| a >= lives::span(r.ancestry).grown);
            let duty = self.on_duty(id);
            let toddler = age.is_some_and(|a| a < 4 * lives::YEAR);
            let district = if adult
                && !duty
                && !protected
                    .as_ref()
                    .is_some_and(|workers| workers.contains(&id))
            {
                network_for(self, r.home)
            } else {
                None
            };
            (adult, toddler, duty, district)
        });
        for &(_, _, _, district) in &eligibility {
            districts.push(district);
            if let Some(job) = district.and_then(|d| jobs.get_mut(&d)?.pop()) {
                active.insert(job);
            }
        }
        // Assign a first post to each active site before filling further rounds.
        // Only districts with spare adults can open extra positions.
        let mut roster = if fronts.is_empty() {
            Roster::Sparse(BTreeMap::new())
        } else {
            Roster::Dense(vec![Posts::default(); fronts.len()])
        };
        for &j in &active {
            roster.at(j).left = 1;
        }
        if self.world.enterprises.hiring {
            let mut spare = BTreeMap::<Id, usize>::new();
            for &d in districts.iter().flatten() {
                *spare.entry(d).or_default() += 1;
            }
            let mut sites = Vec::new();
            for &j in &active {
                let d = network_for(self, j).unwrap();
                *spare.get_mut(&d).unwrap() -= 1;
                let limit = self.job_limit(j);
                if limit > 1 {
                    sites.push((j, d, limit));
                }
            }
            // First posts are protected. In each subsequent hiring round
            // the highest offers get first choice of scarce district labour.
            if self.world.finance.market.is_some() {
                sites.sort_by_cached_key(|&(j, _, _)| {
                    let wage = self
                        .world
                        .enterprises
                        .base_wage(j, self.world.lots[&j].kind);
                    std::cmp::Reverse(wage + self.world.finance.firms[&j].bid)
                });
            }
            for n in 1..24 {
                sites.retain(|&(j, d, limit)| {
                    let left = spare.get_mut(&d).unwrap();
                    if *left == 0 || n >= limit {
                        return false;
                    }
                    *left -= 1;
                    let posts = roster.at(j);
                    posts.left += 1;
                    posts.extra += 1;
                    true
                });
                if sites.is_empty() {
                    break;
                }
            }
        }
        for (r, &district) in e.residents.values_mut().zip(&districts) {
            if district.is_none() {
                r.job = None;
                continue;
            }
            r.job = r.job.filter(|&j| {
                let posts = roster.at(j);
                if posts.left == 0 || network_for(self, j) != district {
                    return false;
                }
                posts.left -= 1;
                true
            });
        }
        jobs.clear();
        // Active is ordered by plot. Repeating remaining posts here preserves
        // the original district order without another sort.
        for &job in &active {
            let n = roster.at(job).left;
            if n > 0 {
                jobs.entry(network_for(self, job).unwrap())
                    .or_default()
                    .extend(std::iter::repeat_n(job, usize::from(n)));
            }
        }
        // After incumbents, give one available job per struggling household
        // before the ordinary queue. Existing district and funding limits apply.
        if !jobs.is_empty() && self.world.enterprises.hiring && self.world.finance.market.is_some()
        {
            let mut helped = BTreeSet::new();
            for (r, district) in e.residents.values_mut().zip(&districts) {
                if r.job.is_none()
                    && (self.world.wealth.needs_work(r.home) || self.world.society.rehiring(r.home))
                    && !helped.contains(&r.home)
                {
                    r.job = district.and_then(|d| jobs.get_mut(&d)?.pop());
                    if r.job.is_some() {
                        helped.insert(r.home);
                    }
                }
            }
        }
        for (r, district) in e.residents.values_mut().zip(districts) {
            if r.job.is_none() {
                r.job = district.and_then(|d| jobs.get_mut(&d)?.pop());
            }
        }
        // Match on the first live midnight, before apprentices accrue
        // practice, and at the start of each following work week.
        if advance && self.world.ticks % (7 * 720) == 480 {
            self.exchange_posts(&mut e);
        }
        // Capacity was capped by eligible workers in each district. Every
        // post is filled, and the weekly exchange only swaps incumbents.
        debug_assert!(jobs.values().all(Vec::is_empty));
        let mut markets = BTreeMap::<Id, Vec<Id>>::new();
        let crop = self.crop_percent();
        let mut mouths = BTreeMap::<Id, u32>::new();
        let mut attending = BTreeSet::new();
        let mut needs = BTreeMap::<Id, [u32; 2]>::new();
        for (&id, r) in &e.residents {
            // Home food and baskets are fixed between meals and freight.
            // Count each pantry in its walking district only once.
            if advance && buyer(r.home) == id {
                if let Some(net) = network_for(self, r.home) {
                    let held = e.stock[&r.home] + if self.on_duty(id) { 0 } else { r.basket };
                    let count = household_size(self, r.home);
                    let row = needs.entry(net).or_default();
                    row[0] += count.saturating_sub(held);
                    row[1] += (2 * count).saturating_sub(held);
                }
            }
            if let Some(net) = entrance(self, r.home)
                .map(|d| self.freight_net[d as usize])
                .filter(|&d| d != SIZE)
            {
                *mouths.entry(net).or_default() += 1;
            }
            let Some(job) = r.job else {
                continue;
            };
            if r.target == Some(job)
                && !r.blocked
                && !r.shopping
                && !r.leisure
                && r.at == r.next
                && entrance(self, job) == Some(r.at)
                && matches!(sites[&job], Farms | Industry | Commerce)
                && job_hours(job, sites[&job], e.short_shifts).contains(&self.minute())
            {
                attending.insert(job);
            }
        }
        let mut farms = BTreeMap::<Id, Vec<Id>>::new();
        // Each farm draws only on its own banked labour, storage and land.
        // Publish completed harvests in plot order before commissioning repairs.
        let output = workers::ordered(active.iter(), 384, |&id| {
            let district = network_for(self, id).unwrap();
            let kind = sites[&id];
            if kind != Farms {
                return (id, district, kind, 0, 0);
            }
            let n = e.stock.get(&id).copied().unwrap_or_default();
            let mut tended = e.production.tended.get(&id).copied().unwrap_or_default();
            if !self.field_ready(&e.production, id) {
                return (id, district, kind, 0, 0);
            }
            let staffed = attending.contains(&id);
            if advance && staffed {
                tended = tended.saturating_add(6).min(720);
            }
            if !advance || tended == 0 {
                return (id, district, kind, tended, 0);
            }
            let limit = self.storage_limit(district) + self.world.enterprises.storage_bonus(id);
            if n >= limit {
                return (id, district, kind, tended, 0);
            }
            let rush = n < 12
                && staffed
                && self
                    .freight_district(id)
                    .and_then(|net| mouths.get(&net))
                    .is_some_and(|&people| people > 36);
            let collected = 1 + u16::from(rush);
            let base = if self.operator(id) == 1 || floor(id) == 1 {
                100
            } else {
                self.crop_rate()
            };
            let extra = u64::from(roster.extra(id));
            let fields = u64::from(self.business_stage(id).0 / 2);
            let rate = (base + base * (extra + fields).min(10) / 10) * u64::from(crop) / 100;
            let phase = (self.world.ticks % 100 * 37 + u64::from(id) * 13) % 100;
            let rate = e.production.crop_share(id, rate * u64::from(collected));
            let units = rate / 100 + u64::from(phase < rate % 100);
            let harvest =
                (units as u32 * (1 + u32::from(self.world.ambitions.agriculture()))).min(limit - n);
            (id, district, kind, tended - collected, harvest)
        });
        for (id, district, kind, tended, harvest) in output {
            match kind {
                Commerce => markets.entry(district).or_default().push(id),
                Farms => {
                    farms.entry(district).or_default().push(id);
                    e.production.tended.insert(id, tended);
                    *e.stock.entry(id).or_default() += harvest;
                    e.produced += u64::from(harvest);
                }
                _ => {}
            }
        }
        if advance && self.world.ticks.is_multiple_of(24) {
            self.materials(&active, &e);
            for &id in &active {
                if crop == 0
                    || sites[&id] != Industry
                    || self.extraction(id)
                    || !attending.contains(&id)
                {
                    continue;
                }
                if let Some(local) = farms.get(&network_for(self, id).unwrap()) {
                    // A workshop commissions one repair kit every 24 ticks. A repaired
                    // harvester recovers three additional meals, subject to storage space.
                    let craft = self.district_effect(
                        network_for(self, id).unwrap(),
                        services::Kind::Guild,
                        2,
                    );
                    let kits = 1 + specialties::distributed(
                        1,
                        u64::from(craft),
                        self.world.ticks / 24 + u64::from(id),
                    );
                    let kits = kits
                        + (u64::from(roster.at(id).extra)
                            + u64::from(self.business_stage(id).0 / 2))
                            / 3;
                    for _ in 0..kits {
                        let farm = local[(e.repairs % local.len() as u64) as usize];

                        let stock = e.stock.get_mut(&farm).unwrap();
                        let yield_bonus = 3
                            + 2 * u32::from(self.world.cultures.benefit(1))
                            + u32::from(self.world.ambitions.metallurgy())
                            + u32::from(self.world.ambitions.wonder());
                        let yield_bonus = yield_bonus * crop / 100
                            * u32::from(
                                attending.contains(&farm) && self.field_ready(&e.production, farm),
                            );
                        if *stock
                            <= self.storage_limit(network_for(self, farm).unwrap()) - yield_bonus
                        {
                            e.tools += 1;
                            e.repairs += 1;
                            *stock += yield_bonus;
                            e.produced += u64::from(yield_bonus);
                        }
                    }
                }
            }
        }
        let mut depots = BTreeMap::<Id, Vec<Id>>::new();
        for &id in markets.values().flatten() {
            if let Some(key) = self.freight_district(id) {
                depots.entry(key).or_default().push(id);
            }
        }
        let direct = self.world.works.is_some();
        let received = e.received;
        self.freight(&mut e, sites, &active, &depots, advance, &needs);
        if meal {
            self.order_food(&mut e, &heads, &markets);
        }
        // Leave a first serving for other families before buying reserves.
        // Count demand already walking to each market. This is a shopping
        // estimate, never a transfer: meals leave the ledger only on pickup.
        let mut expected = BTreeMap::<Id, u32>::new();
        let relief_ordered = e.relief.ordered;
        let allowance = |home: Id, stock: &BTreeMap<Id, u32>| {
            let count = household_size(self, home);
            if relief_ordered > 0
                || network_for(self, home)
                    .and_then(|d| needs.get(&d))
                    .is_some_and(|row| row[0] > 0)
            {
                count.saturating_sub(stock[&home])
            } else {
                (count * 2).saturating_sub(stock[&home])
            }
        };
        if advance {
            for r in e.residents.values().filter(|r| r.shopping) {
                if let Some(t) = r.target.filter(|&t| t != r.home) {
                    *expected.entry(t).or_default() += allowance(r.home, &e.stock);
                }
            }
        }
        // Keep household shoppers available. Other unassigned residents can
        // visit before the evening market opens, then head back for supper.
        // Grocery orders can be collected outside social hours. Opening the
        // bar and patio, however, requires an actual serving crew at work.
        let mut social_markets = markets.clone();
        for shops in social_markets.values_mut() {
            shops.retain(|id| self.taproom(*id).is_none() || attending.contains(id));
        }
        let evening = if e.short_shifts { 960 } else { 1080 };
        let mut later = BTreeMap::new();
        let mut events = BTreeMap::<Id, Vec<Id>>::new();
        let mut practice = BTreeMap::<Id, Vec<Id>>::new();
        for &id in &arenas {
            let sport = self.sport_at(id).unwrap();
            if let Some(net) = network_for(self, id) {
                if sport.live(self.day(), self.minute())
                    && e.life.admitting(id, sport, self.day(), self.minute())
                {
                    events.entry(net).or_default().push(id);
                } else if sport.next_day(self.day(), 0) == self.day()
                    && self.minute() < sport.schedule().1
                {
                    later.insert(net, sport);
                } else if sport.next_day(self.day(), 0) != self.day()
                    && (1080..1200).contains(&self.minute())
                {
                    practice.entry(net).or_default().push(id);
                }
            }
        }
        let outings = (evening..1200).contains(&self.minute());
        let mut booked = BTreeMap::new();
        let mut arrivals = Vec::new();
        let mut plans = BTreeMap::new();
        let mut gathered = Vec::new();
        if advance && (outings || !events.is_empty()) {
            for t in e
                .residents
                .values()
                .filter(|r| r.leisure)
                .filter_map(|r| r.target)
            {
                *booked.entry(t).or_default() += 1;
            }
        }
        // Hold a physical place through the outward journey and lesson.
        // Public coverage (school places per district) remains a separate measure.
        let mut classrooms = BTreeMap::<Id, Vec<(Id, u8)>>::new();
        if (470..900).contains(&self.minute()) {
            for &site in &active {
                if sites[&site] == School {
                    let visitors = e.exchange_desks.get(&site).copied().unwrap_or(0);
                    let seats = self.classroom_desks(site).saturating_sub(visitors);
                    if let Some(d) = network_for(self, site) {
                        classrooms.entry(d).or_default().push((site, seats));
                    }
                }
            }
        }

        // Build the address list once per tick. This roster belongs to the
        // service simulation, not the private employers or the payroll ledger.
        let mut public_shifts = BTreeMap::new();
        let mut night_workers = BTreeSet::new();
        for (&site, service) in &self.world.services.sites {
            if service.progress != 6
                || service.staffing == 2
                || self.world.budgets.service(service.kind) == 0
            {
                continue;
            }
            let Some(gate) = self.service_road(site) else {
                continue;
            };
            for (slot, &worker) in service.crew().iter().enumerate() {
                if service.kind == services::Kind::Shelter {
                    night_workers.insert(worker);
                }
                let event = self.sport_at(site).is_some_and(|sport| {
                    let (_, start, end) = sport.schedule();
                    sport.next_day(self.day(), 0) == self.day()
                        && (start.saturating_sub(120)..end).contains(&self.minute())
                });
                if event || service.kind.shift(slot, self.minute()) {
                    public_shifts.insert(worker, (site, gate));
                }
            }
        }

        for (&root, estate) in &self.world.castle.estates {
            if estate.kind == CastleKind::Keep {
                if let Some(&who) = estate.workers.first() {
                    night_workers.insert(who);
                }
                if let Some(&(who, goal)) = rounds.get(&root) {
                    night_workers.insert(who);
                    public_shifts.insert(who, (root, goal));
                }
            } else if (480..1020).contains(&self.minute()) {
                if let Some(door) = self.estate_road(root) {
                    for &who in &estate.workers {
                        public_shifts.insert(who, (root, door));
                    }
                }
            }
        }
        e.life.call_teams(self, &e, &arenas, &mut public_shifts);
        let estate_staff = self.estate_workers();
        self.plan_sessions(&mut e, advance, &heads, &estate_staff);
        if advance {
            self.invite_founders(&mut e);
        }
        // Reserve scarce stock and seats in resident order. Only disjoint
        // next-edge calculations are safe to defer until decisions finish.
        let mut journeys = Vec::new();
        debug_assert_eq!(e.residents.len(), eligibility.len());
        for ((&id, r), (adult, toddler, duty, _)) in e.residents.iter_mut().zip(eligibility) {
            if self.riding(id) {
                continue;
            }
            let home = r.home;
            if advance {
                r.at = r.next
            }
            let shipment = e.life.shipment(id);
            if shipment.is_none() && !duty && e.production.delivery_step(self, id, r, advance) {
                continue;
            }
            // Workshops send one parcel at shift end with a non-shopping worker.
            // Interrupted consignments return to the maker without creating another item.
            if let Some((maker, dest)) = shipment {
                let connected = active.contains(&dest)
                    && r.job == Some(maker)
                    && network_for(self, dest) == network_for(self, home)
                    && !duty
                    && !r.shopping;
                if connected && advance && entrance(self, dest) == Some(r.at) {
                    e.life.finish(id, true);
                    r.target = Some(home);
                } else if let Some(next) = connected
                    .then(|| self.route_step(r.at, entrance(self, dest)?, false))
                    .flatten()
                {
                    r.blocked = false;
                    r.next = next;
                    continue;
                } else {
                    e.life.finish(id, false);
                    r.target = Some(home);
                }
            }
            if duty {
                r.target = None;
                r.shopping = false;
                r.leisure = false;
                if advance {
                    r.next = r.at;
                }
                continue;
            }
            if r.basket > 0 && !r.shopping {
                // Duty interrupted a return trip. The food is still carried.
                r.target = Some(home);
                r.shopping = true;
                r.leisure = false;
            }
            // Toddlers cannot set out on solo social visits or buy their
            // household's groceries. Finish any already-carried food first.
            if !r.shopping && toddler {
                let gate = entrance(self, home);
                r.leisure = false;
                r.target = (gate != Some(r.at)).then_some(home);
                let next = gate.and_then(|to| self.route_step(r.at, to, false));
                r.blocked = r.target.is_some() && next.is_none();
                r.next = next.unwrap_or(r.at);
                continue;
            }

            if let Some(&(site, gate)) = public_shifts
                .get(&id)
                .filter(|&&(s, _)| arenas.contains(&s))
            {
                if !r.shopping && r.basket == 0 {
                    r.target = Some(site);
                    r.leisure = false;
                    let step = self.route_step(r.at, gate, false);
                    r.next = step.unwrap_or(r.at);
                    r.blocked = step.is_none();
                    continue;
                }
            }
            // Off-duty night staff need an uninterrupted return and daytime sleep.
            if night_workers.contains(&id)
                && (360..870).contains(&self.minute())
                && !r.shopping
                && r.basket == 0
            {
                let gate = entrance(self, home);
                r.target = (gate != Some(r.at)).then_some(home);
                r.leisure = false;
                let step = gate.and_then(|to| self.route_step(r.at, to, false));
                r.blocked = r.target.is_some() && step.is_none();
                r.next = step.unwrap_or(r.at);
                continue;
            }
            // Leave the usual shopper available when the household is low.
            // Invalid or ended shifts fall through to the ordinary return trip.
            if r.job.is_none()
                && !r.leisure
                && !r.shopping
                && (buyer(home) != id
                    || e.stock[&home]
                        >= household_size(self, home) + u32::from(e.relief.ordered == 0))
            {
                if let Some(&(site, gate)) = public_shifts.get(&id).filter(|&&(site, gate)| {
                    (advance || r.target == Some(site))
                        && network_for(self, home) == Some(self.network[gate as usize])
                }) {
                    r.target = Some(site);
                    let next = self.route_step(r.at, gate, false);
                    r.blocked = next.is_none();
                    r.next = next.unwrap_or(r.at);
                    continue;
                }
            }

            if r.target
                .is_some_and(|t| self.world.castle.estates.contains_key(&t))
            {
                r.target = Some(home);
            }
            if let Some(g) = e.guests.get_mut(&id) {
                if let Some(gate) = self.service_road(g.site) {
                    if let Some(next) = self.route_step(r.at, gate, false) {
                        r.target = Some(g.site);
                        r.next = next;
                        r.blocked = false;
                        if advance && r.at == gate && !g.arrived {
                            g.arrived = true;
                            if g.meal {
                                e.consumed += 1;
                            }
                            let kind = self.world.services.sites[&g.site].kind;
                            e.records.visit(g.site, self.day(), self.minute(), id, None);
                            gathered.push((id, kind));
                        }
                        continue;
                    }
                }
                if e.guests.remove(&id).is_some_and(|g| g.meal && !g.arrived) {
                    e.lost += 1;
                }
            }
            // Keep household supply trips and duty ahead of lessons.
            if !classrooms.is_empty()
                && r.job.is_none()
                && !r.shopping
                && !r.leisure
                && buyer(home) != id
                && !adult
                && self
                    .live_age(id)
                    .is_some_and(|days| days >= 6 * lives::YEAR)
                && !self.recovering(id)
            {
                if let Some(options) = network_for(self, home).and_then(|d| classrooms.get_mut(&d))
                {
                    if let Some((school, seats)) = options
                        .iter_mut()
                        .filter(|(s, n)| *n > 0 && self.world.civics.get(*s).permits(r.ancestry))
                        .min_by_key(|(s, _)| {
                            (
                                s.abs_diff(home) / PLANE,
                                (s % SIDE).abs_diff(home % SIDE)
                                    + (s % PLANE / SIDE).abs_diff(home % PLANE / SIDE),
                            )
                        })
                    {
                        *seats -= 1;
                        r.target = Some(*school);
                        let next = entrance(self, *school)
                            .and_then(|door| self.route_step(r.at, door, false));
                        r.blocked = next.is_none();
                        r.next = next.unwrap_or(r.at);
                        continue;
                    }
                }
            }
            let visiting = r.target.filter(|&t| {
                t != home && !r.shopping && !r.leisure && sites.get(&t) == Some(&Homes)
            });
            if let Some(t) = visiting {
                if r.job.is_some()
                    || network_for(self, home).is_none()
                    || network_for(self, t) != network_for(self, home)
                    || (advance
                        && (self.minute() >= evening
                            || (entrance(self, t) == Some(r.at)
                                && self.world.ticks.is_multiple_of(3))))
                {
                    r.target = Some(home);
                }
            } else if r.target.is_some_and(|t| {
                t != home
                    && (r.leisure || Some(t) != r.job)
                    && !((r.shopping || r.leisure)
                        && ((active.contains(&t)
                            && (sites[&t] == Commerce
                                || direct && r.shopping && sites[&t] == Farms))
                            || (r.leisure && arenas.contains(&t)))
                        && network_for(self, t) == network_for(self, home))
            }) {
                r.target = Some(home);
                r.leisure = false;
            }
            if advance {
                let minute = self.minute();
                let hours = r
                    .job
                    .map_or(0..0, |j| job_hours(j, sites[&j], e.short_shifts));
                let working = r.job.is_some() && hours.contains(&minute);
                // On the last work tick, take a household share home in the worker's basket.
                if direct && minute == hours.end && !r.shopping && !r.leisure && r.basket == 0 {
                    if let Some(farm) = r.job.filter(|&j| {
                        sites.get(&j) == Some(&Farms)
                            && r.target == Some(j)
                            && entrance(self, j) == Some(r.at)
                    }) {
                        let want = (2 * household_size(self, home))
                            .saturating_sub(e.stock[&home])
                            .min(12);
                        r.basket = farm_gate::collect(&mut e.stock, &e.deliveries, farm, want);
                        if r.basket > 0 {
                            r.target = Some(home);
                            r.shopping = true;
                        }
                    }
                }
                if minute == hours.end
                    && !r.shopping
                    && !r.leisure
                    && (buyer(home) != id || e.stock[&home] >= household_size(self, home))
                {
                    if let Some(j) = r.job.filter(|&j| {
                        sites.get(&j) == Some(&Industry)
                            && r.target == Some(j)
                            && entrance(self, j) == Some(r.at)
                            && !self.extraction(j)
                    }) {
                        if let Some(list) = network_for(self, home).and_then(|d| markets.get(&d)) {
                            let dest = list[id as usize % list.len()];
                            if let Some(next) =
                                entrance(self, dest).and_then(|d| self.route_step(r.at, d, false))
                            {
                                e.life.dispatch(id, j, dest);
                                r.target = Some(dest);
                                r.next = next;
                                r.blocked = false;
                                continue;
                            }
                        }
                    }
                }
                if visiting.is_none()
                    && !r.shopping
                    && r.target.is_some()
                    && r.target != Some(home)
                    && (if r.leisure {
                        self.sport_at(r.target.unwrap()).map_or_else(
                            || !(960..1260).contains(&minute),
                            |s| {
                                working
                                    || if s.next_day(self.day(), 0) == self.day() {
                                        !s.live(self.day(), minute)
                                    } else {
                                        !(1080..1260).contains(&minute)
                                    }
                            },
                        )
                    } else {
                        !working
                    })
                {
                    r.target = Some(home);
                    r.leisure = false;
                }
                if let Some(t) = r.target {
                    if entrance(self, t) == Some(r.at) {
                        if t == home {
                            *e.stock.get_mut(&home).unwrap() += r.basket;
                            r.basket = 0;
                            r.target = None;
                            r.shopping = false;
                        } else if r.leisure {
                            if r.leisure_day != self.day() {
                                arrivals.push((id, home, t));
                                r.leisure_day = self.day();
                                r.leisure_visits = r.leisure_visits.saturating_add(1);
                            }
                        } else if !r.shopping {
                            if sites[&t] == Farms
                                && self.field_ready(&e.production, t)
                                && crop > 0
                                && self
                                    .world
                                    .ticks
                                    .is_multiple_of(if crop == 100 { 4 } else { 8 })
                            {
                                let stock = e.stock.entry(t).or_default();
                                if *stock < self.storage_limit(network_for(self, t).unwrap_or(SIZE))
                                {
                                    *stock += 1;
                                    e.produced += 1;
                                    e.shift_harvest += 1;
                                }
                            }
                        } else {
                            let want = allowance(home, &e.stock);
                            if let Some(queued) = expected.get_mut(&t) {
                                *queued = queued.saturating_sub(want);
                            }
                            r.basket = farm_gate::collect(&mut e.stock, &e.deliveries, t, want);
                            e.records
                                .visit(t, self.day(), self.minute(), id, Some(r.basket));
                            // If a stall sold out, try a second market from
                            // here, without first returning empty-handed.
                            r.shopping = r.basket > 0;
                            r.target = Some(home);
                        }
                    }
                }
                // Stop on the way back from a distant shift or an outing.
                // Do not walk past the market just to start a new round trip.
                // When a new load arrives, a shopper walking across town
                // may now have a quicker route to a fully stocked stall.
                if r.basket == 0 && (!r.shopping || received != e.received) {
                    if buyer(home) == id
                        && e.stock[&home]
                            < household_size(self, home) + u32::from(e.relief.ordered == 0)
                    {
                        let want = allowance(home, &e.stock);
                        let previous = r.target.filter(|&t| r.shopping && t != home);
                        let trip = |m: Id| {
                            let door = self.world.plots[&m].front;
                            let distance = |from: Id| {
                                (door % SIDE).abs_diff(from % SIDE)
                                    + (door % PLANE / SIDE).abs_diff(from % PLANE / SIDE)
                                    + 12 * floor(door).abs_diff(floor(from))
                            };
                            let back = distance(self.world.plots[&home].front);
                            (distance(r.at) + back, back)
                        };
                        let shop = network_for(self, home).filter(|_| want > 0).and_then(|d| {
                            markets
                                .get(&d)
                                .into_iter()
                                .chain(farms.get(&d).filter(|_| direct))
                                .flatten()
                                .copied()
                                .filter_map(|m| {
                                    let spare = farm_gate::available(&e.stock, &e.deliveries, m)
                                        .saturating_sub(
                                            expected.get(&m).copied().unwrap_or_default(),
                                        );
                                    if spare == 0 {
                                        return None;
                                    }
                                    let (length, back) = trip(m);
                                    // Short farm walks work locally. Shops serve the wider district.
                                    let gate = sites[&m] == Farms;
                                    if gate
                                        && r.job != Some(m)
                                        && !nearby_farm(
                                            self.world.plots[&home].front,
                                            self.world.plots[&m].front,
                                        )
                                    {
                                        return None;
                                    }
                                    // Keep the current queue position unless the
                                    // alternative is strictly shorter and covers the order.
                                    if previous
                                        .is_some_and(|old| spare < want || length >= trip(old).0)
                                    {
                                        return None;
                                    }
                                    Some(((spare < want, gate, length, back), m))
                                })
                                .min_by_key(|(rank, _)| *rank)
                                .map(|(_, m)| m)
                        });
                        if let Some(dest) = shop {
                            if let Some(queued) = previous.and_then(|m| expected.get_mut(&m)) {
                                *queued = queued.saturating_sub(want);
                            }
                            *expected.entry(dest).or_default() += want;
                            r.shopping = true;
                            r.leisure = false;
                            r.target = shop;
                        }
                    }
                    if r.target.is_none() {
                        if working {
                            r.target = r.job;
                        } else if (480..evening - 20).contains(&minute)
                            && r.job.is_none()
                            && buyer(home) != id
                            && self.world.ticks % 48 == id.wrapping_mul(17) % 48
                            && !e.habits.get(&id).is_some_and(habits::Habit::tired)
                            && !estate_staff.contains(&id)
                            && self.institution_job(id).is_none()
                        {
                            r.target = self.neighbor_visit(
                                r,
                                (id ^ (self.world.ticks / 48)).wrapping_mul(0x9e3779b97f4a7c15),
                            );
                        } else if (outings || !events.is_empty())
                            && r.leisure_day != self.day()
                            && !night_workers.contains(&id)
                            && !e.habits.get(&id).is_some_and(habits::Habit::tired)
                            && e.stock[&home] >= household_size(self, home)
                        {
                            if let Some(net) = network_for(self, home).filter(|net| {
                                // Reserve tonight's outing for a later fixture on this road network.
                                !later.get(net).is_some_and(|&s| {
                                    s == sports::Sport::favorite(id) || !id.is_multiple_of(3)
                                })
                            }) {
                                let grounds = events.get(&net).or_else(|| practice.get(&net));
                                let preferred = sports::Sport::favorite(id);
                                let ticket = grounds.and_then(|ids| {
                                    let live = events.contains_key(&net);
                                    let offset = id as usize % ids.len();
                                    ids[offset..]
                                        .iter()
                                        .chain(&ids[..offset])
                                        .copied()
                                        .find(|&i| {
                                            let sport = self.sport_at(i).unwrap();
                                            let fan = preferred == sport;
                                            let interested = if live {
                                                fan || !id.is_multiple_of(3)
                                            } else {
                                                fan && id.is_multiple_of(2)
                                            };
                                            interested
                                                && booked.get(&i).copied().unwrap_or_default()
                                                    < self.world.services.sites[&i].stadium_seats()
                                        })
                                });
                                if let Some(i) = ticket {
                                    *booked.entry(i).or_default() += 1;
                                    r.target = Some(i);
                                } else if let Some(shops) = social_markets
                                    .get(&net)
                                    .filter(|shops| outings && !shops.is_empty())
                                {
                                    let preference =
                                        self.outing_preference(id, r, &e.habits, shops, &plans);
                                    r.target =
                                        e.life.choose(id, shops, &mut booked, self, preference);
                                    if let Some(site) = r.target {
                                        plans.insert(id, site);
                                    }
                                }
                                r.leisure = r.target.is_some();
                            }
                        }
                    }
                }
            }
            let destination = r.target.and_then(|t| entrance(self, t));
            if let Some(to) = destination.filter(|&to| to != r.at) {
                journeys.push((r, to));
            } else {
                r.blocked = r.target.is_some() && destination.is_none();
                r.next = r.at;
            }
        }
        workers::independent(journeys, 384, |(r, to)| {
            let step = self.route_step(r.at, to, false);
            r.blocked = step.is_none();
            r.next = step.unwrap_or(r.at);
        });
        if advance {
            e.life
                .play(self.day(), self.minute(), &arenas, &e.residents, self);
        }
        for (id, kind) in gathered {
            e.exchange_skills(id, kind);
            self.world.journals.gathered(id, kind, self.day());
        }
        for (who, home, site) in arrivals {
            e.records.visit(site, self.day(), self.minute(), who, None);
            self.feast_arrival(&mut e, who, site);
            if !arenas.contains(&site) {
                e.habits.entry(who).or_default().visit(site);
            }
            let day = self.day();
            if let Some(peer) = self.world.journals.peer(who) {
                if e.residents.get(&peer).is_some_and(|other| {
                    other.leisure
                        && other.target == Some(site)
                        && other.leisure_day == day
                        && other.at == other.next
                        && entrance(self, site) == Some(other.at)
                }) {
                    self.world.journals.shared_outing(who, peer, day);
                }
            }
            // A spectator can buy refreshments from the nearest open market on this road network.
            let vendor = if arenas.contains(&site) {
                network_for(self, site)
                    .and_then(|net| markets.get(&net))
                    .and_then(|shops| {
                        shops.iter().copied().min_by_key(|s| {
                            (site % SIDE).abs_diff(s % SIDE) + (site / SIDE).abs_diff(s / SIDE)
                        })
                    })
                    .unwrap_or(site)
            } else {
                site
            };
            let cash = self.world.finance.firms.get(&vendor).map(|v| v.cash);
            e.life
                .visit(who, home, site, self.day(), vendor, &mut self.world);
            if !arenas.contains(&site) {
                let paid = cash.is_some_and(|old| self.world.finance.firms[&vendor].cash > old);
                e.open_ticket(who, site, self.world.ticks, paid);
            }
        }
        e.clear_tickets(self.world.ticks);
        let packed = e.guests.values().filter(|g| g.meal && !g.arrived).count();
        e.guests.retain(|id, g| {
            e.residents
                .get(id)
                .is_some_and(|r| r.target == Some(g.site))
                && !public_shifts.contains_key(id)
        });
        e.lost += (packed - e.guests.values().filter(|g| g.meal && !g.arrived).count()) as u64;
        debug_assert!(e.conserved());
        if !advance {
            self.world.careers.retain(&e);
        }
        if advance && self.minute() == 660 {
            let mut production = std::mem::take(&mut e.production);
            production.shift(self, &mut e);
            e.production = production;
        }
        self.world.economy = e;
    }

    fn freight(
        &self,
        e: &mut Economy,
        sites: &BTreeMap<Id, Use>,
        active: &BTreeSet<Id>,
        markets: &BTreeMap<Id, Vec<Id>>,
        advance: bool,
        needs: &BTreeMap<Id, [u32; 2]>,
    ) {
        e.deliveries.retain(|farm, d| {
            if !sites.contains_key(farm) || !sites.contains_key(&d.market) {
                if d.picked {
                    e.lost += u64::from(d.cargo)
                }
                return false;
            }
            // A reservation is still farm stock. Release it if the planned
            // route closes, so another reachable market can order it.
            if !d.picked
                && (self.door(*farm) != Some(d.at)
                    || !active.contains(farm)
                    || !active.contains(&d.market)
                    || self.freight_district(*farm) != self.freight_district(d.market))
            {
                return false;
            }
            if advance && !d.blocked && self.world.budgets.cart_moves(self.world.ticks) {
                if !d.picked {
                    *e.stock.get_mut(farm).unwrap() -= d.cargo;
                    d.picked = true;
                } else {
                    d.at = d.next
                }
            }
            // A loaded cart needs a route from its current tile. A lift
            // closing behind it cannot stop the final leg. If cut off
            // ahead, divert to another reachable stall or hold the load.
            let mut next = if active.contains(&d.market) {
                self.hop(d.at, d.market, true)
            } else {
                None
            };
            if advance && d.picked && next.is_none() {
                if let Some(&shop) = markets
                    .get(&self.freight_net[d.at as usize])
                    .into_iter()
                    .flatten()
                    .filter(|m| {
                        e.stock.get(m).copied().unwrap_or_default()
                            < 72 + self.world.enterprises.storage_bonus(**m)
                    })
                    .min_by_key(|m| e.stock.get(m).copied().unwrap_or_default())
                {
                    d.market = shop;
                    next = self.hop(d.at, shop, true);
                }
            }
            d.blocked = next.is_none();
            d.next = if d.picked { next.unwrap_or(d.at) } else { d.at };
            if advance && d.picked && !d.blocked && self.door(d.market) == Some(d.at) {
                *e.stock.entry(d.market).or_default() += d.cargo;
                e.received += u64::from(d.cargo);
                e.receipts += 1;
                return false;
            }
            true
        });
        if !advance {
            return;
        }
        if !active
            .iter()
            .any(|id| sites[id] == Farms && !e.deliveries.contains_key(id) && e.stock[id] >= 12)
        {
            return;
        }
        // Rank the next meal first, then the reserve. A blocked cart is
        // still in custody but cannot cover a shortage until reconnected.
        let mut inbound = BTreeMap::<Id, u32>::new();
        for d in e.deliveries.values().filter(|d| !d.blocked) {
            *inbound.entry(d.market).or_default() += d.cargo;
        }
        let mut gaps = needs.clone();
        let mut stalls = stalls::index(self, markets, e, &inbound, &mut gaps);
        for &farm in active {
            if sites[&farm] != Farms || e.deliveries.contains_key(&farm) || e.stock[&farm] < 12 {
                continue;
            }
            let Some(list) = self
                .freight_district(farm)
                .and_then(|key| stalls.get_mut(&key))
            else {
                continue;
            };
            // Keep a family meal available for pickup before dispatching surplus.
            let local = if self.world.works.is_some() { 6 } else { 0 };
            let cargo = (e.stock[&farm] - local).min(36);
            let Some(market) =
                stalls::reserve(list, self.world.plots[&farm].front, &mut gaps, cargo)
            else {
                continue;
            };
            let at = self.door(farm).unwrap();
            e.deliveries.insert(
                farm,
                Delivery {
                    farm,
                    market,
                    at,
                    next: at,
                    cargo,
                    picked: false,
                    blocked: false,
                },
            );
        }
    }

    pub fn validate_economy(&self) -> bool {
        let e = &self.world.economy;
        let built = |i: Id, k: Use| {
            self.world.plots.contains_key(&i)
                && self
                    .world
                    .lots
                    .get(&i)
                    .is_some_and(|l| l.built() && l.kind == k)
        };
        let mut counts = BTreeMap::<Id, u32>::new();
        for (&id, r) in &e.residents {
            if id == 0
                || id > e.next_id
                || r.at >= SIZE
                || r.next >= SIZE
                || !built(r.home, Homes)
                || r.leisure_day > self.day()
                || u64::from(r.leisure_visits) > r.leisure_day
                || (r.leisure && (r.shopping || r.target.is_none() || r.target == Some(r.home)))
                || r.basket > 12
                || r.target.is_some_and(|t| {
                    !(self.world.plots.contains_key(&t)
                        || !r.shopping && !r.leisure && self.world.castle.estates.contains_key(&t)
                        || r.leisure && self.sport_at(t).is_some()
                        || !r.shopping
                            && !r.leisure
                            && self.sport_at(t).is_some()
                            && (self.world.services.sites[&t].crew().contains(&id)
                                || self.can_work(id, r.ancestry))
                        || !r.shopping
                            && !r.leisure
                            && r.job.is_none()
                            && self
                                .world
                                .services
                                .sites
                                .get(&t)
                                .is_some_and(|s| !s.kind.is_sport() && s.progress == 6))
                })
            {
                return false;
            }
            *counts.entry(r.home).or_default() += 1;
        }
        if !e
            .habits
            .iter()
            .all(|(&id, h)| e.residents.contains_key(&id) && h.valid())
            || !self.valid_guests()
            || !e.valid_tickets(self.world.ticks)
            || !e.records.valid(self.day())
            || !e.life.valid(self)
            || e.tool_use.iter().any(|&n| n > 4)
            || e.spares > 1000
            || e.realm_in > u64::MAX / 4
            || e.realm_out > u64::MAX / 4
            || e.shift_harvest > e.produced
            || !e.relief.valid(self.world.ticks)
            || !e.production.valid(self)
            || !e.conserved()
            || e.next_id > u64::MAX / 2
            || e.received > e.produced
            || e.receipts > e.received
            || e.tools != e.repairs
            || [e.starter, e.produced, e.consumed, e.tools, e.lost]
                .iter()
                .any(|&n| n > u64::MAX / 4)
            || e.stock.iter().any(|(&i, &n)| {
                n > 1_000_000 || !(built(i, Farms) || built(i, Commerce) || built(i, Homes))
            })
            || self.world.plots.keys().any(|&h| {
                built(h, Homes)
                    && (counts.get(&h) != Some(&self.family(h).0) || !e.stock.contains_key(&h))
            })
            || e.deliveries.iter().any(|(&f, d)| {
                d.farm != f
                    || !built(f, Farms)
                    || !built(d.market, Commerce)
                    || d.at >= SIZE
                    || d.next >= SIZE
                    || !(1..=36).contains(&d.cargo)
                    || (!d.picked && e.stock.get(&f).copied().unwrap_or(0) < d.cargo)
            })
        {
            return false;
        }
        let mut check = self.clone();
        check.sync_economy();
        check.world.economy == *e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn residential_morning_has_real_foot_traffic() {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        let pos = |x, z| tile(x, z).unwrap();
        for (z, end, k) in [(60, 60, Road), (58, 59, Homes), (61, 62, Homes)] {
            c.edit(pos(44, z), pos(63, end), k);
        }
        for _ in 0..75 {
            c.step();
        }
        let moving = |c: &City| {
            c.world
                .economy
                .residents
                .values()
                .filter(|r| r.at != r.next)
                .count()
        };
        println!(
            "10:30 homes {} people {} moving {}",
            c.total.households,
            c.total.people,
            moving(&c)
        );
        assert_eq!(c.minute(), 630);
        // Two frontages now form one exclusive hall on this two-deep strip.
        assert_eq!(c.total.households, 39);
        assert!(c.organic_focus(1).is_some());
        assert!(moving(&c) > 0);
        let mut loaded = City::new_game(46, c.capacity);
        loaded.restore(&c.encode().unwrap()).unwrap();
        for _ in 0..30 {
            c.step();
            loaded.step();
            assert!(moving(&c) > 0);
            for r in c
                .world
                .economy
                .residents
                .values()
                .filter(|r| r.at != r.next)
            {
                assert!(adjacent(r.at).any(|i| i == r.next));
                assert!(c.world.lots[&r.next].kind.road());
            }
        }
        assert_eq!(loaded.world, c.world);
        while c.minute() < 1300 {
            c.step();
        }
        assert!(c
            .world
            .economy
            .residents
            .values()
            .all(|r| r.target.is_none() && c.door(r.home) == Some(r.at)));
        assert!(c.world.economy.conserved());
    }

    pub(super) fn town() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (k, x, z, x2, z2) in [
            (Road, 1, 5, 45, 5),
            (Homes, 1, 6, 12, 8),
            (Farms, 1, 1, 4, 4),
            (Commerce, 18, 3, 19, 4),
            (Industry, 36, 3, 37, 4),
            (Clinic, 40, 4, 40, 4),
            (School, 43, 4, 43, 4),
        ] {
            assert!(c.edit(tile(x, z).unwrap(), tile(x2, z2).unwrap(), k) > 0);
        }
        c
    }
    #[test]
    fn shifts_have_dwell_time_leisure_and_a_return_home() {
        let mut c = town();
        for _ in 0..90 {
            c.step();
        }
        let worker = c
            .world
            .economy
            .residents
            .keys()
            .copied()
            .find(|&id| c.activity(id) == "Working")
            .unwrap();
        let at = c.world.economy.residents[&worker].at;
        c.step();
        assert_eq!(c.world.economy.residents[&worker].at, at);
        assert!(c.world.economy.shift_harvest > 0);
        let mut early = c.clone();
        early.world.economy.short_shifts = true;
        while c.minute() < 1078 {
            c.step();
            early.step();
        }
        let visits = |city: &City| {
            city.world
                .economy
                .residents
                .values()
                .map(|r| r.leisure_visits)
                .sum::<u32>()
        };
        assert_eq!(visits(&c), 0);
        assert!(visits(&early) > 0);
        while c.minute() < 1198 {
            c.step();
        }
        assert!(visits(&c) > 0);
        let mut loaded = town();
        loaded.restore(&c.encode().unwrap()).unwrap();
        while c.minute() < 1398 {
            c.step();
            loaded.step();
        }
        assert_eq!(loaded.world, c.world);
        assert!(c
            .world
            .economy
            .residents
            .values()
            .all(|r| !r.leisure && (r.shopping || r.target.is_none())));
        assert!(c.world.economy.conserved());
    }
    #[test]
    fn staffing_and_food_are_local() {
        let mut c = town();
        let isolated = tile(1, 16).unwrap();
        c.edit(tile(1, 15).unwrap(), tile(6, 15).unwrap(), Road);
        c.edit(isolated, tile(1, 18).unwrap(), Homes);
        for _ in 0..150 {
            c.step();
        }
        assert!(c.hungry(isolated));
        let e = &c.world.economy;
        assert!(e
            .residents
            .values()
            .filter(|r| r.home == isolated)
            .all(|r| r.job.is_none() && !r.shopping));
        assert!(e.received > 0 && e.repairs > 0);
        let clinic = tile(40, 4).unwrap();
        assert!(c.staffed(clinic));
        let entrance = c.door(clinic).unwrap();
        c.edit(entrance, entrance, Erase);
        assert!(!c.staffed(clinic));
        assert!(c.undo(false));
        assert!(c.staffed(clinic));
        assert!(c.validate_economy());
    }
    #[test]
    fn custodian_survives_split() {
        let mut c = town();
        for _ in 0..100 {
            c.step();
            if !c.world.economy.deliveries.is_empty() {
                break;
            }
        }
        let farm = *c.world.economy.deliveries.keys().next().unwrap();
        assert!(c.cancel_delivery(farm));
        assert!(!c.cancel_delivery(farm));
        c.step();
        c.step();
        assert!(!c.cancel_delivery(farm));
        let cut = tile(14, 5).unwrap();
        c.edit(cut, cut, Erase);
        let d = c.world.economy.deliveries[&farm].clone();
        assert!(d.picked && d.blocked);
        for _ in 0..80 {
            c.step();
        }
        assert_eq!(d, c.world.economy.deliveries[&farm]);
        let bytes = c.encode().unwrap();
        c.restore(&bytes).unwrap();
        c.edit(cut, cut, Road);
        for _ in 0..60 {
            c.step();
            if c.world.economy.receipts > 0 {
                break;
            }
        }
        assert_eq!(c.world.economy.received, u64::from(d.cargo));
        for _ in 0..220 {
            c.step();
        }
        let e = &c.world.economy;
        assert!(
            e.repairs > 0 && e.consumed > e.starter && e.conserved(),
            "{} repairs {} consumed {} starter",
            e.repairs,
            e.consumed,
            e.starter
        );
        assert!(c.validate_economy());
    }
}

#[test]
fn trade_hours_follow_the_occupation_and_short_shift_policy() {
    let arena = tile(55, 47).unwrap();
    assert_ne!(venues::kind(arena), "Skyball arena");

    assert_eq!(job_hours(arena, Farms, false), 360..840);
    assert_eq!(job_hours(arena, Farms, true), 360..720);
}
