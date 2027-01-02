//! Civic services. Staff are assigned after private jobs, expedition duty and
//! castle posts. One district's unused service capacity cannot cross a break.
use super::*;
use std::collections::BTreeSet;
/// Once fitted, a clinic can specialize in additional beds or acute injury care.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wing {
    Ward,
    Trauma,
}
impl Wing {
    pub fn cost(self) -> i64 {
        match self {
            Self::Ward => 160,
            Self::Trauma => 220,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Ward => "Ward",
            Self::Trauma => "Trauma",
        }
    }
}

/// A preview and a live inspection use the same dimensions, rates, and units.
pub struct CareReport {
    pub plan: CivicPlan,
    pub workers: u32,
    pub active: bool,
    pub recovery_design: bool,
    pub design: u32,
    pub terrain: u32,
    pub staff: u32,
    pub limit: u32,
    pub rate: u32,
    pub base_places: u32,
    pub places: u32,
    pub speed: u32,
    pub wing: Option<Wing>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    TownHall,
    Bank,
    Granary,
    Hospital,
    University,
    Guild,
    Temple,
    Library,
    Academy,
    Forge,
    Grove,
    Watch,
    Fire,
    Kitchen,
    Shelter,
    Exchange,
    Mint,
    Engineering,
    Merchants,
    Cathedral,
    GreatForge,
    Runes,
    Vault,
    Masons,
    Ancestors,
    SacredGrove,
    Moonwell,
    Archive,
    Druids,
    LifeTree,
    Arena,
    RaceTrack,
    RuneField,
    Archery,
    Pavilion,
    Stadium,
}
use Kind::*;
const STADIUM_SIDE: Id = 10;
/// Expandable local grounds, ordered by their introduction in the guide.
/// The professional stadium already includes its complete seating bowl.
pub const SPORTS: [Kind; 5] = [Arena, Archery, RuneField, RaceTrack, Pavilion];
pub const ALL: [Kind; 15] = [
    TownHall, Bank, Granary, Hospital, University, Guild, Temple, Library, Academy, Forge, Grove,
    Watch, Fire, Kitchen, Shelter,
];
pub const SIGNATURES: [Kind; 15] = [
    Exchange,
    Mint,
    Engineering,
    Merchants,
    Cathedral,
    GreatForge,
    Runes,
    Vault,
    Masons,
    Ancestors,
    SacredGrove,
    Moonwell,
    Archive,
    Druids,
    LifeTree,
];
impl Kind {
    pub fn local_shift(self) -> bool {
        matches!(
            self,
            Watch | Fire | Kitchen | Shelter | Bank | TownHall | Library | Temple
        )
    }
    pub fn is_sport(self) -> bool {
        self == Stadium || self.supports_grandstand()
    }
    pub fn supports_grandstand(self) -> bool {
        SPORTS.contains(&self)
    }

    pub fn signature(self) -> Option<u8> {
        SIGNATURES
            .iter()
            .position(|&k| k == self)
            .map(|n| 1 + n as u8 / 5)
    }

    pub fn label(self) -> &'static str {
        match self {
            TownHall => "Town Hall",
            Bank => "Bank",
            Granary => "Granary",
            Hospital => "Hospital",
            University => "University",
            Guild => "Guild hall",
            Temple => "Temple",
            Library => "Library",
            Academy => "Arcane academy",
            Forge => "Dwarven forge",
            Grove => "Elven grove",
            Watch => "Watch house",
            Arena => "Skyball arena",
            Stadium => "Skyball stadium",
            RaceTrack => "Drake racing grounds",
            RuneField => "Rune capture field",
            Archery => "Moonbow archery range",
            Pavilion => "Grand craft pavilion",
            Fire => "Fire station",
            Kitchen => "Soup kitchen",
            Shelter => "Night shelter",
            Exchange => "Grand Exchange",
            Mint => "Royal Mint",
            Engineering => "Engineering College",
            Merchants => "Merchant's Council",
            Cathedral => "Grand Cathedral",
            GreatForge => "Great Forge",
            Runes => "Rune Workshop",
            Vault => "Deep Vault",
            Masons => "Stonemason's Hall",
            Ancestors => "Hall of Ancestors",
            SacredGrove => "Sacred Grove",
            Moonwell => "Moonwell",
            Archive => "Ancient Archive",
            Druids => "Circle of Druids",
            LifeTree => "Tree of Life",
        }
    }
    pub fn benefit(self) -> &'static str {
        match self {
            TownHall => "Civic trust and mandate",
            Bank => "Credit and commerce",
            Granary => "Moves surplus to hungry homes",
            Hospital => "Care for local residents",
            University => "Research and education",
            Guild => "Skilled work and prosperity",
            Temple => "Culture and relief",
            Library => "Learning and culture",
            Academy => "Arcane research and warding",
            Forge => "Dwarf crafts and industry",
            Grove => "Elven healing and culture",
            Watch => "Street safety",
            Arena => "Hosts Skyball matches",
            Stadium => "Professional Skyball for 240 spectators",
            RaceTrack => "Hosts drake races",
            RuneField => "Hosts rune capture matches",
            Archery => "Hosts moonbow contests",
            Pavilion => "Hosts artisan trials",
            Fire => "Stops local lightning fires",
            Kitchen => "Farm meals for hungry homes",
            Shelter => "Beds ease local crowding",
            Exchange => "Trade prosperity",
            Mint => "Mint tax receipts",
            Engineering => "Engineering research",
            Merchants => "Market prosperity",
            Cathedral => "Faith and civic trust",
            GreatForge => "Craft prosperity",
            Runes => "Enchantment research",
            Vault => "Treasury interest",
            Masons => "Quarried stone",
            Ancestors => "Culture and morale",
            SacredGrove => "Healing and culture",
            Moonwell => "Mana research",
            Archive => "General research",
            Druids => "Health and culture",
            LifeTree => "Health and morale",
        }
    }
    pub fn size(self) -> Id {
        if self.signature().is_some() {
            return 3;
        }
        match self {
            Stadium => STADIUM_SIDE,
            Arena | RaceTrack | RuneField | Pavilion | TownHall | Hospital | University
            | Academy | Forge | Grove => 3,
            _ => 2,
        }
    }
    pub fn required(self) -> u8 {
        if self.signature().is_some() {
            return 4;
        }
        match self {
            Stadium => 8,
            University | Hospital | Academy | RaceTrack => 4,
            TownHall | Forge | Grove | Guild | Pavilion | RuneField => 3,
            _ => 2,
        }
    }
    pub fn cost(self) -> u32 {
        match self {
            TownHall => 600,
            Bank => 750,
            Granary => 220,
            Hospital => 960,
            University => 1100,
            Guild => 470,
            Temple => 400,
            Library => 390,
            Academy => 1200,
            Forge => 660,
            Grove => 580,
            Watch => 270,
            Arena => 800,
            Stadium => 4200,
            RaceTrack => 1600,
            RuneField => 900,
            Archery => 600,
            Pavilion => 750,
            Fire => 350,
            Kitchen => 240,
            Shelter => 290,
            Exchange => 900,
            Mint => 1100,
            Engineering => 1300,
            Merchants => 1500,
            Cathedral => 1700,
            GreatForge => 900,
            Runes => 1100,
            Vault => 1300,
            Masons => 1500,
            Ancestors => 1700,
            SacredGrove => 900,
            Moonwell => 1100,
            Archive => 1300,
            Druids => 1500,
            LifeTree => 1700,
        }
    }
    pub fn upkeep(self) -> u32 {
        u32::from(self.required()) + self.size() as u32 - 1
    }
    pub fn capacity(self) -> u32 {
        venues::inventory::daily_places(self)
    }
    pub fn cells(self, id: Id) -> Option<Vec<Id>> {
        let d = self.size() - 1;
        (id < SIZE && id % SIDE + d < SIDE && id % PLANE / SIDE + d < SIDE)
            .then(|| area(id, id + d * (SIDE + 1), Inspect))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// 0 normal, 1 minimum crew, 2 mothballed with upkeep.
    #[serde(default)]
    pub staffing: u8,
    #[serde(default)]
    pub grandstand: bool,
    pub kind: Kind,
    pub progress: u8,
    pub staff: u8,
    pub served: u32,
    pub demand: u32,
    #[serde(default)]
    pub bonus: u32,
    pub total: u64,
    pub road: Option<Id>,
    pub(super) workers: Vec<u64>,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Services {
    pub sites: BTreeMap<Id, Site>,
    pub research: u64,
    pub health: u32,
    pub safety: u32,
    pub prosperity: u32,
    pub culture: u32,
    pub relief: u64,
    pub kitchen_meals: u64,
    pub beds_used: u32,
    #[serde(default)]
    pub specialties: specialties::Ledger,
}
impl Kind {
    /// Preserve existing staffing and service coverage. A commute uses the
    /// current roster, without creating a second private-sector job.
    pub(super) fn shift(self, slot: usize, minute: u16) -> bool {
        match self {
            Shelter => !(360..1200).contains(&minute),
            Watch | Fire | Hospital if slot % 2 == 1 => (840..1320).contains(&minute),
            Kitchen | Granary | Watch | Fire | Hospital => (360..840).contains(&minute),
            _ => !self.is_sport() && (480..960).contains(&minute),
        }
    }

    pub(super) fn task(self) -> &'static str {
        match self {
            TownHall => "Hearing petitions",
            Bank => "Balancing accounts",
            Granary => "Weighing grain",
            Hospital => "Making ward rounds",
            University => "Teaching a seminar",
            Guild => "Reviewing commissions",
            Temple => "Leading worship",
            Library => "Shelving books",
            Academy => "Studying wards",
            Forge => "Teaching smithing",
            Grove => "Tending the healing grove",
            Watch => "Keeping watch",
            Fire => "Inspecting firefighting tools",
            Kitchen => "Preparing meals",
            Shelter => "Receiving overnight guests",
            Exchange => "Matching trade orders",
            Mint => "Striking coins",
            Engineering => "Testing designs",
            Merchants => "Reviewing contracts",
            Cathedral => "Preparing the sanctuary",
            GreatForge => "Working the great forge",
            Runes => "Inscribing runes",
            Vault => "Checking deposits",
            Masons => "Dressing stone",
            Ancestors => "Tending memorials",
            SacredGrove => "Preparing the sacred grove",
            Moonwell => "Studying the moonwell",
            Archive => "Copying records",
            Druids => "Preparing herbs",
            LifeTree => "Tending the Tree of Life",
            Arena | Stadium | RaceTrack | RuneField | Archery | Pavilion => "Preparing the grounds",
        }
    }
}
impl Site {
    pub fn crew(&self) -> &[u64] {
        &self.workers
    }
}

fn street(city: &City, id: Id, kind: Kind) -> Option<Id> {
    let mut roads = kind
        .cells(id)?
        .into_iter()
        .flat_map(adjacent)
        .filter(|&i| city.network[i as usize] != SIZE);
    if kind != Stadium {
        return roads.next();
    }
    // Prefer the main concourse over a corner beside the changing rooms.
    let span = kind.size() - 1;
    roads.min_by_key(|&i| {
        let dx = (2 * (i % SIDE)).abs_diff(2 * (id % SIDE) + span);
        let dz = (2 * (i % PLANE / SIDE)).abs_diff(2 * (id % PLANE / SIDE) + span);
        dx + dz
    })
}
impl City {
    pub fn service_at(&self, i: Id) -> Option<Id> {
        let sites = &self.world.services.sites;
        if i >= SIZE || sites.is_empty() {
            return None;
        }
        sites
            .range(i.saturating_sub((STADIUM_SIDE - 1) * (SIDE + 1))..=i)
            .find_map(|(&root, s)| {
                let d = s.kind.size();
                (floor(i) == floor(root)
                    && i % SIDE >= root % SIDE
                    && i % SIDE < root % SIDE + d
                    && i / SIDE < root / SIDE + d)
                    .then_some(root)
            })
    }
    pub fn service_preview(&self, id: Id, kind: Kind) -> Result<Vec<Id>, String> {
        if let Some(msg) = self.signature_lock(kind) {
            return Err(msg);
        }
        let cells = kind
            .cells(id)
            .ok_or("Fit the entire property on this level.")?;
        if cells.iter().any(|&i| {
            !self.vertical_clear(i)
                || !self.can_zone(i, Homes)
                || (i < PLANE && self.world.strata.terrain.contains(&(i + 3 * PLANE)))
                || self.service_at(i).is_some()
                || self.root(i) != i
                || self.world.plots.contains_key(&i)
                || self
                    .world
                    .lots
                    .get(&i)
                    .is_some_and(|l| l.kind.road() || l.kind.special() || l.progress > 0)
        }) {
            return Err("Choose open ground or unclaimed zones, clear of roads.".into());
        }
        if self.world.finance.available() < i64::from(self.service_price(kind)) {
            return Err("Not enough available crowns.".into());
        }
        Ok(cells)
    }
    pub fn place_service(&mut self, id: Id, kind: Kind) -> Result<(), String> {
        self.place_service_with(id, kind, CivicPlan::default())
    }
    pub fn place_service_with(
        &mut self,
        id: Id,
        kind: Kind,
        plan: CivicPlan,
    ) -> Result<(), String> {
        if !plan.valid() {
            return Err("Invalid civic plan".into());
        }
        let cells = self.service_preview(id, kind)?;
        let plan = self.civic_design(
            id,
            CivicPlan {
                style: kind.signature().unwrap_or(plan.style),
                ..plan
            },
        );
        let road = street(self, id, kind);
        self.checkpoint();
        if !self.fund_service(kind) {
            return Err("Payment declined".into());
        }
        for i in cells {
            self.world.lots.remove(&i);
            self.world.zoning.remove(i);
        }
        self.world.civics.insert(id, plan);
        self.world.services.sites.insert(
            id,
            Site {
                grandstand: false,
                staffing: 0,
                kind,
                progress: 0,
                staff: 0,
                served: 0,
                demand: 0,
                bonus: 0,
                total: 0,
                road,
                workers: vec![],
            },
        );
        self.rebuild();
        Ok(())
    }
    pub fn service_road(&self, root: Id) -> Option<Id> {
        let s = self.world.services.sites.get(&root)?;
        s.road.map_or_else(
            || street(self, root, s.kind),
            |i| (self.network[i as usize] != SIZE).then_some(i),
        )
    }
    pub fn service_step(&mut self) -> bool {
        if self.world.services.sites.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut sites = std::mem::take(&mut self.world.services.sites);
        for (&root, s) in &mut sites {
            if s.road.is_none() {
                s.road = street(self, root, s.kind);
            }
            if s.progress < 6 && s.road.is_some_and(|i| self.network[i as usize] != SIZE) {
                changed = true;
                s.progress += 1
            }
        }
        self.world.services.sites = sites;
        changed
    }
    pub fn institution_job(&self, id: u64) -> Option<Kind> {
        self.world
            .services
            .sites
            .values()
            .find(|s| s.workers.contains(&id))
            .map(|s| s.kind)
    }
    pub fn staffed_count(&self, k: Kind) -> usize {
        self.world
            .services
            .sites
            .values()
            .filter(|s| s.kind == k && s.staff > 0)
            .count()
    }
    /// In residential Free Play, the first local office of each type opens
    /// on village hours. Extra offices and major attractions pay full rates.
    pub fn village_shift(&self) -> u32 {
        if self
            .world
            .finance
            .housing
            .as_ref()
            .is_some_and(|m| m.active)
            && !self.world.finance.unlimited
        {
            (self.total.households * 100 / 150).clamp(17, 100)
        } else {
            100
        }
    }
    pub fn institution_costs(&self) -> (i64, bool) {
        let bills = self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.progress == 6)
            .map(|s| {
                let cost = if self.world.settlement_source.is_some() {
                    village_upkeep(s.daily_upkeep(), s.demand, s.staff, s.kind.required())
                } else {
                    s.daily_upkeep()
                };
                i64::from(cost * self.world.budgets.service(s.kind))
            })
            .sum::<i64>();
        (
            (bills * i64::from(self.finance_budget()) + 9999) / 10000,
            if self.world.settlement_source.is_some() {
                self.world.services.sites.values().any(|s| {
                    s.kind == Bank
                        && s.progress == 6
                        && bank_ready(s.staff, s.served, self.world.finance.available())
                })
            } else {
                self.staffed_count(Bank) > 0
            },
        )
    }
    pub fn fit_grandstand(&mut self, id: Id) -> Result<(), String> {
        if self
            .world
            .services
            .sites
            .get(&id)
            .is_some_and(|s| s.kind == Stadium)
        {
            return Err("The professional stadium already has full stands.".into());
        }
        if self.sport_at(id).is_none() || self.world.services.sites[&id].grandstand {
            return Err("Select a completed sports ground without a stand.".into());
        }
        if self.world.finance.available() < 600 {
            return Err("Reserve 600 crowns for a grandstand.".into());
        }
        self.checkpoint();
        if !self.finance_charge(600) {
            return Err("Cannot fund the stand.".into());
        }
        self.world.services.sites.get_mut(&id).unwrap().grandstand = true;
        self.service_staff();
        Ok(())
    }
    pub fn cycle_staffing(&mut self, id: Id) -> Result<&'static str, String> {
        let root = self.service_at(id).ok_or("Select an institution.")?;
        self.checkpoint();
        let s = self.world.services.sites.get_mut(&root).unwrap();
        s.staffing = (s.staffing + 1) % 3;
        let state = s.staffing;
        self.service_staff();
        self.sync_economy();
        self.service_staff();
        self.census();
        Ok(match state {
            1 => "Minimum crew. Fewer places and no full-staff benefits.",
            2 => "Closed. Building upkeep continues.",
            _ => "Normal staffing restored.",
        })
    }
    pub fn service_staff(&mut self) {
        if self.world.services.sites.is_empty() {
            return;
        }
        let mut pool = BTreeMap::<Id, Vec<u64>>::new();
        let guards = self.estate_workers();
        // Count permission combinations, not ancestry IDs. There are
        // three optional restrictions. Bucket zero is a real population
        // eligible for every unrestricted service, not an empty sentinel.
        let mut counts = BTreeMap::<Id, [u32; 8]>::new();
        for (&id, p) in &self.world.economy.residents {
            if let Some(net) = self.district(p.home) {
                counts.entry(net).or_default()[(p.ancestry & 7) as usize] += 1;
                if self.working_age(id)
                    && p.job.is_none()
                    && !self.on_duty(id)
                    && !self.riding(id)
                    && !guards.contains(&id)
                {
                    pool.entry(net).or_default().push(id)
                }
            }
        }
        let funding = Self::service_output(self.finance_budget())
            + 15 * u32::from(self.world.ambitions.medicine());
        let mut remaining = BTreeMap::new();
        let ids = self
            .world
            .services
            .sites
            .keys()
            .copied()
            .collect::<Vec<_>>();
        for id in ids {
            let s = self.world.services.sites.get_mut(&id).unwrap();
            s.workers.clear();
            s.staff = 0;
            s.served = 0;
            s.demand = 0;
            s.bonus = 0;
            let Some(net) = s
                .road
                .map(|id| self.network[id as usize])
                .filter(|&d| d != SIZE)
            else {
                continue;
            };
            let Some(population) = counts.get(&net) else {
                continue;
            };
            let plan = self.world.civics.get(id);
            let kind = s.kind;
            let eligible = |roots: u8| {
                plan.permits(roots)
                    && match kind {
                        Forge => roots & 2 != 0,
                        Grove => roots & 4 != 0,
                        _ => true,
                    }
            };
            let demand = remaining.entry((net, s.kind)).or_insert(*population);
            s.demand = demand
                .iter()
                .enumerate()
                .filter(|(i, _)| eligible(*i as u8))
                .map(|(_, n)| *n)
                .sum();
            if s.progress != 6 || s.demand == 0 || s.staffing == 2 {
                continue;
            }
            let workers = pool.entry(net).or_default();
            let required = s.kind.required();
            let reduced = self.world.settlement_source.is_some()
                && s.kind.local_shift()
                && s.demand <= s.kind.capacity() / u32::from(required.max(1));
            s.staff = workers.len().min(if s.staffing == 1 || reduced {
                1
            } else {
                usize::from(required)
            }) as u8;
            s.workers
                .extend(workers.drain(workers.len() - usize::from(s.staff)..));
            let s = &self.world.services.sites[&id];
            let active =
                s.staff == required && funding > 0 && self.world.budgets.service(s.kind) > 0;
            let bonus = if active {
                self.service_bonus(id, &s.workers)
            } else {
                0
            };
            let s = self.world.services.sites.get_mut(&id).unwrap();
            s.bonus = bonus;
            let capacity = s.capacity(plan.style);
            s.served = s.demand.min(
                capacity * u32::from(s.staff) * funding * self.world.budgets.service(s.kind)
                    / (10000 * u32::from(required)),
            );
            // Extra operating funds can buy more rounds of service,
            // but cannot produce an additional bed or spectator seat.
            if kind == Shelter || kind.is_sport() {
                s.served = s.served.min(capacity);
            }
            if s.served == 0 {
                s.bonus = 0;
            }
            // Clubs compete for actual ticket holders in the trip planner.
            // A neighbouring stadium cannot consume every potential fan during staffing.
            if kind.is_sport() {
                continue;
            }
            let mut supplied = s.served;
            for (mask, left) in demand.iter_mut().enumerate() {
                if eligible(mask as u8) {
                    let take = supplied.min(*left);
                    *left -= take;
                    supplied -= take;
                }
            }
        }
    }
    pub fn hospital_places(&self, network: Option<Id>) -> u32 {
        self.hospital_allocations()
            .filter(|(_, net, _)| network.is_none_or(|n| *net == n))
            .map(|(_, _, n)| n)
            .sum()
    }
    pub(super) fn hospital_allocations(&self) -> impl Iterator<Item = (CivicPlan, Id, u32)> + '_ {
        self.world.services.sites.iter().filter_map(|(&root, s)| {
            if s.kind != Hospital || s.progress < 6 || s.staff == 0 {
                return None;
            }
            let road = self.service_road(root)?;
            let net = self.network[road as usize];
            let plan = self.world.civics.get(root);
            let funding = Self::service_output(self.finance_budget())
                + 15 * u32::from(self.world.ambitions.medicine());
            let capacity = s.capacity(plan.style)
                * u32::from(s.staff)
                * funding
                * self.world.budgets.service(s.kind)
                / (10000 * u32::from(s.kind.required()));
            (net != SIZE && capacity > 0).then_some((plan, net, capacity))
        })
    }
    /// Capacity available at this instant. Daily coverage remains a separate statistic.
    pub fn open_places(&self, root: Id) -> u32 {
        let Some(s) = self.world.services.sites.get(&root) else {
            return 0;
        };
        let Some(gate) = self.service_road(root) else {
            return 0;
        };
        if s.progress != 6
            || s.staffing == 2
            || s.staff == 0
            || self.world.budgets.service(s.kind) == 0
        {
            return 0;
        }
        let staffed = s
            .workers
            .iter()
            .enumerate()
            .filter(|&(slot, &id)| {
                !self.riding(id)
                    && !self.on_duty(id)
                    && self.world.economy.residents.get(&id).is_some_and(|r| {
                        !r.blocked
                            && if s.kind.is_sport() {
                                self.fixture_live(root)
                                    && r.target == Some(root)
                                    && r.at == gate
                                    && r.next == gate
                            } else {
                                s.kind.shift(slot, self.minute())
                                    && r.target == Some(root)
                                    && r.at == gate
                                    && r.next == gate
                            }
                    })
            })
            .count() as u32;
        s.capacity(self.world.civics.get(root).style) * staffed
            / u32::from(s.kind.required().max(1))
    }
    pub fn service_blocker(&self, root: Id) -> Option<&'static str> {
        let s = self.world.services.sites.get(&root)?;
        if self.open_places(root) > 0 {
            return None;
        }
        Some(if s.progress != 6 {
            "Under construction"
        } else if self.service_road(root).is_none() {
            "No road access"
        } else if s.staffing == 2 {
            "Staffing suspended"
        } else if self.world.budgets.service(s.kind) == 0 {
            "Funding suspended"
        } else if s.staff == 0 {
            "No local crew"
        } else if s.kind.is_sport() && !self.fixture_live(root) {
            "No live fixture"
        } else if !s.kind.is_sport()
            && !s
                .crew()
                .iter()
                .enumerate()
                .any(|(slot, _)| s.kind.shift(slot, self.minute()))
        {
            "Outside shift"
        } else if s.crew().iter().any(|id| {
            self.world
                .economy
                .residents
                .get(id)
                .is_some_and(|r| r.target == Some(root) && r.blocked)
        }) {
            "Crew route blocked"
        } else if s
            .crew()
            .iter()
            .all(|&id| self.riding(id) || self.on_duty(id))
        {
            "Crew unavailable"
        } else {
            "Awaiting crew"
        })
    }
    pub fn service_lines(&self, id: Id) -> Vec<String> {
        let Some(root) = self.service_at(id) else {
            return vec![];
        };
        let s = &self.world.services.sites[&root];
        let mut lines = vec![
            s.kind.label().into(),
            s.kind.benefit().into(),
            format!(
                "Build {}/6   Staff {}/{}",
                s.progress,
                s.staff,
                s.kind.required()
            ),
            format!("Served {} of {} eligible", s.served, s.demand),
            self.service_blocker(root).map_or_else(
                || {
                    format!(
                        "Open now {} / Base {}",
                        self.open_places(root),
                        s.base_places()
                    )
                },
                |why| format!("Closed / {why}"),
            ),
            format!("Base upkeep {} crowns/day", s.daily_upkeep()),
        ];
        match s.kind {
            Hospital => {
                let capacity = s.capacity(self.world.civics.get(root).style);
                lines.push(format!("With design   {capacity} places"));
                lines.push("Staff and funding adjust supply".into());
            }
            Kitchen => lines.push(format!(
                "Vale meals sent {}",
                self.world.services.kitchen_meals
            )),
            Shelter => lines.push(format!("Vale beds used {}", self.world.services.beds_used)),
            _ => {}
        }
        lines.push(if let Some(i) = self.service_road(root) {
            format!("Road {} / {}", i % SIDE + 1, i % PLANE / SIDE + 1)
        } else if let Some(i) = s.road {
            format!("Restore road {} / {}", i % SIDE + 1, i % PLANE / SIDE + 1)
        } else {
            "Add a road beside the site".into()
        });
        if s.progress == 6 && self.service_road(root).is_some() {
            if s.kind == Forge
                && s.staff < s.kind.required()
                && s.road.is_some_and(|r| {
                    self.world.strata.closed_stairs.iter().any(|&a| {
                        self.network[r as usize] != SIZE
                            && (self.network[a as usize] == self.network[r as usize]
                                || self.network[(a % PLANE) as usize] == self.network[r as usize])
                    })
                })
            {
                lines.push("Forge short of workers".into());
                lines.push("Reopen district stairs".into());
            } else if s.demand == 0 {
                lines.push("No unmet local demand".into())
            } else if s.staff == 0 {
                lines.push(
                    if s.staffing == 2 {
                        "Closed by council"
                    } else {
                        "Needs local workers"
                    }
                    .into(),
                )
            }
        }
        lines
    }

    // Transfer from market reserves or farms with no cart consignment. Every ration keeps its
    // original production record, including on demolition and recovery.
    fn ration_day(&mut self, mut reserves: BTreeMap<Id, civic::Allocation>, source: Use) {
        if reserves.is_empty() {
            return;
        }
        let roots = self.roots_by_home();
        let mut stores = BTreeMap::<Id, Vec<Id>>::new();
        let mut needy = vec![];
        for &id in self.world.economy.stock.keys() {
            let Some(net) = self.district(id) else {
                continue;
            };
            if !reserves.contains_key(&net) {
                continue;
            }
            match self.world.lots[&id].kind {
                Homes if self.hungry(id) => needy.push((id, net, self.family(id).0)),
                kind if kind == source
                    && self.world.economy.stock[&id] > 0
                    && !self.world.economy.deliveries.contains_key(&id) =>
                {
                    stores.entry(net).or_default().push(id)
                }
                _ => {}
            }
        }
        let stock = &mut self.world.economy.stock;
        for (id, net, need) in needy {
            let Some(from) = stores.get_mut(&net) else {
                continue;
            };
            let left = reserves.get_mut(&net).unwrap();
            while stock[&id] < need {
                let Some(&shop) = from.last() else { break };
                let take = left.take(roots[&id], (need - stock[&id]).min(stock[&shop]));
                if take == 0 {
                    break;
                }
                *stock.get_mut(&shop).unwrap() -= take;
                *stock.get_mut(&id).unwrap() += take;
                if stock[&shop] == 0 {
                    from.pop();
                }
                if source == Farms {
                    self.world.services.kitchen_meals = self
                        .world
                        .services
                        .kitchen_meals
                        .saturating_add(u64::from(take));
                }
                self.world.services.relief =
                    self.world.services.relief.saturating_add(u64::from(take));
            }
        }
    }
    pub fn services_day(&mut self) {
        let mut food = BTreeMap::<Id, civic::Allocation>::new();
        let mut kitchen = BTreeMap::<Id, civic::Allocation>::new();
        let mut pts = [0u64; 4];
        let mut learning = 0u64;
        let mut mandate = false;
        let day = self.day();
        let mut special = specialties::Daily::default();
        for (&id, s) in self
            .world
            .services
            .sites
            .iter_mut()
            .filter(|(_, s)| s.served != 0)
        {
            let style = self.world.civics.get(id).style;
            let n = special.contribute(s, style, day, &mut pts);
            s.total = s.total.saturating_add(u64::from(s.served));
            match s.kind {
                TownHall => {
                    mandate = true;
                    pts[3] += n
                }
                Bank => pts[3] += n,
                Kitchen => {
                    if let Some(road) = s.road {
                        kitchen.entry(self.network[road as usize]).or_default().add(
                            self.world.civics.get(id),
                            s.served
                                + if style == 2 && self.world.finance.hardship > 0 {
                                    s.served * s.bonus / 100
                                } else {
                                    0
                                },
                        );
                    }
                }
                Shelter => {} // Beds are allocated during household review.
                Granary => {
                    if let Some(road) = s.road {
                        food.entry(self.network[road as usize])
                            .or_default()
                            .add(self.world.civics.get(id), s.served)
                    }
                }
                Hospital => pts[0] += 2 * n,
                University => {
                    learning += n.div_ceil(20);
                    pts[2] += n
                }
                Guild => pts[3] += 2 * n,
                Temple => {
                    pts[2] += 2 * n;
                    pts[0] += n
                }
                Library => {
                    learning += n.div_ceil(40);
                    pts[2] += n
                }
                Academy => {
                    learning += n.div_ceil(25);
                    pts[1] += n
                }
                Forge => {
                    learning += n.div_ceil(45);
                    pts[3] += 2 * n
                }
                Grove => {
                    pts[0] += 2 * n;
                    pts[2] += n
                }
                Fire | Watch => pts[1] += 2 * n,
                _ => {} // Signatures are settled in signature_day.
            }
        }
        special.settle(&mut self.world.services, &mut learning);
        self.ration_day(food, Commerce);
        self.ration_day(kitchen, Farms);
        if mandate && self.world.lineage.leader().is_some() && self.day().is_multiple_of(30) {
            self.world.lineage.mandate = (self.world.lineage.mandate + 1).min(100);
        }
        let city = &mut self.world.services;
        city.research = city.research.saturating_add(learning);
        let population = u64::from(self.total.people.max(1));
        let rating = |n: u64| (n * 25 / population).min(100) as u32;
        [city.health, city.safety, city.culture, city.prosperity] = pts.map(rating);
        self.signature_day();
    }
    pub fn valid_services(&self) -> bool {
        let mut occupied = BTreeSet::new();
        let mut employed = BTreeSet::new();
        let services = &self.world.services;
        [
            services.health,
            services.safety,
            services.culture,
            services.prosperity,
        ]
        .iter()
        .all(|&r| r <= 100)
            && services.specialties.valid()
            && services.sites.iter().all(|(&id, s)| {
                let Some(cells) = s.kind.cells(id) else {
                    return false;
                };
                s.kind
                    .signature()
                    .is_none_or(|style| self.world.civics.get(id).style == style)
                    && s.progress <= 6
                    && (s.progress == 0 || s.road.is_some())
                    && s.bonus <= 35
                    && (s.bonus == 0 || (s.served > 0 && s.staff == s.kind.required()))
                    && (!s.grandstand || s.kind.supports_grandstand())
                    && s.staffing <= 2
                    && s.staff
                        <= match s.staffing {
                            2 => 0,
                            1 => 1,
                            _ => s.kind.required(),
                        }
                    && s.workers.len() == usize::from(s.staff)
                    && (s.staff == 0 || s.progress == 6)
                    && s.served <= s.demand
                    && (s.served == 0 || s.staff != 0)
                    && s.workers.iter().all(|w| {
                        employed.insert(*w) && self.world.economy.residents.contains_key(w)
                    })
                    && s.road.is_none_or(|road| {
                        !cells.contains(&road)
                            && cells.iter().any(|&i| adjacent(i).any(|a| a == road))
                    })
                    && cells.iter().all(|&i| {
                        self.ready(i)
                            && (i >= PLANE || !self.world.strata.terrain.contains(&(i + 3 * PLANE)))
                            && (floor(i) != 3
                                || self
                                    .world
                                    .lots
                                    .get(&self.root(i % PLANE))
                                    .is_some_and(|l| l.built() && !l.kind.road()))
                            && !self.castle_reserved(i)
                            && !self.street_reserved(i)
                            && !self.world.lots.contains_key(&i)
                            && occupied.insert(i)
                    })
            })
    }
}
// Exercise the full catalogue at a scale where one of each will not cover
// demand. Measure service slots per institution, never unique residents across
// different services. Surface households use the forge and canopy elves the grove.
fn district_trial() -> Result<serde_json::Value, String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let x = tile(42, 24).unwrap();
    city.edit(x, x + 12 * SIDE, Road);
    for j in 0..5 {
        let start = x + 3 * j * SIDE;
        city.edit(start + 1, start + 80, Road);
        city.edit(start + SIDE + 1, start + SIDE + 80, Homes);
    }
    let stairs = tile(5, 62).unwrap() + 2 * PLANE;
    city.build_layer(stairs, stairs, Build::Stairs)?;
    city.build_layer(stairs - 3 * SIDE, stairs + SIDE + 48, Build::Deck)?;
    city.edit(stairs + 1, stairs + 48, Road);
    city.edit(stairs + 1 + SIDE, stairs + 48 + SIDE, Homes);
    city.cycle_policy(2);
    city.cycle_policy(2);
    let mut library = 0;
    for (i, k) in ALL.into_iter().enumerate() {
        let site = if k == Grove {
            stairs + 4 - 3 * SIDE
        } else {
            x + 4 + 4 * i as Id - k.size() * SIDE
        };
        city.place_service(site, k)
            .map_err(|e| format!("{} at {site} failed. {e}", k.label()))?;
        if k == Library {
            library = site
        }
    }
    for _ in 0..620 {
        city.step();
        if city.total.people >= 1000 && city.total.elves >= 60 {
            break;
        }
    }
    let population = city.total.people;
    if population < 1000 || !city.valid_services() {
        return Err(format!(
            "Larger district verification failed for {population} people"
        ));
    }
    let mut records = vec![];
    for (&id, site) in &city.world.services.sites {
        let k = site.kind;
        if site.staff != k.required()
            || site.served
                != site
                    .capacity(city.world.civics.get(id).style)
                    .min(site.demand)
            || site.served == 0
        {
            return Err(format!(
                "Unexpected {} coverage {}/{} with {} workers",
                k.label(),
                site.served,
                site.demand,
                site.staff
            ));
        }
        records.push(serde_json::json!({"name":k.label(),"daily":k.upkeep(),"staff":site.staff,"served":site.served,"eligible":site.demand}));
    }
    let expected: i64 = ALL.iter().map(|k| i64::from(k.upkeep())).sum();
    if city.institution_costs().0 != expected {
        return Err("Full operating cost mismatch".into());
    }
    city.finance_action(finance::Action::FundingDown)?;
    let reduced = city.institution_costs().0;
    if reduced != (expected * 75 + 99) / 100
        || city.world.services.sites[&library].served != Library.capacity() * 90 / 100
    {
        return Err("Reduced spending did not affect costs and reach together".into());
    }
    city.finance_action(finance::Action::FundingUp)?;
    let gate = city.service_road(library).ok_or("Missing library gate")?;
    city.edit(gate, gate, Erase);
    let offline = &city.world.services.sites[&library];
    if offline.served != 0 || offline.staff != 0 || city.institution_costs().0 != expected {
        return Err("Closed library must retain upkeep and release staff".into());
    }
    city.edit(gate, gate, Road);
    if city.world.services.sites[&library].served != Library.capacity() || !city.valid_services() {
        return Err("Missing library recovery".into());
    }
    Ok(
        serde_json::json!({"population":population,"sites":records,"daily":expected,"reduced":reduced,"recovered":true}),
    )
}

pub fn services_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let root = tile(48, 46).unwrap();
    let start = c.world.finance.available();
    c.edit(root, root + SIDE + 1, Homes);
    c.place_service(root, Library)?;
    if c.place_service(root + 1, Bank).is_ok()
        || !c.undo(false)
        || !c.world.lots.contains_key(&root)
        || !c.undo(true)
    {
        return Err("Site overlap or undo".into());
    }
    for (i, k) in ALL
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, k)| *k != Library)
    {
        c.place_service(root + 4 * (i as Id + 1) - (k.size() - 2) * SIDE, k)?;
    }
    c.step();
    if c.world.services.sites.values().any(|s| s.progress != 0) {
        return Err("Construction without access".into());
    }
    let spent = start - c.world.finance.available();
    let road = root + 2 * SIDE;
    c.edit(road, road + 62, Road);
    c.edit(road + SIDE, road + 62 + SIDE, Homes);
    for _ in 0..40 {
        c.step();
    }
    c.project(1, None);
    if c.staffed_count(Library) == 0 || c.world.services.research == 0 || !c.valid_services() {
        return Err("No civic research".into());
    }
    let entrance = c.service_road(root).ok_or("Missing road")?;
    c.edit(entrance, entrance, Erase);
    if c.staffed_count(Library) != 0 || c.service_road(root).is_some() {
        return Err("Changed gate".into());
    }
    c.edit(entrance, entrance, Road);
    if c.staffed_count(Library) == 0 {
        return Err("No recovery".into());
    }
    let data = c.encode()?;
    c.restore(&data)?;
    if data != c.encode()? {
        return Err("Civic replay".into());
    }
    Ok(
        serde_json::json!({"large":district_trial()?,"sites":c.world.services.sites.len(),"spent":spent,"research":c.world.services.research,"recovered":true,"daily":c.institution_costs().0}),
    )
}
#[test]
fn civic_district() {
    services_check().unwrap();
}
#[test]
fn reserve_meals_have_a_source() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let root = tile(36, 46).unwrap();
    let street = root + 2 * SIDE;
    c.place_service(root, Granary).unwrap();
    c.edit(street, street + 22, Road);
    c.edit(street + SIDE, street + SIDE + 22, Homes);
    c.edit(root + 4, root + SIDE + 12, Commerce);
    for _ in 0..100 {
        c.step();
    }
    let (&store, _) = c
        .world
        .plots
        .iter()
        .find(|(i, _)| c.world.lots[i].kind == Commerce && c.world.lots[i].built())
        .unwrap();
    let e = &mut c.world.economy;
    e.stock.insert(store, 9);
    e.produced += 9;
    assert!(e.conserved());
    c.services_day();
    assert!(c.world.services.relief > 0 && c.world.services.relief <= 9);
    assert!(c.world.economy.conserved());
}
#[test]
fn layered_facility_reserves_exactly_one_footprint() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = PLANE + tile(44, 46).unwrap();
    assert!(c.place_service(at, Forge).is_err());
    c.build_layer(at, at + 3 * SIDE + 3, Build::Dig).unwrap();
    c.place_service(at, Forge).unwrap();
    assert_eq!(c.service_at(at + 2 * SIDE + 2), Some(at));
    assert_eq!(c.service_at(at - PLANE), None);
    assert_eq!(c.edit(at, at + 2 * SIDE + 2, Homes), 0);
    assert_eq!(c.edit(at + 3, at + 3, Road), 1);
    assert_eq!(c.edit(at + SIDE + 1, at + SIDE + 1, Erase), 1);
    assert!(c.world.services.sites.is_empty());
    assert!(c.undo(false));
    assert!(c.valid_services());
}
#[test]
fn upper_floor_protects_surface_from_reservation() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = tile(44, 46).unwrap();
    c.world.strata.terrain.insert(at + 3 * PLANE + SIDE + 1);
    let before = c.world.clone();
    assert!(c.place_service(at, Bank).is_err());
    assert_eq!(c.world, before);
}

#[test]
fn neighbourhood_relief() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let r = tile(36, 46).unwrap();
    let road = r + 2 * SIDE;
    c.place_service(r, Kitchen)?;
    c.place_service(r + 3, Shelter)?;
    c.edit(road, road + 26, Road);
    c.edit(road + SIDE, road + SIDE + 22, Homes);
    c.edit(road + 8 - 4 * SIDE, road + 11 - SIDE, Farms);
    for _ in 0..1460 {
        // Seed an established, crowded community to exercise overflow beds.
        for (&id, lot) in &c.world.lots {
            if lot.kind == Homes && lot.progress == 5 && c.world.plots.contains_key(&id) {
                c.world.society.grown_family(id, c.household_limit(id));
            }
        }
        c.step();
    }
    let shelter = &c.world.services.sites[&(r + 3)];
    assert_eq!(shelter.served, 12 * (100 + shelter.bonus) / 100);
    assert!(c.world.services.beds_used > 12 && c.world.services.beds_used <= shelter.served);
    assert!(c.world.services.kitchen_meals > 0 && c.world.economy.conserved());
    let n = c.world.services.kitchen_meals;
    c.edit(road, road + 1, Erase);
    assert_eq!(c.world.services.sites[&r].served, 0);
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.services.kitchen_meals, n);
    c.edit(road, road + 1, Road);
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut copy] {
        for _ in 0..720 {
            town.step();
        }
    }
    assert!(c.world == copy.world && c.world.services.kitchen_meals > n);
    assert!(!c.world.finance.unlimited && c.world.finance.cash > 0);
    Ok(())
}

#[test]
fn civic_workers_travel_to_the_actual_gate_and_return() -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let library = tile(48, 46).unwrap();
    let road = library + 2 * SIDE;
    city.edit(road, road + 12, Road);
    city.edit(road + SIDE, road + SIDE + 12, Homes);
    city.place_service(library, Library)?;
    for _ in 0..65 {
        city.step();
    }
    let gate = city.service_road(library).unwrap();
    let (&id, r) = city
        .world
        .economy
        .residents
        .iter()
        .find(|(&id, _)| city.activity(id) == "Shelving books")
        .expect("library crew");
    assert_eq!((r.at, r.next, r.target), (gate, gate, Some(library)));
    assert!(city.world.services.sites[&library].crew().contains(&id));
    assert!(city.open_places(library) > 0);
    assert!(city
        .building_places(library)
        .contains(&("Open capacity now", city.open_places(library))));
    assert_eq!(city.service_blocker(library), None);
    assert_eq!(r.job, None);
    let snapshot = city.encode()?;
    let mut loaded = City::new(46, city.capacity);
    loaded.restore(&snapshot)?;
    for _ in 0..200 {
        city.step();
        loaded.step();
    }
    assert_eq!(city.encode()?, loaded.encode()?);
    assert!(!city
        .world
        .economy
        .residents
        .values()
        .any(|r| r.target == Some(library)));
    loaded.restore(&snapshot)?;
    loaded.edit(gate, gate, Erase);
    assert_eq!(loaded.open_places(library), 0);
    assert_eq!(loaded.service_blocker(library), Some("No road access"));
    let mut recovered = loaded.clone();
    recovered.restore(&snapshot)?;
    assert_eq!(recovered.service_blocker(library), None);
    assert!(!loaded
        .world
        .economy
        .residents
        .values()
        .any(|r| r.target == Some(library)));
    loaded.restore(&loaded.encode()?)?;
    Ok(())
}

#[test]
fn professional_stadium_reserves_all_rows_and_caps_a_full_crew() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = |x, z| tile(x, z).unwrap();
    let site = at(52, 36);
    assert!(Stadium.cells(at(115, 36)).is_none());
    assert!(Stadium.cells(at(52, 115)).is_none());
    assert_eq!(Stadium.cells(at(114, 114)).unwrap().len(), 100);
    assert!(Stadium.is_sport() && !Stadium.supports_grandstand());
    assert!(Arena.supports_grandstand());
    c.edit(at(32, 46), at(65, 46), Road);
    c.edit(at(36, 47), at(58, 49), Homes);
    assert!(c.service_preview(at(52, 37), Stadium).is_err());
    let cells = c.service_preview(site, Stadium)?;
    assert_eq!(cells.len(), 100);
    c.place_service(site, Stadium)?;
    assert_eq!(c.service_road(site), Some(at(56, 46)));
    for p in cells {
        assert_eq!(c.service_at(p), Some(site));
        assert_eq!(c.service_at(p + PLANE), None);
    }
    assert!(c.service_preview(at(61, 45), Arena).is_err());
    assert_eq!(c.service_at(at(62, 45)), None);
    assert_eq!(c.edit(at(61, 45), at(61, 45), Homes), 0);
    for _ in 0..100 {
        c.step();
    }
    assert_eq!(c.sport_at(site), Some(sports::Sport::Skyball));
    assert!(c.sport_open(site));
    assert_eq!(c.world.services.sites[&site].staff, Stadium.required());
    assert_eq!(c.world.services.sites[&site].stadium_seats(), 240);
    let saved = c.encode()?;
    assert!(c.fit_grandstand(site).is_err());
    assert_eq!(saved, c.encode()?);
    c.restore(&saved)?;
    assert!(c.valid_services());
    c.world.services.sites.get_mut(&site).unwrap().grandstand = true;
    assert!(!c.valid_services());
    c.world.services.sites.get_mut(&site).unwrap().grandstand = false;
    c.cycle_staffing(site)?;
    assert_eq!(c.world.services.sites[&site].stadium_seats(), 30);
    c.cycle_staffing(site)?;
    assert!(!c.sport_open(site));
    assert_eq!(c.world.services.sites[&site].stadium_seats(), 0);
    Ok(())
}
#[test]
fn stadium_admission_requires_crew_at_the_gate() -> Result<(), String> {
    let mut c = City::festival([36, 12, 16, 30, 24])?;
    let root = c.next_arena(None).unwrap();
    let seats = c.open_places(root);
    assert!(seats > 0);
    c.restore(&c.encode()?)?;
    assert_eq!(seats, c.open_places(root));
    for who in c.world.services.sites[&root].crew() {
        c.world.economy.residents.get_mut(who).unwrap().blocked = true;
    }
    assert_eq!(c.open_places(root), 0);
    Ok(())
}

fn bank_ready(staff: u8, users: u32, reserves: i64) -> bool {
    // Keep at least one startup advance liquid before advertising credit.
    staff > 0 && users > 0 && reserves >= 100
}
#[test]
fn phase410_a_bank_needs_capital_and_staff() {
    assert!(!bank_ready(1, 4, 99));
    assert!(!bank_ready(0, 4, 500));
    assert!(bank_ready(1, 4, 100));
}

fn village_upkeep(base: u32, demand: u32, staff: u8, required: u8) -> u32 {
    if demand == 0 {
        return base.div_ceil(4);
    }
    if staff > 0 && staff < required {
        return base.div_ceil(2);
    }
    base
}
#[test]
fn phase411_standby_keeps_the_building() {
    assert_eq!(village_upkeep(12, 0, 0, 3), 3);
    assert_eq!(village_upkeep(12, 3, 1, 3), 6);
    assert_eq!(village_upkeep(12, 90, 3, 3), 12);
}
