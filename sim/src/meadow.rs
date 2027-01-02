// A free-building map. All edits are immediate. Only development consumes time.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, LazyLock};
mod accountability;
pub mod briefing;
mod investment;
mod lives;
mod metro;
pub mod needs;
pub mod organic;
mod properties;
#[cfg(test)]
mod prosperity;
pub mod province;
pub mod settlers;
pub mod sports;
pub mod survey;
#[cfg(test)]
mod tick_probe;
pub mod venues;
mod visitors;
mod wilds;
mod workers;
pub mod works;
pub use wilds::*;
mod roads;
pub use metro::metro;
pub use roads::*;
pub const SAVE_FORMAT: &str = "FO-LANDG";
pub const SIDE: u16 = 124;
pub const PLANE: Id = SIDE * SIDE;
pub const SIZE: Id = 4 * PLANE;
pub fn floor(id: Id) -> u16 {
    id / PLANE
}
pub type Id = u16;
pub fn tile(x: i32, z: i32) -> Option<Id> {
    ((0..i32::from(SIDE)).contains(&x) && (0..i32::from(SIDE)).contains(&z))
        .then(|| z as Id * SIDE + x as Id)
}
/// World coordinates in metres. Surface roads bridge the protected channel.
pub fn river_reach(z: f32) -> (f32, f32) {
    (
        -63. + 6. * (z * 0.071).sin() + 2.7 * (z * 0.153).cos(),
        3.7 + 0.73 * (z * 0.19).sin() + 0.62 * (z * 0.069).cos(),
    )
}
pub fn river_tile(id: Id) -> bool {
    if id >= PLANE {
        return false;
    }
    let coord = |n: Id| f32::from(n) * 2. + 1. - f32::from(SIDE);
    let (center, width) = river_reach(coord(id / SIDE));
    (coord(id % SIDE) - center).abs() < width + 1.
}
pub fn adjacent(id: Id) -> impl Iterator<Item = Id> {
    let (x, z) = ((id % SIDE) as i32, (id % PLANE / SIDE) as i32);
    [
        tile(x, z + 1),
        tile(x, z - 1),
        tile(x + 1, z),
        tile(x - 1, z),
    ]
    .into_iter()
    .flatten()
    .map(move |n| n + floor(id) * PLANE)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    Road,
    Stone,
    Homes,
    Farms,
    Commerce,
    Industry,
    Clinic,
    School,
    Erase,
    Inspect,
}
use Use::*;
pub mod alliances;
pub mod ambitions;
pub mod associations;
pub mod banking;
pub mod book;
pub mod budgets;
pub mod campaign;
pub mod careers;
pub mod connected;
pub mod creator;
pub mod crises;
pub mod crisis;
pub mod cultures;
pub mod cycles;
pub mod diplomacy;
mod disasters;
pub mod economy;
mod peoples;
pub use peoples::{heritage_label, PEOPLES};
pub mod enterprises;
pub mod evidence;
pub mod exchange;
pub mod finance;
mod food;
pub mod frontier;
pub mod justice;
pub mod mana;
pub mod neighbors;
pub mod objectives;
pub mod politics;
pub mod provisions;
pub mod rites;
pub mod seasons;
pub mod textiles;
pub mod wealth;
pub use food::*;
mod generations;
pub mod journals;
pub mod legacy;
pub mod lineage;
pub mod realms;
pub mod services;
pub mod society;
pub use generations::*;
mod street;
pub use street::*;
mod customs;
pub use customs::*;
mod utilities;
pub use utilities::*;
mod estates;
pub use estates::*;
mod castle;
pub use castle::*;
mod expedition;
pub use expedition::*;
mod defense;
pub use defense::*;
mod breach_trial;
pub use breach_trial::*;
mod lantern_trial;
pub use lantern_trial::*;
mod free_trial;
pub use free_trial::*;
mod strata;
pub use strata::*;
mod bonuses;
mod civic;
mod heritage;
mod parcel;
mod specialties;
mod vertical;
mod zoning;
pub use civic::{CivicPlan, CivicSites};
pub use economy::*;
pub use zoning::{ZonePlan, ZoneRule};
mod trial;
pub use parcel::*;
pub use trial::*;
pub const SERVICES: [Use; 5] = [Farms, Commerce, Industry, Clinic, School];
impl Use {
    pub fn label(self) -> &'static str {
        match self {
            Road => "Dirt road",
            Stone => "Stone road",
            Homes => "Homes",
            Farms => "Farms",
            Commerce => "Commerce",
            Industry => "Industry",
            Clinic => "Clinic",
            School => "School",
            Erase => "Erase",
            Inspect => "Inspect",
        }
    }
    pub fn road(self) -> bool {
        matches!(self, Road | Stone)
    }
    pub fn service(self) -> Option<usize> {
        SERVICES.iter().position(|k| *k == self)
    }
}
pub fn area(a: Id, b: Id, k: Use) -> Vec<Id> {
    if a >= SIZE || b >= SIZE || floor(a) != floor(b) {
        return vec![];
    }
    let (x, y, u, v) = (a % SIDE, a / SIDE, b % SIDE, b / SIDE);
    let mut out = vec![];
    for j in y.min(v)..=y.max(v) {
        for i in x.min(u)..=x.max(u) {
            if !k.road() || j == y || i == u {
                out.push(j * SIDE + i)
            }
        }
    }
    out
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lot {
    pub kind: Use,
    pub progress: u8,
}
impl Lot {
    pub fn built(self) -> bool {
        self.progress == 6
    }
}
#[derive(Default, Debug, Clone)]
pub struct District {
    pub people: u32,
    pub pupils: u32,
    pub households: u32,
    pub dwarves: u32,
    pub elves: u32,
    pub staffed: [u32; 5],
    pub open: [u32; 5],
    pub pending: [u32; 5],
    pub needs: [u32; 5],
    extractors: u32,
    food_gap: bool,
    vacancies: u32,
    returns: [i64; 3],
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Landform {
    #[default]
    Vale,
    Ridges,
    Lowlands,
}
impl Landform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vale => "Alder Vale",
            Self::Ridges => "High ridges",
            Self::Lowlands => "Low meadows",
        }
    }
}
/// Guidance travels with the same town, including an optional chosen founder.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PioneerRecord {
    pub chapter: u8,
    pub completed: u64,
    pub skipped: u64,
    pub founder: Option<u64>,
    pub folded: bool,
    pub hidden: bool,
    #[serde(default)]
    pub graduated: bool,
}

fn no_discoveries(flags: &u64) -> bool {
    *flags == 0
}

#[test]
fn founder_guide_roundtrip() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let record = PioneerRecord {
        chapter: 40,
        graduated: true,
        completed: 1 << 39,
        founder: Some(7),
        ..Default::default()
    };
    c.world.pioneers = Some(record);
    c.world.discoveries = 1 << 37;
    let bytes = c.encode().unwrap();
    c.world.pioneers = None;
    c.world.discoveries = 0;
    c.restore(&bytes).unwrap();
    assert_eq!(c.world.discoveries, 1 << 37);
    assert_eq!(c.world.pioneers, Some(record));
}

/// Optional guided-play progress travels atomically with its town and backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JourneyRecord {
    pub completed: u16,
    pub resume: u8,
    pub opening: Option<OpeningRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningRecord {
    pub step: u8,
    pub camera_exercise: Option<u8>,
    pub start_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub works: Option<works::Works>,
    #[serde(default)]
    capital: investment::Capital,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journey: Option<JourneyRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pioneers: Option<PioneerRecord>,
    #[serde(default, skip_serializing_if = "no_discoveries")]
    pub discoveries: u64,
    #[serde(default)]
    pub landform: Landform,
    /// Preserve the original land budget for established towns and scenarios.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub family_plots: bool,
    #[serde(default)]
    pub civics: CivicSites,
    #[serde(default)]
    pub heritage: heritage::Heritage,
    // Only the pre-exclusive save format omits this field. These exceptions
    // preserve occupied addresses on load, never grant new building rights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    legacy_overlap: Option<std::collections::BTreeSet<Id>>,
    pub organic: organic::Growth,
    pub wilds: Wilds,
    pub bends: std::collections::BTreeMap<Id, [i8; 2]>,
    pub objectives: objectives::Objectives,
    pub politics: politics::Politics,
    pub crises: crises::Crises,
    pub seasons: seasons::Seasons,
    pub frontier: frontier::Frontier,
    pub alliances: alliances::Alliances,
    #[serde(default)]
    pub independent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    away_club: Option<(u64, Id, u16)>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub(super) passengers: std::collections::BTreeSet<u64>,
    pub neighbors: neighbors::Neighbors,
    pub rites: rites::Rites,
    pub mana: mana::Mana,
    pub cultures: cultures::Cultures,
    #[serde(default)]
    pub associations: associations::Associations,
    pub cycles: cycles::Cycles,
    pub budgets: budgets::Budgets,
    pub enterprises: enterprises::Enterprises,
    pub textiles: textiles::Textiles,
    pub justice: justice::Justice,
    pub wealth: wealth::Wealth,
    pub careers: careers::Careers,
    pub finance: finance::Finance,
    pub services: services::Services,
    pub ambitions: ambitions::Ambitions,
    pub society: society::Society,
    pub banking: banking::Banking,
    pub legacy: legacy::Legacy,
    pub journals: journals::Journals,
    pub diplomacy: diplomacy::Diplomacy,
    pub creator: creator::Creator,
    pub lineage: lineage::Lineage,
    pub evidence: evidence::Evidence,
    pub realms: realms::Realms,
    pub archive: Archive,
    pub castle: Castle,
    pub expedition: Expedition,
    pub defense: Defense,
    pub street: Street,
    pub trade: Trade,
    pub utilities: Utilities,
    pub strata: Strata,
    #[serde(default)]
    zoning: zoning::Zoning,
    policies: [u8; 4],
    origins: BTreeMap<Id, u8>,
    #[serde(default)]
    pub camp: Option<settlers::Camp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_source: Option<pacing::Origin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    village_round: Option<pacing::Round>,
    pub seed: u32,
    pub ticks: u64,
    pub economy: Economy,
    pub plots: BTreeMap<Id, Plot>,
    pub lots: BTreeMap<Id, Lot>,
}
// Wilderness and duplicated district snapshots have identical tile maps.
// Keep these immutable until a plot is claimed or the road graph changes.
static VACANT: LazyLock<Arc<Vec<Id>>> = LazyLock::new(|| Arc::new((0..SIZE).collect()));
static UNLINKED: LazyLock<Arc<Vec<Id>>> = LazyLock::new(|| Arc::new(vec![SIZE; SIZE as usize]));
#[derive(Clone)]
pub struct City {
    pub world: World,
    owners: Arc<Vec<Id>>,
    properties: Option<Arc<properties::Index>>,
    pub network: Arc<Vec<Id>>,
    freight_net: Arc<Vec<Id>>,
    pub districts: BTreeMap<Id, District>,
    pub total: District,
    pub civic: [(u8, u8); 2],
    pub capacity: [u32; 5],
    undo: VecDeque<World>,
    redo: Vec<World>,
    // A non-active district has no Province pointer, but its production
    // and identity namespaces must still follow its own district number.
    inactive_context: (u16, u16),
    province: Option<Box<province::Province>>,
}
impl City {
    pub fn new(seed: u32, capacity: [u32; 5]) -> Self {
        Self {
            world: World {
                works: None,
                camp: None,
                settlement_source: None,
                village_round: None,
                capital: Default::default(),
                journey: None,
                pioneers: None,
                discoveries: 0,
                civics: Default::default(),
                heritage: Default::default(),
                legacy_overlap: Some(Default::default()),
                organic: Default::default(),
                wilds: Wilds::default(),
                bends: Default::default(),
                objectives: Default::default(),
                politics: Default::default(),
                crises: Default::default(),
                seasons: Default::default(),
                frontier: Default::default(),
                alliances: Default::default(),
                independent: false,
                away_club: None,
                passengers: Default::default(),
                neighbors: Default::default(),
                rites: Default::default(),
                mana: Default::default(),
                cultures: Default::default(),
                associations: Default::default(),
                cycles: Default::default(),
                budgets: Default::default(),
                enterprises: Default::default(),
                textiles: Default::default(),
                justice: Default::default(),
                wealth: Default::default(),
                careers: Default::default(),
                finance: Default::default(),
                services: Default::default(),
                ambitions: Default::default(),
                society: Default::default(),
                banking: Default::default(),
                legacy: Default::default(),
                journals: Default::default(),
                diplomacy: Default::default(),
                creator: Default::default(),
                lineage: Default::default(),
                evidence: Default::default(),
                realms: Default::default(),
                archive: Default::default(),
                castle: Castle::default(),
                expedition: Expedition::default(),
                defense: Defense::default(),
                street: Street::default(),
                trade: Trade::default(),
                utilities: Utilities::default(),
                landform: Landform::Vale,
                family_plots: false,
                strata: Strata::default(),
                seed,
                policies: [0, 1, 1, 0],
                zoning: Default::default(),
                origins: BTreeMap::new(),
                ticks: 0,
                economy: Economy::default(),
                plots: BTreeMap::new(),
                lots: BTreeMap::new(),
            },
            owners: Arc::clone(&VACANT),
            properties: None,
            network: Arc::clone(&UNLINKED),
            freight_net: Arc::clone(&UNLINKED),
            districts: BTreeMap::new(),
            total: District::default(),
            civic: [(2, 2), (3, 2)],
            capacity,
            undo: VecDeque::new(),
            redo: vec![],
            inactive_context: (0, 0),
            province: None,
        }
    }
    pub fn new_game(seed: u32, capacity: [u32; 5]) -> Self {
        let mut city = Self::new(seed, capacity);
        city.world.organic.enabled = true;
        city
    }
    pub fn from_terrain(t: &observer_content::Terrain) -> Self {
        let mut c = Self::new(t.seed, t.service_capacity);
        c.civic = t.specialties.each_ref().map(|s| (s.frontage, s.depth));
        c
    }
    pub fn policy(&self, level: u16) -> &'static str {
        ["Open", "Preferred", "Strict"][self.world.policies[level as usize] as usize]
    }
    pub fn cycle_policy(&mut self, level: u16) {
        if level >= 4 {
            return;
        }
        self.checkpoint();
        let p = &mut self.world.policies[level as usize];
        *p = (*p + 1) % 3;
    }
    pub fn mixed(&self, id: Id) -> bool {
        self.world.origins.get(&id) == Some(&3)
    }
    pub fn elves(&self, id: Id) -> bool {
        self.world.origins.get(&id) == Some(&2)
    }
    fn admit(&mut self, id: Id) {
        let level = floor(id);
        let local = match level {
            1 => 1,
            2 => 2,
            _ => 0,
        };
        let p = self.world.policies[level as usize];
        let pick = if p == 2 || p == 1 && !(id ^ self.world.seed as u16).is_multiple_of(4) {
            local
        } else if level == 3 && self.family(id).0 > 1 && id.is_multiple_of(2) {
            // Consecutive resident IDs alternate species in a mixed loft.
            3
        } else if level != 0 && id.is_multiple_of(3) {
            2
        } else {
            u8::from(self.family(id).1)
        };
        let pick = self.organic_origin(id, pick);
        self.world
            .origins
            .insert(id, self.select_operator(id, pick));
    }
    fn valid_origins(&self) -> bool {
        self.world.policies.iter().all(|p| *p <= 2)
            && self.world.origins.iter().all(|(id, v)| {
                *v <= 3 && self.world.plots.contains_key(id) && self.world.lots[id].kind == Homes
            })
            && self
                .world
                .plots
                .keys()
                .all(|id| self.world.lots[id].kind != Homes || self.world.origins.contains_key(id))
    }
    pub fn family(&self, id: Id) -> (u32, bool) {
        let mut n = (id as u32 ^ self.world.seed).wrapping_mul(0x9e3779b9);
        n ^= n >> 16;
        (
            // Limit only the founding household. A later renovation must not
            // create residents, and existing families can grow beyond capacity.
            self.world.society.base_size(
                id,
                self.world.plots.get(&id).map_or(1 + n % 6, |plot| {
                    let spaces = plot.sleeping_bays(self.world.family_plots);
                    // Keep the original starter-family distribution on small
                    // sites. Larger founding homes may use every sleeping bay.
                    (1 + n % spaces.max(6)).min(spaces)
                }),
            ) + self.world.society.arrival(id),
            self.world
                .origins
                .get(&id)
                .map_or((n >> 8) % 5 < 2, |v| *v == 1),
        )
    }
    pub fn door(&self, id: Id) -> Option<Id> {
        if self.sport_at(id).is_some() {
            return self.service_road(id);
        }
        let id = self.root(id);
        if let Some(p) = self.world.plots.get(&id) {
            return (self.network[p.front as usize] != SIZE).then_some(p.front);
        }
        adjacent(id).find(|&n| self.network[n as usize] != SIZE)
    }
    pub fn district(&self, id: Id) -> Option<Id> {
        self.door(id).map(|d| self.network[d as usize])
    }
    pub(super) fn service_output(funding: u32) -> u32 {
        match funding {
            0 => 0,
            1..=50 => 75,
            51..=75 => 90,
            76..=100 => 100,
            101..=125 => 110,
            _ => 120,
        }
    }
    pub fn effective_capacity(&self, i: usize) -> u32 {
        self.world.legacy.capacity(i)
            + if i >= 3 {
                let department = self
                    .world
                    .budgets
                    .civic(if i == 3 { Clinic } else { School });
                (self.capacity[i]
                    * Self::service_output(self.finance_budget())
                    * Self::service_output(department)
                    / 10000)
                    .max(1)
            } else {
                self.capacity[i]
            }
    }
    pub fn build_cost(&self, a: Id, b: Id, k: Use) -> i64 {
        if !k.road() {
            return finance::cost(k);
        }
        finance::cost(k)
            * area(a, b, k)
                .iter()
                .filter(|&&id| {
                    self.root(id) == id
                        && self.can_zone(id, k)
                        && self
                            .world
                            .lots
                            .get(&id)
                            .is_none_or(|l| l.kind != k && (l.kind.road() || l.progress == 0))
                })
                .count() as i64
    }
    pub fn edit(&mut self, a: Id, b: Id, k: Use) -> usize {
        self.paint(a, b, k, None)
    }
    fn paint(&mut self, a: Id, b: Id, k: Use, rule: Option<ZoneRule>) -> usize {
        if a >= SIZE || b >= SIZE || floor(a) != floor(b) || k == Inspect {
            return 0;
        }
        let (a, special) = if k.special() {
            let Some((root, p)) = self.civic_site(a, k) else {
                return 0;
            };
            (root, Some(p))
        } else {
            (a, None)
        };
        let ids: Vec<_> = if let Some(p) = special {
            p.cells(a)
        } else if k == Erase {
            area(a, b, k)
                .into_iter()
                .filter(|i| self.world.lots.contains_key(i) && self.can_erase(*i))
                .map(|i| self.root(i))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .flat_map(|i| self.property(i))
                .collect()
        } else {
            area(a, b, k)
                .into_iter()
                .filter(|&i| {
                    self.root(i) == i
                        && self.can_zone(i, k)
                        && (k.road() || self.permits_vertical(i, rule.unwrap_or_default()))
                })
                .filter(|id| match self.world.lots.get(id) {
                    None => k != Erase,
                    Some(l) => {
                        k == Erase
                            || (l.kind != k || rule.is_some_and(|r| self.zone_rule(*id) != r))
                                && (if l.kind.road() {
                                    k.road()
                                } else {
                                    l.progress == 0
                                })
                    }
                })
                .collect()
        };
        if self.world.finance.councils.iter().any(|v| {
            v.independent.is_some()
                && (ids.iter().any(|&id| v.contains(id))
                    || (rule.is_some() && area(a, b, k).iter().any(|&id| v.contains(id))))
        }) {
            return 0;
        }
        // Repainting the same use updates a whole claimed parcel without
        // replacing its occupants, business inventory or construction progress.
        let mut update = std::collections::BTreeSet::new();
        if let Some(r) = rule {
            for id in area(a, b, k) {
                let root = self.root(id);
                if self
                    .world
                    .lots
                    .get(&root)
                    .is_some_and(|l| l.kind == k && l.progress > 0)
                    && self.extraction(root) == r.extraction
                    && self.zone_rule(root) != r
                    && self
                        .property(root)
                        .into_iter()
                        .all(|i| self.permits_vertical(i, r))
                {
                    update.insert(root);
                }
            }
        }
        // A drag removes entire castles and ordinary parcels in one undo step.
        let mut estates = std::collections::BTreeSet::new();
        if k == Erase && !self.world.castle.estates.is_empty() {
            estates.extend(area(a, b, k).into_iter().filter_map(|i| self.estate_at(i)));
        }
        let mut sites = std::collections::BTreeSet::new();
        if k == Erase {
            sites.extend(
                area(a, b, k)
                    .into_iter()
                    .filter_map(|id| self.service_at(id)),
            );
        }
        if ids.is_empty() && estates.is_empty() && sites.is_empty() && update.is_empty() {
            return 0;
        }
        let bill = finance::cost(k) * if k.road() { ids.len() as i64 } else { 1 };
        if self.world.finance.available() < bill {
            return 0;
        }
        self.checkpoint();
        self.finance_charge(bill);
        let mut repainted = 0;
        if let Some(rule) = rule {
            for root in update {
                for id in self.property(root) {
                    self.world.zoning.clear_paint(id);
                    self.world.zoning.paint(id, rule);
                    repainted += 1;
                }
            }
        }
        for root in &sites {
            self.world.civics.remove(*root);
            self.world.services.sites.remove(root);
        }
        for &root in &estates {
            self.remove_estate(root);
        }

        for &id in &ids {
            if !k.road() || !self.world.lots.get(&id).is_some_and(|l| l.kind.road()) {
                self.world.zoning.remove(id);
            }
            if let Some(r) = rule {
                self.world.zoning.paint(id, r);
            }
            if k == Erase {
                self.cancel_works(id);
                self.world.crises.recovery.sites.remove(&id);
                if let Some(old) = &mut self.world.legacy_overlap {
                    old.remove(&id);
                }
                self.world.civics.remove(id);
                self.world.lots.remove(&id);
                self.world.bends.remove(&id);
                self.world.plots.remove(&id);
                self.world.capital.projects.remove(&id);
                self.world.origins.remove(&id);
                self.world.finance.leases.remove(&id);
                if let Some(m) = &mut self.world.finance.housing {
                    m.demolish(id);
                }
            } else {
                self.world.lots.insert(
                    id,
                    Lot {
                        kind: k,
                        progress: if k.road() {
                            if self.world.works.is_some()
                                && !self
                                    .world
                                    .lots
                                    .get(&id)
                                    .is_some_and(|l| l.kind.road() && l.built())
                            {
                                1
                            } else {
                                6
                            }
                        } else {
                            u8::from(k.special() && id == a)
                        },
                    },
                );
            }
        }
        if let Some(p) = special {
            self.claim(a, p)
        }
        self.rebuild();
        ids.len() + estates.len() + sites.len() + repainted
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(self.world.clone());
        self.redo.clear();
    }
    pub fn undo(&mut self, redo: bool) -> bool {
        if self.province.as_ref().is_some_and(|p| !p.others.is_empty())
            && (if redo {
                self.redo.last()
            } else {
                self.undo.back()
            })
            .is_some_and(|w| w.ticks != self.world.ticks)
        {
            return false;
        }
        if redo {
            let Some(s) = self.redo.pop() else {
                return false;
            };
            self.undo.push_back(std::mem::replace(&mut self.world, s));
        } else {
            let Some(s) = self.undo.pop_back() else {
                return false;
            };
            self.redo.push(std::mem::replace(&mut self.world, s));
        }
        self.rebuild();
        true
    }
    pub fn counts(&self) -> (usize, usize) {
        (self.undo.len(), self.redo.len())
    }
    fn rebuild(&mut self) {
        self.connect();
        self.reconnect_reservations();
        self.prune_favorite_places();
        self.utility_cleanup();
        self.sync_economy();
        self.estate_staff();
        self.census();
        self.service_staff();
    }
    fn connect(&mut self) {
        if self.world.plots.is_empty() {
            self.owners = Arc::clone(&VACANT);
        } else {
            let owners = Arc::make_mut(&mut self.owners);
            owners.copy_from_slice(&VACANT);
            for (&id, p) in &self.world.plots {
                for i in p.cells(id) {
                    owners[i as usize] = id;
                }
            }
        }
        self.rebuild_routes(self.world.lots.len() >= 2048);
    }
    fn rebuild_routes(&mut self, parallel: bool) {
        if self.world.lots.is_empty() {
            self.network = Arc::clone(&UNLINKED);
            self.freight_net = Arc::clone(&UNLINKED);
            self.districts.clear();
            return;
        }
        if self.world.crises.recovery.sites.is_empty()
            && self.lantern().is_none()
            && self.world.strata.stairs.is_empty()
            && self.world.strata.lifts.is_empty()
        {
            self.reach(false);
            self.freight_net.clone_from(&self.network)
        } else if parallel {
            // Both walks read one immutable city. Publish only after the barrier.
            let city = &*self;
            let ((pedestrians, districts), freight) =
                workers::join(|| city.walk_roads(false), || city.walk_roads(true).0);
            self.network = Arc::new(pedestrians);
            self.districts = districts;
            self.freight_net = Arc::new(freight);
        } else {
            self.reach(false);
            self.reach(true)
        }
    }
    fn freight_district(&self, id: Id) -> Option<Id> {
        self.door(id)
            .map(|d| self.freight_net[d as usize])
            .filter(|&d| d != SIZE)
    }
    fn walk_roads(&self, freight: bool) -> (Vec<Id>, BTreeMap<Id, District>) {
        let mut net = vec![SIZE; SIZE as usize];
        let mut districts = BTreeMap::new();
        for (&start, l) in &self.world.lots {
            if !l.kind.road()
                || !l.built()
                || self.castle_blocked(start)
                || freight && !self.cart_open(start)
                || net[start as usize] != SIZE
            {
                continue;
            }
            if !freight {
                districts.insert(start, District::default());
            }
            net[start as usize] = start;
            let mut q = VecDeque::from([start]);
            while let Some(p) = q.pop_front() {
                for n in adjacent(p).chain(self.links(p, freight)) {
                    if net[n as usize] == SIZE
                        && !self.castle_blocked(n)
                        && (!freight || self.cart_open(n))
                        && self
                            .world
                            .lots
                            .get(&n)
                            .is_some_and(|l| l.kind.road() && l.built())
                    {
                        net[n as usize] = start;
                        q.push_back(n)
                    }
                }
            }
        }
        (net, districts)
    }
    fn reach(&mut self, freight: bool) {
        let (net, districts) = self.walk_roads(freight);
        if freight {
            self.freight_net = Arc::new(net);
        } else {
            self.network = Arc::new(net);
            self.districts = districts;
        }
    }
    fn census(&mut self) {
        let mut occupied = vec![false; usize::from(SIZE)];
        let mut pupils = BTreeMap::<Id, u32>::new();
        let mut shortages = std::collections::BTreeSet::new();
        let relief = &self.world.economy.relief;
        let mut mixed_dwarves = BTreeMap::<Id, u32>::new();
        for (&pid, r) in &self.world.economy.residents {
            if let Some(job) = r.job.filter(|&j| j < SIZE) {
                occupied[job as usize] = true;
            }
            if self.requires_school(pid, r.ancestry) {
                *pupils
                    .entry(self.district(r.home).unwrap_or(SIZE))
                    .or_default() += 1;
            }
            if pid.is_multiple_of(2) && self.mixed(r.home) {
                *mixed_dwarves.entry(r.home).or_default() += 1;
            }
        }
        for d in self.districts.values_mut() {
            *d = District::default()
        }
        self.total = District::default();
        for (&id, l) in &self.world.lots {
            if l.kind.road() || l.progress == 0 {
                continue;
            }
            let key = self.district(id).unwrap_or(SIZE);
            let household =
                (l.kind == Homes && l.built()).then(|| (self.family(id), self.elves(id)));
            let staffed = l.kind.service().is_some()
                && occupied[id as usize]
                && (l.kind != Clinic || self.utility_clinic(id));
            let extraction = l.kind == Industry && self.extraction(id);
            let d = self.districts.entry(key).or_default();
            if l.kind == Homes
                && l.progress == 5
                && self
                    .world
                    .finance
                    .housing
                    .as_ref()
                    .is_some_and(|m| m.unavailable(id, self.world.ticks))
            {
                d.vacancies += 1;
            }
            if let Some(((size, dwarf), elf)) = household {
                d.people += size;
                d.households += 1;
                if relief.missed > 0 && relief.last_shortage.contains_key(&id) {
                    shortages.insert(key);
                }
                if let Some(count) = mixed_dwarves.get(&id) {
                    d.dwarves += count;
                } else if elf {
                    d.elves += size;
                } else if dwarf {
                    d.dwarves += size
                }
            } else if extraction {
                d.extractors += 1;
            } else if let Some(i) = l.kind.service() {
                if key != SIZE {
                    if l.built() {
                        d.open[i] += 1;
                        if i < 3 {
                            if let Some(a) = self.world.finance.firms.get(&id) {
                                let stock = self
                                    .world
                                    .economy
                                    .stock
                                    .get(&id)
                                    .copied()
                                    .unwrap_or_default();
                                d.returns[i] +=
                                    a.profit().clamp(-15, 15) - i64::from(stock > 72) * 5;
                            }
                        }
                        d.staffed[i] += u32::from(staffed)
                    } else {
                        d.pending[i] += 1
                    }
                }
            }
        }
        let capacities = std::array::from_fn::<_, 5, _>(|i| self.effective_capacity(i));
        for (&net, d) in &mut self.districts {
            d.pupils = pupils.get(&net).copied().unwrap_or_default();
            self.total.pupils += d.pupils;
            self.total.people += d.people;
            self.total.dwarves += d.dwarves;
            self.total.elves += d.elves;
            self.total.households += d.households;
            d.food_gap = shortages.contains(&net);
            for (i, capacity) in capacities.into_iter().enumerate() {
                let threshold = [1, 2, 4, 8, 12][i];
                let target = if i >= 3 {
                    let demand = if i == 4 { d.pupils } else { d.people };
                    demand.div_ceil(self.capacity[i].max(1))
                } else if d.people < threshold {
                    0
                } else {
                    d.people.div_ceil(capacity)
                };
                d.needs[i] = target.saturating_sub(d.open[i] + d.pending[i]);
                self.total.staffed[i] += d.staffed[i];
                self.total.open[i] += d.open[i];
                self.total.pending[i] += d.pending[i];
                self.total.needs[i] += d.needs[i]
            }
        }
    }
    // A deterministic road tree for visitors. Each edge shortens the trip to an open service.
    pub fn destinations(&self, kind: Use) -> Vec<Id> {
        let mut next = vec![SIZE; SIZE as usize];
        let mut queue = VecDeque::new();
        for (&id, l) in &self.world.lots {
            if l.kind == kind && l.built() {
                if let Some(d) = self.door(id) {
                    next[d as usize] = d;
                    queue.push_back(d)
                }
            }
        }
        while let Some(d) = queue.pop_front() {
            for n in adjacent(d).chain(self.links(d, false)) {
                if self.network[n as usize] != SIZE && next[n as usize] == SIZE {
                    next[n as usize] = d;
                    queue.push_back(n)
                }
            }
        }
        next
    }
    pub fn minute(&self) -> u16 {
        (480 + (self.world.ticks % 720) as u16 * 2) % 1440
    }
    pub fn step(&mut self) -> bool {
        self.step_marked(|_| {})
    }
    // The no-op callback is erased for ordinary gameplay.
    fn step_marked(&mut self, mut mark: impl FnMut(&'static str)) -> bool {
        if let Some(p) = self.province.as_mut() {
            if !p.others.is_empty() {
                self.undo.clear();
                self.redo.clear();
                p.advance();
            }
        }
        mark("neighbours");
        self.world.ticks += 1;
        self.receive_founders();
        if self.world.settlement_source.is_some() && self.world.ticks % 720 == 30 {
            self.household_round();
        }
        if self.world.ticks.is_multiple_of(30) {
            self.advance_arrivals();
            if let Some(mut camp) = self.world.camp.take() {
                self.provision_homes(&mut camp);
                self.assign_works(&camp);
                camp.advance_in_town(self);
                self.staff_works(&mut camp);
                self.world.camp = Some(camp);
            }
        }
        let wounds = &mut self.world.wilds.militia.wounded;
        if !wounds.is_empty() {
            let before = wounds.len();
            wounds.retain(|_, end| *end > self.world.ticks);
            if before != wounds.len() {
                self.sync_economy();
            }
        }
        if self.world.ticks.is_multiple_of(720) {
            self.advance_crisis();
        }
        let castle_changed = self.castle_step();
        if self.street_step() || castle_changed {
            self.connect();
            self.census();
        }
        mark("street");
        let plans = self.family_plans();
        let reserved: std::collections::BTreeSet<_> =
            plans.iter().flat_map(|s| s.cells.iter().copied()).collect();
        let mut changes = vec![];
        let mut starts = 0;
        // Built properties dominate a mature city. Avoid a second tree walk for them.
        for id in self
            .world
            .lots
            .iter()
            .filter_map(|(&i, l)| (!l.built()).then_some(i))
            .collect::<Vec<_>>()
        {
            let l = self.world.lots[&id];
            if l.built()
                || self.root(id) != id
                || self.world.crises.recovery.sites.contains_key(&id)
            {
                continue;
            }
            if l.kind.road() {
                if self.work_stage_ready(id, l.progress) {
                    changes.push(id);
                }
                continue;
            }
            let Some(key) = self.district(id) else {
                continue;
            };
            if l.kind == Homes
                && l.progress == 5
                && !self.can_settle(id, self.world.plots[&id], true)
            {
                continue;
            }
            if l.progress > 0 && !self.work_stage_ready(id, l.progress) {
                continue;
            }
            if l.kind == Homes && l.progress == 5 {
                if let Some(m) = &mut self.world.finance.housing {
                    if m.unavailable(id, self.world.ticks) {
                        continue;
                    }
                    m.reopen(id, self.world.society.awaiting());
                }
            }
            if l.progress == 0 && !self.finance_allows(l.kind) {
                continue;
            }
            if l.progress == 0 {
                if starts >= 4 {
                    continue;
                }
                let d = &self.districts[&key];
                if !self.investment_review(id, l.kind, d) {
                    continue;
                }
                let Some(p) = self.placement(id, l.kind) else {
                    continue;
                };
                if !reserved.is_empty()
                    && id < PLANE
                    && l.kind == Homes
                    && p.cells(id).iter().any(|i| reserved.contains(i))
                {
                    continue;
                }
                if l.kind == Homes && !self.can_settle(id, p, false) {
                    continue;
                }
                let front_net = self.network[p.front as usize];
                if key != front_net
                    && !self.investment_review(id, l.kind, &self.districts[&front_net])
                {
                    continue;
                }
                let key = front_net;
                if matches!(l.kind, Farms | Commerce | Industry)
                    && !self.underwrite(id, l.kind, key, p)
                {
                    continue;
                }
                if self.extraction(id) {
                    self.districts.get_mut(&key).unwrap().extractors += 1;
                } else if let Some(i) = l.kind.service() {
                    let n = &mut self.districts.get_mut(&key).unwrap().needs[i];
                    *n = n.saturating_sub(1);
                }
                if l.kind == Homes {
                    self.admit(id);
                } else if matches!(l.kind, Commerce | Industry | Farms) {
                    let owner = self.select_operator(
                        id,
                        match floor(id) {
                            1 => 1,
                            2 => 2,
                            _ => 0,
                        },
                    );
                    self.world.zoning.operators.insert(id, owner);
                }
                self.claim(id, p);
                starts += 1;
            }
            changes.push(id)
        }
        let developed = !changes.is_empty();
        // Move-in runs during advance_economy. Only promise a founding household
        // once per pass, then re-check the next family's actual cargo and beds.
        let mut admitted = false;
        let mut connect = false;
        if changes
            .iter()
            .any(|id| self.world.lots[id].kind == Homes && self.world.lots[id].progress == 5)
        {
            if let Some(camp) = self
                .world
                .camp
                .as_ref()
                .filter(|_| self.world.settlement_source.is_some())
            {
                let mut owners = self.planned_families(camp);
                if let Some(w) = self.world.works.as_mut() {
                    for &id in &changes {
                        if self.world.lots[&id].progress == 5 && w.sites.contains_key(&id) {
                            if let Some(family) = owners.remove(&id) {
                                w.handovers.insert(id, family);
                                break;
                            }
                        }
                    }
                }
            }
        }
        for id in changes {
            let lot = self.world.lots.get_mut(&id).unwrap();
            if self.world.settlement_source.is_some() && lot.kind == Homes && lot.progress == 5 {
                if admitted {
                    continue;
                }
                admitted = true;
            }
            lot.progress += 1;
            if lot.built() {
                connect |= lot.kind.road();
                if let Some(w) = self.world.works.as_mut() {
                    w.sites.remove(&id);
                }
            }
        }
        if connect {
            self.connect();
            self.census();
        }
        mark("development");
        self.advance_economy();
        mark("economy");
        if self.world.works.is_some() && self.world.ticks.is_multiple_of(MEAL_INTERVAL) {
            self.record_supply();
        }
        if self.world.ticks.is_multiple_of(MEAL_INTERVAL) && self.world.economy.relief.missed > 0 {
            self.world.objectives.missed = true;
        }
        self.utility_step();
        self.estate_step();
        self.circuit_step();
        self.freight_step();
        self.trade_step();
        self.expedition_step();
        self.defense_step();
        let relic_changed = self.wilds_step();
        let changing = self.service_step();
        mark("services");
        self.census();
        mark("census");
        self.service_staff();
        self.record_day();
        // Midnight payroll and new household accounts can change available posts
        // after the street has moved. Keep the saved roster current with hiring.
        if self.world.ticks % 720 == 480 && self.world.enterprises.hiring {
            self.sync_economy();
        }
        let result =
            self.organic_step(plans) || relic_changed || changing || developed || castle_changed;
        if self.province.is_some() {
            self.unload_wagons();
        }
        mark("history");
        result
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(1024);
        out.extend_from_slice(SAVE_FORMAT.as_bytes());
        out.extend_from_slice(&[0; 4]);
        self.write_province(&mut out).map_err(|e| e.to_string())?;
        if out.len() > 64_000_000 {
            return Err("Archive exceeds the 64 MB world limit".into());
        }
        let checksum = crc32fast::hash(&out[12..]);
        out[8..12].copy_from_slice(&checksum.to_le_bytes());
        Ok(out)
    }
    pub fn restore(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 12
            || data.len() > 64_000_000
            || &data[..8] != SAVE_FORMAT.as_bytes()
            || data[8..12] != crc32fast::hash(&data[12..]).to_le_bytes()
        {
            return Err("Invalid meadow save".into());
        }
        self.restore_province(&data[12..])
    }
    fn restore_world(&mut self, w: World) -> Result<(), String> {
        if w.settlement_source.as_ref().is_some_and(|o| !o.supported()) {
            return Err(
                "Unsupported settlement economy version. Keep this map for a compatible build."
                    .into(),
            );
        }
        if w.settlement_source.as_ref().is_some_and(|o| !o.valid(&w))
            || w.camp.as_ref().is_some_and(|c| !c.valid_in(&w))
            || !w.valid_plots(&self.civic)
            || w.seed != self.world.seed
            || w.ticks > u64::MAX / 2
            || w.lots.iter().any(|(&id, l)| {
                id >= SIZE
                    || l.progress > 6
                    || l.kind.road() && !l.built() && (w.works.is_none() || l.progress == 0)
                    || matches!(l.kind, Erase | Inspect)
            })
        {
            return Err("Incompatible map".into());
        }
        let mut candidate = Self::new(w.seed, self.capacity);
        candidate.civic = self.civic;
        candidate.world = w;
        candidate.connect();
        if candidate.world.legacy_overlap.is_none() {
            candidate.world.legacy_overlap = Some(
                candidate
                    .world
                    .lots
                    .iter()
                    .filter_map(|(&i, l)| {
                        (!l.kind.road() && !candidate.vertical_clear(i)).then_some(i)
                    })
                    .collect(),
            );
        }
        if candidate.world.heritage.waiting > u32::from(SIZE)
            || candidate.world.heritage.treated > u32::from(SIZE)
            || candidate.world.heritage.stone > 1_000_000
            || candidate.world.heritage.morale > 13
            || candidate
                .world
                .heritage
                .injuries
                .iter()
                .any(|(&i, &n)| i >= SIZE || n > 600)
            || !candidate.valid_organic()
            || !candidate.valid_wilds()
            || !candidate.valid_bends()
            || !candidate.valid_creator()
            || !candidate.valid_diplomacy()
            || !candidate.valid_journals()
            || !candidate.valid_legacy()
            || !candidate.valid_banking()
            || !candidate.valid_careers()
            || !candidate.valid_round()
            || !candidate.valid_wealth()
            || !candidate.valid_justice()
            || !candidate.valid_textiles()
            || !candidate.valid_capital()
            || !candidate.valid_enterprises()
            || !candidate.valid_budgets()
            || !candidate.valid_cycles()
            || !candidate.valid_cultures()
            || !candidate.world.associations.valid(candidate.world.ticks)
            || !candidate.valid_mana()
            || !candidate.valid_rites()
            || !candidate.valid_neighbors()
            || !candidate.valid_alliances()
            || !candidate.valid_frontier()
            || !candidate.valid_seasons()
            || !candidate.valid_crises()
            || !candidate.valid_politics()
            || !candidate.valid_objectives()
            || !candidate.valid_society()
            || !candidate.valid_ambitions()
            || !candidate.valid_services()
            || !candidate.valid_finance()
            || !candidate.valid_archive()
            || !candidate.valid_castle()
            || !candidate.valid_expedition()
            || !candidate.valid_defense()
            || !candidate.valid_street()
            || !candidate.valid_trade()
            || !candidate.valid_utilities()
            || !candidate.valid_origins()
            || !candidate.valid_zoning()
            || !candidate.valid_civics()
            || !candidate.valid_vertical()
            || !candidate.valid_strata()
            || !candidate.validate_economy()
        {
            return Err("Invalid neighborhood ledger".into());
        }
        candidate.reconnect_reservations();
        candidate.utility_cleanup();
        candidate.census();
        *self = candidate;
        Ok(())
    }
}
pub fn verify(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    let mut c = City::new(seed, capacity);
    let at = |x, z| tile(x + 40, z).unwrap();
    c.edit(at(5, 25), at(40, 25), Homes);
    for _ in 0..10 {
        c.step();
    }
    if c.total.people != 0 {
        return Err("Premature move-in".into());
    }
    c.edit(at(5, 26), at(40, 26), Road);
    for _ in 0..55 {
        c.step();
    }
    let pop = c.total.people;
    if pop <= 24
        || c.total.needs[..4].contains(&0)
        || c.total.needs[4] != 0
        || c.total.pupils != 0
        || c.total.dwarves == 0
        || c.total.dwarves == pop
    {
        return Err("Variable housing and demand".into());
    }
    let saved = c.encode()?;
    c.edit(at(5, 26), at(40, 26), Erase);
    if !c.undo(false) || saved != c.encode()? || !c.undo(true) {
        return Err("Edit history".into());
    }
    c.restore(&saved)?;
    c.edit(at(5, 27), at(14, 27), Commerce);
    c.edit(at(18, 27), at(23, 27), Industry);
    c.edit(at(24, 27), at(29, 30), Farms);
    c.edit(at(30, 27), at(30, 27), Clinic);
    c.edit(at(33, 27), at(36, 27), School);
    for _ in 0..18 {
        c.step();
    }
    if c.total.open.contains(&0) {
        return Err("Services failed to open".into());
    }
    let saved = c.encode()?;
    if c.property(at(25, 28)).len() != 16
        || c.total.open[3..] != [1, 1]
        || c.edit(at(35, 28), at(35, 28), Erase) != 6
        || c.total.open[4] != 0
        || !c.undo(false)
        || saved != c.encode()?
    {
        return Err("Property ownership".into());
    }
    c.restore(&saved)?;
    if c.root(at(35, 28)) != at(33, 27) {
        return Err("Parcel reload".into());
    }
    Ok(
        serde_json::json!({"properties":true,"tiles":PLANE,"people":pop,"households":c.total.households,"dwarves":c.total.dwarves,"open":c.total.open,"undo_redo":true}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plane_boundaries() {
        for level in 0..4 {
            let first = level * PLANE;
            assert!(adjacent(first).all(|n| floor(n) == level));
            assert_eq!(adjacent(first + PLANE - 1).count(), 2);
            assert_eq!(area(first, first + SIDE + 1, Homes).len(), 4);
        }
        assert!(area(0, PLANE, Road).is_empty());
    }
    #[test]
    fn free_growth() {
        verify(46, [18, 12, 16, 30, 24]).unwrap();
    }
    #[test]
    fn separate_networks() {
        let mut c = City::new(46, [18, 12, 16, 60, 24]);
        c.edit(60, 66, Road);
        c.edit(70, 74, Road);
        c.edit(184, 190, Homes);
        c.edit(194, 195, Commerce);
        for _ in 0..15 {
            c.step();
        }
        assert_eq!(c.total.open[1], 0);
        c.edit(67, 69, Road);
        for _ in 0..10 {
            c.step();
        }
        assert!(c.total.open[1] > 0);
        let links = c.destinations(Commerce);
        assert_eq!(links[60], 61);
        c.edit(68, 68, Erase);
        assert_eq!(c.destinations(Commerce)[60], SIZE);
    }
}

#[test]
fn road_bill_is_atomic() {
    let mut c = City::new(2, [30; 5]);
    let quote = c.build_cost(10, 15, Road);
    let before = c.world.clone();
    assert_eq!(c.edit(10, 15, Road), 6);
    assert_eq!(before.finance.cash - c.world.finance.cash, quote);
    assert_eq!(c.build_cost(10, 15, Road), 0);
    assert!(c.undo(false));
    assert_eq!(c.world, before);
    c.finance_charge(c.world.finance.cash - 1);
    let empty = c.world.clone();
    assert_eq!(c.edit(10, 15, Road), 0);
    assert_eq!(c.world, empty);
}

#[test]
fn funded_route_workers_match_at_each_disruption() -> Result<(), String> {
    let mut serial = City::new(46, [36, 12, 16, 30, 24]);
    let p = tile(40, 48).unwrap();
    let m = p + PLANE;
    serial.edit(p, p + 20, Road);
    serial.edit(p + SIDE, p + SIDE + 17, Homes);
    serial.build_layer(m, m, Build::Stairs)?;
    serial.build_layer(m, m, Build::Lift)?;
    serial.build_layer(m, m + 5, Build::Dig)?;
    serial.edit(m, m + 5, Road);
    let mut parallel = serial.clone();
    for action in [Build::Stairs, Build::Lift, Build::Stairs, Build::Lift] {
        for (city, workers) in [(&mut serial, false), (&mut parallel, true)] {
            city.build_layer(m, m, action)?;
            city.rebuild_routes(workers);
            city.census();
            for _ in 0..180 {
                city.step();
            }
        }
        assert!(serial.network == parallel.network && serial.freight_net == parallel.freight_net);
        assert!(serial.encode()? == parallel.encode()? && !serial.world.finance.unlimited);
    }
    assert!(serial.total.people > 0 && serial.valid_finance());
    Ok(())
}

#[test]
fn river_keeps_its_channel_between_bridges() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let p = |x, z| tile(x, z).unwrap();
    for z in [59, 65] {
        assert_eq!(c.edit(p(22, z), p(41, z), Road), 20);
    }
    c.edit(p(22, 60), p(41, 64), Homes);
    let wet = (22..=41)
        .map(|x| p(x, 62))
        .find(|&i| river_tile(i))
        .unwrap();
    assert_eq!(c.edit(wet, wet, School), 0);
    assert!(c.build_layer(wet, wet, Build::Tree).is_err());
    for _ in 0..190 {
        c.step();
    }
    assert!(c.total.people > 0 && c.valid_finance() && !c.world.finance.unlimited);
    for (&id, l) in &c.world.lots {
        assert!(!river_tile(id) || l.kind.road());
    }
    assert_eq!(c.edit(p(102, 117), p(123, 117), Stone), 22);
    assert!(c.edit(p(105, 118), p(123, 121), Homes) > 0);
    for _ in 0..20 {
        c.step();
    }
    assert!(c.world.plots.keys().any(|&id| id < PLANE && id / SIDE > 96));
    c.restore(&c.encode()?)?;
    Ok(())
}

pub mod pacing;
