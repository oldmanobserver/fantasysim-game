//! Independent companies explore roadside ruins. Street ticks own travel,
//! including return of the relic. Camera and archive reads are pure.
use super::*;
use std::collections::VecDeque;
mod militia;
pub use militia::*;
mod board;
pub use board::*;
mod caves;
pub use caves::*;
mod ecology;
pub use ecology::*;
mod roster;
pub use roster::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruin {
    #[serde(default)]
    pub job: QuestKind,
    #[serde(default)]
    pub artisan: bool,
    #[serde(default)]
    pub contract: bool,
    #[serde(default)]
    pub party: Option<[u8; 2]>,
    #[serde(default)]
    pub setbacks: u8,
    #[serde(default)]
    pub mission: Mission,
    pub at: Id,
    pub former: Option<CastleKind>,
    pub gate: Id,
    pub founded: u64,
    #[serde(default)]
    pub beasts: u8,
    #[serde(default)]
    pub response: u8,
    pub pressure: u8,
    pub losses: u32,
    pub found: Option<u64>,
    pub returned: Option<u64>,
    pub company: Option<u8>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    #[serde(default)]
    pub withdrawn: Option<u64>,
    pub mapped: u8,
    #[serde(default)]
    pub passage: Option<Passage>,
    #[serde(default)]
    pub lock: u8,
    pub stranded: Option<u8>,
    pub depth: u8,
    pub carrying: bool,
    pub rescues: u8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestKind {
    #[default]
    Relic,
    Patrol,
    Escort,
}
impl QuestKind {
    pub fn pay(self) -> u8 {
        match self {
            Self::Relic => 4,
            Self::Patrol => 3,
            Self::Escort => 5,
        }
    }
    pub fn cost(self) -> u32 {
        4 + 2 * u32::from(self.pay())
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Relic => "Relic",
            Self::Patrol => "Patrol",
            Self::Escort => "Escort",
        }
    }
}
pub const ROOMS: [&str; 3] = ["Entry shaft", "Echo gallery", "Ember vault"];
impl Ruin {
    pub fn dungeon(&self) -> bool {
        self.contract && self.job == QuestKind::Relic && self.cave()
    }
    fn search(&mut self, team: &mut Company, heroes: &[Adventurer; 9], seed: u32) {
        if self.dungeon() {
            self.explore(team, heroes, seed);
        } else {
            team.study = (team.study + 1 + self.skill(heroes, 0)).min(12);
        }
    }
    fn valid_mission(&self) -> bool {
        let m = &self.mission;
        if !self.contract {
            return *m == Mission::default();
        }
        m.mapped <= if self.dungeon() { 3 } else { 0 }
            && m.depth <= m.mapped
            && m.stranded.is_none_or(|i| i < 9 && self.found.is_none())
            && (m.stranded.is_some() || m.depth == 0)
            && (!m.carrying || (m.stranded.is_some() && self.company.is_some()))
            && self.setbacks == m.rescues.saturating_add(u8::from(m.stranded.is_some()))
            && (!self.dungeon() || self.found.is_none() || m.mapped == 3)
    }

    pub fn cave(&self) -> bool {
        self.former.is_none() && self.at % 3 == 1
    }
    fn kind(&self) -> Id {
        self.at % 3
    }
    pub fn beast(&self) -> &'static str {
        ["Mire wolf", "Cave drake", "Thorn boar"][self.kind() as usize]
    }
    pub fn relic(&self) -> &'static str {
        match self.job {
            QuestKind::Escort => return "Lost courier",
            QuestKind::Patrol => return "Trail report",
            QuestKind::Relic => {}
        }
        match self.former {
            Some(CastleKind::Keep) => "Watch banner",
            Some(CastleKind::Refuge) => "Refuge bell",
            Some(CastleKind::Citadel) => "Bronze crown",
            None => ["Moon compass", "Ember seal", "Ivory harp"][self.kind() as usize],
        }
    }
    pub fn reward(&self) -> u64 {
        if self.job != QuestKind::Relic {
            return 2;
        }
        if self.former.is_some() {
            12
        } else {
            6
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Company {
    pub experience: u32,
    pub retreats: u32,
    pub route: Vec<Id>,
    pub progress: usize,
    pub study: u8,
    pub retreat: bool,
}
pub const COMPANIES: [&str; 3] = ["Willow guild", "Bronze lanterns", "Rose guard"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rescue {
    #[default]
    Guild,
    Recall,
    Retry,
}
impl Rescue {
    pub fn label(self) -> &'static str {
        match self {
            Self::Guild => "Aid: Guild",
            Self::Recall => "Aid: Recall",
            Self::Retry => "Aid: Retry",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wilds {
    #[serde(default)]
    pub militia: Militia,
    #[serde(default)]
    pub board: Board,
    #[serde(default)]
    pub rescue: Rescue,
    pub ruins: Vec<Ruin>,
    pub teams: [Company; 3],
    pub patrols_disabled: bool,
    #[serde(default)]
    pub contracts: bool,
    #[serde(default)]
    pub migrants: Vec<Migrant>,
    #[serde(default)]
    pub heroes: [Adventurer; 9],
}

impl City {
    pub(super) fn remember_castle(&mut self, at: Id, e: &Estate) {
        if !self.world.castle.parts.get(&at).is_some_and(|p| p.built) {
            return;
        }
        let day = self.day();
        let sites = &mut self.world.wilds.ruins;
        if sites.iter().any(|r| r.at == at) {
            return;
        }
        sites.push(Ruin {
            at,
            gate: e.gate,
            former: Some(e.kind),
            contract: false,
            job: QuestKind::Relic,
            artisan: false,
            party: None,
            mission: Mission::default(),
            setbacks: 0,
            founded: day,
            pressure: 0,
            beasts: 0,
            response: 0,
            losses: 0,
            found: None,
            returned: None,
            company: None,
        });
    }
    pub fn ruins_clear(&self, i: Id) -> bool {
        i < PLANE
            && !river_tile(i)
            && !self.world.lots.contains_key(&i)
            && !self.castle_reserved(i)
            && !self.street_reserved(i)
            && self.service_at(i).is_none()
            && self.surface_owner(i).is_none()
            && !self.world.strata.trees.contains(&i)
            && !self.world.strata.protected.contains(&i)
    }
    pub fn departure_status(&self, r: &Ruin, paused: bool) -> &'static str {
        let w = &self.world.wilds;
        if self.world.economy.residents.is_empty() {
            return "Waiting for residents";
        }
        if self.trail(r.at).is_none() {
            return "Clear a path to a road";
        }
        if !w.teams.iter().any(|t| t.route.is_empty()) {
            return "All companies are away";
        }
        if r.contract
            && !r
                .clone()
                .recruit(&w.heroes, self.world.ticks, self.threats_enabled())
        {
            return "Waiting for rested recruits";
        }
        if paused {
            "Resume to send explorers"
        } else {
            "Ready for the next departure"
        }
    }
    pub fn scout_ruin(&mut self) -> Result<usize, String> {
        self.discover(false)
    }
    pub fn rescue_policy(&mut self) {
        self.checkpoint();
        self.world.wilds.rescue = match self.world.wilds.rescue {
            Rescue::Guild => Rescue::Recall,
            Rescue::Recall => Rescue::Retry,
            Rescue::Retry => Rescue::Guild,
        };
    }
    pub fn toggle_contracts(&mut self) {
        self.checkpoint();
        self.world.wilds.contracts ^= true;
    }
    pub(super) fn guild_review(&mut self) {
        if self.world.wilds.board.active.is_some() {
            return;
        }
        self.den_review();
        self.review_discovery();
        self.post_bounty();
    }
    fn review_discovery(&mut self) {
        if !self.world.wilds.contracts
            || self.world.finance.unlimited
            || self.world.associations.bid(10).is_none()
            || self
                .world
                .wilds
                .ruins
                .iter()
                .any(|r| r.contract && r.mission.withdrawn.is_none() && r.returned.is_none())
        {
            return;
        }
        // Eligibility is checked again next week if there is no accessible land.
        let _ = self.discover(true);
    }
    pub(super) fn survey_site(&self, contract: bool) -> Result<Id, String> {
        let sites = &self.world.wilds.ruins;
        if sites.iter().filter(|r| r.former.is_none()).count() >= 12 {
            return Err("All twelve sites mapped".into());
        }
        let distance = |a: Id, b: Id| (a % SIDE).abs_diff(b % SIDE) + (a / SIDE).abs_diff(b / SIDE);
        let guilds: std::collections::BTreeSet<_> = self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.kind == services::Kind::Guild && s.served > 0)
            .filter_map(|s| s.road.map(|i| self.network[i as usize]))
            .collect();
        let mut candidates = Vec::new();
        for (&road, lot) in self.world.lots.range(..PLANE) {
            if !lot.kind.road()
                || self.network[road as usize] == SIZE
                || (contract && !guilds.contains(&self.network[road as usize]))
            {
                continue;
            }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                for n in 1..=7 {
                    let Some(i) = tile(
                        i32::from(road % SIDE) + dx * n,
                        i32::from(road / SIDE) + dz * n,
                    ) else {
                        break;
                    };
                    if !self.ruins_clear(i) {
                        break;
                    }
                    if n >= 4
                        && sites.iter().all(|s| distance(i, s.at) >= 5)
                        && adjacent(i).all(|a| self.ruins_clear(a))
                    {
                        let rank = u32::from(i).wrapping_mul(2654435761)
                            ^ self.world.seed.wrapping_mul(381201);
                        candidates.push((rank, i));
                    }
                }
            }
        }
        let (_, at) = candidates
            .into_iter()
            .min()
            .ok_or("Need open land beside a road")?;
        Ok(at)
    }
    fn discover(&mut self, contract: bool) -> Result<usize, String> {
        let at = self.survey_site(contract)?;
        let sites = &self.world.wilds.ruins;
        let mut job = QuestKind::Relic;
        let mut artisan = false;
        if contract {
            let ledger = &self.world.associations;
            let posted = ledger.quest_count();
            let last = sites.iter().rev().find(|r| r.contract).map(|r| r.job);
            if posted > 0 {
                if self.threats_enabled()
                    && last != Some(QuestKind::Patrol)
                    && (!self.world.wilds.migrants.is_empty()
                        || sites.iter().any(|r| r.setbacks > 0 || r.beasts > 1))
                {
                    job = QuestKind::Patrol;
                } else if last != Some(QuestKind::Escort)
                    && (ledger.bid(QuestKind::Escort.cost()).is_some()
                        || (posted % 3 == 1 && self.world.associations.grants))
                {
                    job = QuestKind::Escort;
                } else if ledger.bid(12).is_none() {
                    job = QuestKind::Patrol;
                }
            }
            let sponsor = ledger.bid(job.cost()).ok_or("Waiting for guild funds")?;
            self.world.associations.post_quest(sponsor, job.cost());
            artisan = sponsor == 1;
        } else {
            if self.world.finance.available() < 40 {
                return Err("Need 40 crowns to scout".into());
            }
            self.checkpoint();
            self.finance_charge(40);
        }
        let founded = self.day();
        self.world.wilds.ruins.push(Ruin {
            at,
            gate: at,
            former: None,
            contract,
            job,
            artisan,
            party: None,
            mission: Mission::default(),
            setbacks: 0,
            founded,
            pressure: 0,
            beasts: 0,
            response: 0,
            losses: 0,
            found: None,
            returned: None,
            company: None,
        });
        Ok(self.world.wilds.ruins.len() - 1)
    }
    fn trail(&self, at: Id) -> Option<Vec<Id>> {
        if !self.ruins_clear(at) {
            return None;
        }
        let mut queue = VecDeque::from([(at, 0)]);
        let mut parent = BTreeMap::from([(at, at)]);
        while let Some((i, n)) = queue.pop_front() {
            if n >= 16 {
                continue;
            }
            for a in adjacent(i) {
                if parent.contains_key(&a) {
                    continue;
                }
                if self.network[a as usize] != SIZE
                    && self.world.lots.get(&a).is_some_and(|l| l.kind.road())
                {
                    let mut path = vec![a, i];
                    while *path.last()? != at {
                        path.push(parent[path.last()?]);
                    }
                    return Some(path);
                }
                if self.ruins_clear(a) {
                    parent.insert(a, i);
                    queue.push_back((a, n + 1));
                }
            }
        }
        None
    }
    pub fn passable_trail(&self, route: &[Id]) -> bool {
        !route.is_empty()
            && self.network[route[0] as usize] != SIZE
            && route[1..].iter().all(|&a| self.ruins_clear(a))
    }
    pub fn guard_bonus(&self, road: Id) -> u16 {
        let d = &self.world.defense;
        let guards = if d.engaged()
            && d.rally
                .is_some_and(|r| self.network[r as usize] == self.network[road as usize])
        {
            d.guards.min(3)
        } else {
            0
        };
        guards
            + if self.world.wilds.patrols_disabled {
                0
            } else {
                self.estate_watch(road).min(6)
            }
    }
    pub(super) fn wilds_step(&mut self) -> bool {
        if self.world.wilds.ruins.is_empty() || !self.world.ticks.is_multiple_of(8) {
            return false;
        }
        let mut changed = false;
        let day = self.day();
        let hostile = self.threats_enabled();
        let mut w = std::mem::take(&mut self.world.wilds);
        self.world.wilds.patrols_disabled = w.patrols_disabled;
        w.board.travel(self, &w.heroes);
        if !hostile {
            w.migrants.clear();
        } else if self.world.ticks.is_multiple_of(40) {
            w.disperse(self);
        }
        // Rotate contract priority to prevent repeated retreats at the
        // first three sites from starving every later discovery.
        let start = (self.world.ticks / 80 % w.ruins.len() as u64) as usize;
        let patrols: Vec<_> = w
            .ruins
            .iter()
            .filter(|r| {
                r.job == QuestKind::Patrol && r.returned.is_some_and(|d| day.saturating_sub(d) < 14)
            })
            .map(|r| r.at)
            .collect();
        let (a, b) = w.ruins.split_at_mut(start);
        for r in b.iter_mut().chain(a) {
            if r.returned.is_some() {
                continue;
            }
            let census = self.world.ticks.is_multiple_of(40);
            if !hostile {
                r.pressure = 0;
                r.beasts = 0;
                r.response = 0;
            } else if census && r.found.is_none() {
                // Packs grow even while all companies are busy.
                r.beasts = if self.ruins_clear(r.at) {
                    (r.beasts + 1).min(4)
                } else {
                    0
                };
                r.pressure = r.beasts * 2;
            }
            if r.mission.withdrawn.is_some() {
                continue;
            }
            if r.company.is_none()
                && self.world.ticks.is_multiple_of(80)
                && !self.world.economy.residents.is_empty()
            {
                if let Some((index, t)) = w
                    .teams
                    .iter_mut()
                    .enumerate()
                    .find(|(_, t)| t.route.is_empty())
                {
                    if let Some(path) = self.trail(r.at) {
                        if !r.recruit(&w.heroes, self.world.ticks, hostile) {
                            continue;
                        }
                        t.route = path;
                        r.company = Some(index as u8);
                    }
                }
            }
            let Some(k) = r.company else {
                continue;
            };
            let t = &mut w.teams[usize::from(k)];
            if !self.passable_trail(&t.route) {
                if self.world.ticks.is_multiple_of(80) {
                    if let Some(route) = self.trail(r.at) {
                        t.progress = if r.found.is_some() || r.mission.carrying {
                            route.len() - 1
                        } else {
                            0
                        };
                        t.route = route;
                        t.study = 0;
                    } else if r.found.is_none() && !r.mission.carrying {
                        t.route.clear();
                        t.progress = 0;
                        t.study = 0;
                        t.retreat = false;
                        r.party = None;
                        r.company = None;
                    }
                }
                continue;
            }
            let guard = self.guard_bonus(t.route[0]) + u16::from(w.militia.ready > 0);
            if hostile && r.found.is_none() && census {
                let network = self.network[t.route[0] as usize];
                let watch = self.world.services.sites.values().any(|s| {
                    s.kind == services::Kind::Watch
                        && s.staff > 0
                        && s.road.is_some_and(|i| self.network[i as usize] == network)
                });
                // Volunteers escort the next attempt after a guild casualty.
                let escort = if !t.retreat && !self.world.economy.residents.is_empty() {
                    r.setbacks.saturating_mul(2)
                } else {
                    0
                };
                let patrol = patrols.iter().any(|&at| {
                    (at % SIDE).abs_diff(r.at % SIDE) + (at / SIDE).abs_diff(r.at / SIDE) <= 14
                });
                r.response = escort
                    .saturating_add(2 * u8::from(watch) + u8::from(patrol))
                    .min(5);
                if guard + u16::from(r.response) >= 2 {
                    r.beasts = r.beasts.saturating_sub(1);
                }
                r.pressure = r.beasts * 2;
            }
            if t.retreat || r.found.is_some() || r.mission.carrying {
                if t.progress > 0 {
                    if r.job == QuestKind::Escort
                        && r.found.is_some()
                        && !self.world.ticks.is_multiple_of(16)
                    {
                        continue;
                    }
                    t.progress -= 1;
                    continue;
                }
                if r.mission.carrying {
                    let id = r.mission.stranded.take().expect("validated rescue");
                    let rest = 720 >> r.skill(&w.heroes, 1);
                    w.heroes[id as usize].ready = self.world.ticks.saturating_add(rest);
                    r.mission.depth = 0;
                    r.mission.carrying = false;
                    r.mission.rescues = r.mission.rescues.saturating_add(1);
                    // Never abandon a casualty. Decide on a further attempt only at home.
                    let sponsor = &self.world.associations;
                    let funds = if r.artisan {
                        sponsor.artisan_fund()
                    } else {
                        sponsor.guild_fund()
                    };
                    let recall = match w.rescue {
                        Rescue::Recall => true,
                        Rescue::Retry => false,
                        Rescue::Guild => r.job != QuestKind::Relic && funds < 10 && r.pressure >= 6,
                    };
                    if recall || r.mission.rescues >= 2 {
                        r.mission.withdrawn = Some(day);
                    }
                    r.company = None;
                    r.party = None;
                    changed = true;
                } else if t.retreat {
                    r.company = None;
                    r.party = None;
                    t.retreat = false;
                    t.retreats = t.retreats.saturating_add(1);
                } else {
                    r.returned = Some(day);
                    r.payday(&mut w.heroes);
                    t.experience = t.experience.saturating_add(1);
                    let points = &mut self.world.services.research;
                    *points = points.saturating_add(r.reward());
                    changed = true;
                }
                t.route.clear();
                t.study = 0;
            } else if t.progress + 1 < t.route.len() {
                t.progress += 1;
            } else if r.mission.stranded.is_some() {
                // The relief party retraces known chambers. No second bounty.
                if t.study < r.mission.depth * 4 {
                    t.study += 2;
                } else {
                    r.mission.carrying = true;
                }
            } else if hostile
                && u16::from(r.pressure)
                    + u16::from(t.study >= 4 && r.mission.passage == Some(Passage::Cache))
                    > 3 + guard
                        + u16::from(t.study >= 4 && r.mission.passage == Some(Passage::Gallery))
                        + u16::from(r.response)
                        + u16::from(r.skill(&w.heroes, 2))
                        + t.experience.min(5) as u16
            {
                t.retreat = true;
                r.injury(&mut w.heroes, self.world.ticks);
                if let Some([lead, _]) = r.party {
                    r.mission.depth = r.depth(t);
                    r.mission.stranded = Some(lead);
                    changed = true;
                }
                if !r.contract && r.losses < 40 && self.finance_charge(4) {
                    r.losses = r.losses.saturating_add(4);
                }
            } else {
                if r.job == QuestKind::Patrol {
                    r.beasts = r.beasts.saturating_sub(1);
                    r.pressure = r.beasts * 2;
                    t.study = (t.study + 3).min(12);
                } else if r.job == QuestKind::Escort {
                    t.study = (t.study + 4).min(12);
                } else {
                    r.search(t, &w.heroes, self.world.seed);
                }
                if t.study >= 12 {
                    if hostile
                        && r.job != QuestKind::Patrol
                        && r.beasts > 0
                        && w.migrants.len() < 12
                    {
                        w.migrants.push(Migrant {
                            at: r.at,
                            species: r.kind() as u8,
                            remaining: 24,
                        });
                    }
                    r.found = Some(day);
                    r.beasts = 0;
                    r.pressure = 0;
                    changed = true;
                }
            }
        }
        self.world.wilds = w;
        changed
    }
    pub(super) fn valid_wilds(&self) -> bool {
        let w = &self.world.wilds;
        if w.militia.wounded.len() > 6
            || w.militia
                .wounded
                .values()
                .any(|&end| end > self.world.ticks.saturating_add(7 * 720))
            || !w.militia.valid(self.threats_enabled())
            || !w
                .board
                .valid(w, self.world.ticks, self.world.associations.hunts())
            || w.migrants.len() > 12
            || w.migrants
                .iter()
                .any(|a| a.at >= PLANE || a.species > 2 || !(1..=24).contains(&a.remaining))
        {
            return false;
        }
        if !self.world.associations.balanced_quests(&w.ruins)
            || w.ruins.iter().filter(|r| r.former.is_none()).count() > 12
            || w.ruins
                .iter()
                .filter(|r| r.contract && r.mission.withdrawn.is_none() && r.returned.is_none())
                .count()
                > 1
        {
            return false;
        }
        if w.ruins.iter().any(|r| r.contract && r.former.is_some())
            || !w.valid_roster(self.world.ticks)
        {
            return false;
        }
        let mut occupied = std::collections::BTreeSet::new();
        let mut active = [false; 3];
        for r in &w.ruins {
            if (!r.contract && (r.artisan || r.job != QuestKind::Relic))
                || r.mission.withdrawn.is_some_and(|d| {
                    d < r.founded
                        || d > self.day()
                        || r.company.is_some()
                        || r.found.is_some()
                        || r.mission.rescues == 0
                        || r.mission.stranded.is_some()
                })
                || !r.valid_passage(self.world.seed)
                || !r.valid_mission()
                || r.beasts > 4
                || r.response > 5
                || (r.found.is_some() && r.beasts > 0)
                || (!r.contract && r.setbacks != 0)
                || r.losses > 40
                || r.at >= PLANE
                || r.gate >= PLANE
                || !occupied.insert(r.at)
                || r.pressure > 8
                || r.founded == 0
                || r.founded > self.day()
                || r.found
                    .is_some_and(|d| d < r.founded || d > self.day() || r.company.is_none())
                || r.returned
                    .is_some_and(|d| d > self.day() || r.found.is_none_or(|f| d < f))
            {
                return false;
            }
            if let Some(i) = r.company {
                let k = usize::from(i);
                if k >= 3 {
                    return false;
                }
                if r.returned.is_none() {
                    if (w.teams[k].study == 12 && r.found.is_none() && r.mission.stranded.is_none())
                        || active[k]
                        || w.teams[k].route.last() != Some(&r.at)
                    {
                        return false;
                    }
                    active[k] = true;
                }
            }
        }
        w.teams.iter().enumerate().all(|(k, t)| {
            if !active[k] {
                return t.route.is_empty() && t.progress == 0 && t.study == 0 && !t.retreat;
            }
            (2..=17).contains(&t.route.len())
                && t.progress < t.route.len()
                && t.study <= 12
                && t.route.iter().all(|&a| a < PLANE)
                && t.route
                    .windows(2)
                    .all(|p| adjacent(p[0]).any(|i| i == p[1]))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 48).unwrap();
        c.edit(a, a + 18, Road);
        c.edit(a + SIDE, a + SIDE + 18, Homes);
        for _ in 0..32 {
            c.step();
        }
        c
    }
    #[test]
    fn career_gear_and_training() -> Result<(), String> {
        let mut c = town();
        c.scout_ruin()?;
        let w = &mut c.world.wilds;
        let r = &mut w.ruins[0];
        r.party = Some([0, 1]);
        for _ in 0..4 {
            r.payday(&mut w.heroes);
        }
        assert_eq!(w.heroes[0].gear(0), "Lamp");
        assert_eq!(w.heroes[1].purse, 12);
        assert_eq!(r.skill(&w.heroes, 0), 3);
        r.injury(&mut w.heroes, 100);
        assert_eq!(w.heroes[0].ready, 190);
        Ok(())
    }
    #[test]
    fn guild_return_and_injury() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        for _ in 0..7 * 720 {
            c.step();
        }
        assert!(c.world.wilds.ruins[0].returned.is_some());
        let heroes = c.world.wilds.heroes;
        assert_eq!(heroes.iter().map(|h| h.purse).sum::<u8>(), 8);
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        for _ in 0..720 {
            copy.step();
        }
        assert_eq!(heroes, copy.world.wilds.heroes);
        let mut r = c.world.wilds.ruins[0].clone();
        let mut roster = heroes;
        assert!(r.recruit(&roster, 1, true));
        let injured = r.party.unwrap()[0];
        r.injury(&mut roster, 1);
        assert!(r.recruit(&roster, 2, true));
        assert!(!r.party.unwrap().contains(&injured) && r.has_role(1));
        c.world.wilds.heroes[0].purse += 1;
        assert!(!c.valid_wilds());
        Ok(())
    }
    #[test]
    fn rescue_after_guild_injury() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..8 * 720 {
            c.step();
            if c.world.wilds.heroes.iter().any(|h| h.wounds > 0) {
                break;
            }
        }
        assert!(c.world.wilds.ruins[0].setbacks > 0);
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        for _ in 0..1440 {
            c.step();
            copy.step();
        }
        assert!(c.world == copy.world);
        let r = &c.world.wilds.ruins[0];
        assert!(r.returned.is_some() && r.response > 0);
        assert!(r.mission.rescues > 0 && r.mission.stranded.is_none());
        assert_eq!(r.mission.mapped, 3);
        assert_eq!((r.beasts, r.losses), (0, 0));
        assert_eq!(c.world.wilds.heroes.iter().map(|h| h.purse).sum::<u8>(), 8);
        Ok(())
    }
    #[test]
    fn rescue_waits_for_a_clear_trail() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..6000 {
            c.step();
            if c.world
                .wilds
                .ruins
                .first()
                .is_some_and(|r| r.mission.carrying)
            {
                break;
            }
        }
        let r = &c.world.wilds.ruins[0];
        assert!(r.mission.carrying);
        let at = r.at;
        c.world.strata.protected.insert(at);
        for _ in 0..720 {
            c.step();
        }
        assert!(c.world.wilds.ruins[0].mission.carrying);
        assert_eq!(c.world.associations.quest_count(), 1);
        c.world.strata.protected.remove(&at);
        for _ in 0..1440 {
            c.step();
        }
        let r = &c.world.wilds.ruins[0];
        assert!(r.returned.is_some() && r.mission.rescues == 1);
        Ok(())
    }
    #[test]
    fn recall_recovers_survivor_and_releases_board() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        c.rescue_policy();
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..9 * 720 {
            c.step();
        }
        let w = &c.world.wilds;
        assert!(w.ruins[0].mission.withdrawn.is_some());
        assert_eq!(w.ruins[0].mission.rescues, 1);
        assert!(w.heroes.iter().all(|h| h.purse == 0 && h.renown == 0));
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        copy.rescue_policy();
        for _ in 0..21 * 720 {
            copy.step();
        }
        assert!(copy.world.wilds.ruins.len() > 1);
        assert!(copy.world.wilds.ruins[0].returned.is_none());
        Ok(())
    }
    #[test]
    fn rival_sponsors() -> Result<(), String> {
        use services::Kind::{Forge, Guild};
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(12, 44).unwrap();
        c.edit(a, a + 44, Road);
        c.edit(a + SIDE, a + SIDE + 25, Homes);
        for (i, k) in [Guild, Forge].into_iter().enumerate() {
            c.place_service(a + 4 * i as Id - k.size() * SIDE, k)?;
        }
        c.edit(a + 10 - 2 * SIDE, a + 15 - SIDE, Commerce);
        c.edit(a + 17 - SIDE, a + 21 - SIDE, Industry);
        c.edit(a + 23 - 4 * SIDE, a + 34 - SIDE, Farms);
        c.association_policy(true);
        c.association_policy(false);
        c.toggle_contracts();
        for _ in 0..120 * 720 {
            c.step();
        }
        let sites = &c.world.wilds.ruins;
        assert!(
            sites.iter().any(|r| r.artisan) && sites.iter().any(|r| !r.artisan),
            "{:?} {}",
            c.world.associations.lines(),
            sites.len()
        );
        assert!(c.valid_wilds() && c.valid_finance());
        c.world.wilds.ruins[0].artisan ^= true;
        assert!(!c.valid_wilds());
        Ok(())
    }
    #[test]
    fn displaced_pack_finds_a_den() -> Result<(), String> {
        let mut c = town();
        c.scout_ruin()?;
        let mut w = c.world.wilds.clone();
        let r = &w.ruins[0];
        w.migrants.push(Migrant {
            at: adjacent(r.at).next().unwrap(),
            species: r.kind() as u8,
            remaining: 24,
        });
        w.disperse(&c);
        assert!(w.migrants.is_empty());
        assert_eq!(w.ruins[0].pressure, 2);
        Ok(())
    }
    #[test]
    #[ignore = "annual contract comparison"]
    fn year_of_contracts() -> Result<(), String> {
        for hostile in [false, true] {
            for (seed, dues) in [
                (46, false),
                (47, false),
                (48, false),
                (97, false),
                (97, true),
            ] {
                let mut c = guild_seed(seed)?;
                if dues {
                    c.association_policy(true);
                    c.association_policy(false);
                }
                c.toggle_contracts();
                if hostile {
                    c.defense_action(0, DefenseAction::Threats)?;
                }
                let mut peak = 0;
                let mut moves = 0;
                for day in 1..=365 {
                    for _ in 0..720 {
                        c.step();
                        if c.world.ticks.is_multiple_of(40) && !c.world.wilds.migrants.is_empty() {
                            moves += 1;
                        }
                    }
                    peak = peak.max(c.world.associations.guild_fund());
                    if day % 30 == 0 {
                        let bytes = c.encode()?;
                        c.restore(&bytes)?;
                    }
                }
                let w = &c.world.wilds;
                let done = w.ruins.iter().filter(|r| r.returned.is_some()).count();
                let rescues = w
                    .ruins
                    .iter()
                    .map(|r| usize::from(r.mission.rescues))
                    .sum::<usize>();
                let wounds = w.heroes.iter().map(|h| h.wounds).sum::<u32>();
                let equipped = w.heroes.iter().filter(|h| h.equipped()).count();
                let jobs = [QuestKind::Relic, QuestKind::Patrol, QuestKind::Escort]
                    .map(|j| w.ruins.iter().filter(|r| r.job == j).count());
                println!("jobs={jobs:?} hostile={hostile} seed={seed} dues={dues} posted={} done={done} wounds={wounds} rescues={rescues} equipped={equipped} movement_samples={moves} fund={} peak={peak}",w.ruins.len(),c.world.associations.guild_fund());
                assert!(c.valid_wilds() && c.valid_finance() && done > 0);
                assert_eq!(wounds as usize, rescues);
                assert_eq!(
                    w.ruins.len(),
                    done + w
                        .ruins
                        .iter()
                        .filter(|r| r.mission.withdrawn.is_some())
                        .count()
                );
                assert_eq!(
                    w.heroes
                        .iter()
                        .map(|h| usize::from(h.purse) + 4 * usize::from(h.equipped()))
                        .sum::<usize>(),
                    w.ruins
                        .iter()
                        .filter(|r| r.returned.is_some())
                        .map(|r| 2 * usize::from(r.job.pay()))
                        .sum::<usize>()
                );
            }
        }
        Ok(())
    }
    #[test]
    fn underground_replay() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        for _ in 0..5040 {
            c.step();
            if c.world
                .wilds
                .ruins
                .first()
                .is_some_and(|r| r.mission.mapped == 2)
            {
                break;
            }
        }
        assert_eq!(c.world.wilds.ruins[0].mission.mapped, 2);
        let cave = &c.world.wilds.ruins[0];
        assert_eq!(cave.mission.passage, Some(Passage::Cache));
        assert_eq!(
            cave.depth(&c.world.wilds.teams[cave.company.unwrap() as usize]),
            2
        );
        assert!((0..64).any(|seed| cave.passages(seed).len() != cave.passages(46).len()));
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        for _ in 0..240 {
            c.step();
            copy.step();
        }
        assert!(copy.world == c.world);
        let r = &mut c.world.wilds.ruins[0];
        assert!(r.returned.is_some() && r.mission.mapped == 3);
        assert!(r.cache() && c.world.wilds.heroes[r.party.unwrap()[0] as usize].rare);
        r.mission.stranded = Some(9);
        assert!(!c.valid_wilds());
        Ok(())
    }
    #[test]
    fn warden_repeat_hunts() -> Result<(), String> {
        let mut c = guild_town()?;
        c.toggle_contracts();
        c.toggle_bounties();
        for _ in 0..120 * 720 {
            c.step();
        }
        let n = c.world.wilds.ruins.len();
        assert!(c.world.wilds.board.surveys >= 3);
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..14 * 720 {
            c.step();
            if c.world.wilds.board.active.is_some() {
                break;
            }
        }
        let at = c.world.wilds.board.active.as_ref().unwrap().site;
        c.world.strata.protected.insert(at);
        for _ in 0..720 {
            c.step();
        }
        assert!(c.world.wilds.board.active.is_some());
        c.world.strata.protected.remove(&at);
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        for _ in 0..60 * 720 {
            copy.step();
            c.step();
        }
        assert!(copy.world == c.world);
        let w = &c.world.wilds;
        println!(
            "sites={n} surveys={} hunts={}",
            w.board.surveys, w.board.hunts
        );
        assert!(w.board.hunts >= 3 && w.ruins.len() == n && c.valid_finance() && c.valid_wilds());
        c.world.wilds.board.wages[0] += 2;
        assert!(!c.valid_wilds());
        Ok(())
    }
    #[test]
    fn guild_scouting() -> Result<(), String> {
        let mut c = guild_town()?;
        for _ in 0..7 * 720 {
            c.step();
        }
        assert!(c.world.wilds.ruins.is_empty());
        let before = c.world.associations.guild_fund();
        assert!(before >= 12);
        c.toggle_contracts();
        c.guild_review();
        c.guild_review();
        assert_eq!(c.world.wilds.ruins.len(), 1);
        assert_eq!(before - 12, c.world.associations.guild_fund());
        assert!(c.world.wilds.ruins[0].contract && c.valid_finance());
        let mut copy = town();
        copy.restore(&c.encode()?)?;
        assert!(copy.world == c.world);
        Ok(())
    }
    #[test]
    fn muster_weekly_budget_and_peace() -> Result<(), String> {
        let mut c = guild_town()?;
        c.muster_policy(Muster::Budget);
        c.muster_week();
        assert_eq!(c.world.wilds.militia.ready, 0);
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..5040 {
            c.step();
        }
        let m = &c.world.wilds.militia;
        assert!(m.ready > 0 && m.ready <= 3);
        assert_eq!(m.spent, u64::from(m.ready) * 2);
        c.restore(&c.encode()?)?;
        let cash = c.world.finance.cash;
        c.finance_charge(cash - 502);
        c.muster_week();
        assert_eq!(c.world.finance.cash, 500);
        assert_eq!(c.world.wilds.militia.ready, 1);
        c.defense_action(0, DefenseAction::Threats)?;
        assert_eq!(c.world.wilds.militia.ready, 0);
        assert!(c.valid_finance() && c.valid_wilds());
        Ok(())
    }
    fn guild_town() -> Result<City, String> {
        guild_seed(46)
    }
    fn guild_seed(seed: u32) -> Result<City, String> {
        let mut c = City::new(seed, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.place_service(a + 2 - 2 * SIDE, services::Kind::Guild)?;
        c.association_policy(true);
        Ok(c)
    }
    #[test]
    fn ruin_patrol_and_return() -> Result<(), String> {
        let mut c = town();
        for _ in 0..3 {
            c.scout_ruin()?;
        }
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..170 {
            c.step();
        }
        let mut other = town();
        other.restore(&c.encode()?)?;
        for _ in 0..260 {
            other.step();
            c.step();
        }
        assert!(c.world == other.world);
        assert!(c.world.wilds.teams.iter().any(|t| t.retreats > 0));
        c.defense_action(0, DefenseAction::Threats)?;
        for _ in 0..520 {
            c.step();
        }
        assert!(c.world.wilds.ruins.iter().all(|r| r.returned.is_some()));
        assert!(c.world.services.research >= 18);
        let w = c.world.wilds.clone();
        c.restore(&c.encode()?)?;
        for _ in 0..400 {
            c.step();
        }
        assert_eq!(c.world.wilds, w);
        Ok(())
    }
    #[test]
    fn remember_own_keep() -> Result<(), String> {
        let mut c = town();
        let root = tile(44, 46).unwrap();
        c.place_estate(root, CastleKind::Keep)?;
        for _ in 0..40 {
            c.step();
        }
        let road = tile(44, 48).unwrap();
        assert_eq!(c.guard_bonus(road), 2);
        c.world.wilds.patrols_disabled = true;
        assert_eq!(c.guard_bonus(road), 0);
        c.erase_estate(root)?;
        assert_eq!(c.world.wilds.ruins[0].at, root);
        assert!(c.undo(false));
        assert!(c.world.wilds.ruins.is_empty());
        assert!(c.undo(true));
        for _ in 0..350 {
            c.step();
        }
        assert!(c.world.wilds.ruins[0].returned.is_some());
        c.restore(&c.encode()?)?;
        let mut book = book::Export::new(&c, c.day());
        while !book.step() {}
        let text = String::from_utf8(book.finish()?).unwrap();
        assert!(text.contains("Watch banner"));
        let mut bad = town();
        bad.world = c.world.clone();
        bad.world.wilds.ruins[0].company = Some(99);
        let before = c.encode()?;
        assert!(c.restore(&bad.encode()?).is_err());
        assert_eq!(before, c.encode()?);
        Ok(())
    }
}
