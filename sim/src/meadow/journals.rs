//! Daily snapshots of living street residents. IDs are never recycled.
//! Historical projections hold the last street sample and inventories fixed.
use super::*;

const KEEP: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Event {
    Home(Id),
    FormerHome(Id),
    Job(Id),
    Left(Id),
    Friend(u64),
    Farewell(u64),
    Gathering(services::Kind),
    Feast(Id),
    Hungry,
    Fed,
    Gave(u64),
    Received(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    // Cache the inherited family line even after a move or the parent's death.
    #[serde(default)]
    family: Option<(u64, u8)>,
    home: Id,
    job: Option<Id>,
    hungry: bool,
    friend: Option<u64>,
    #[serde(default)]
    meetings: u32,
    #[serde(default)]
    met_day: u64,
    events: VecDeque<(u64, Event)>,
}
impl Page {
    fn note(&mut self, day: u64, event: Event) {
        if self.events.len() == KEEP {
            self.events.pop_front();
        }
        self.events.push_back((day, event));
    }
    fn record(&mut self, day: u64, job: Option<Id>, hungry: bool) {
        if self.job != job {
            if let Some(id) = self.job {
                self.note(day, Event::Left(id));
            }
            if let Some(id) = job {
                self.note(day, Event::Job(id));
            }
            self.job = job;
        }
        if self.hungry != hungry {
            self.note(day, if hungry { Event::Hungry } else { Event::Fed });
            self.hungry = hungry;
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journals {
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub favorites: std::collections::BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    favorite_places: std::collections::BTreeSet<Id>,
    last_tick: u64,
    pages: BTreeMap<u64, Page>,
    shared: u64,
}

impl Journals {
    pub(super) fn move_favorite_place(&mut self, old: Id, new: Id) {
        if self.favorite_places.remove(&old) {
            self.favorite_places.insert(new);
        }
    }

    pub(super) fn feast(&mut self, who: u64, site: Id, day: u64) {
        if let Some(p) = self.pages.get_mut(&who) {
            p.note(day, Event::Feast(site));
        }
    }
    pub(super) fn gathered(&mut self, id: u64, kind: services::Kind, day: u64) {
        if let Some(page) = self.pages.get_mut(&id) {
            if !page.events.contains(&(day, Event::Gathering(kind))) {
                page.note(day, Event::Gathering(kind));
            }
        }
    }
    pub(super) fn meetings(&self, id: u64) -> u32 {
        self.pages.get(&id).map_or(0, |p| p.meetings)
    }
    pub(super) fn peer(&self, id: u64) -> Option<u64> {
        self.pages.get(&id)?.friend
    }

    pub(super) fn shared_outing(&mut self, a: u64, b: u64, day: u64) {
        if self.peer(a) != Some(b) || self.peer(b) != Some(a) {
            return;
        }
        for id in [a, b] {
            let page = self.pages.get_mut(&id).unwrap();
            if page.met_day != day {
                page.met_day = day;
                page.meetings = page.meetings.saturating_add(1);
            }
        }
    }

    pub(super) fn moved(&mut self, id: u64, dest: Id, day: u64) {
        if let Some(page) = self.pages.get_mut(&id) {
            for (_, event) in &mut page.events {
                if let Event::Home(old) = *event {
                    *event = Event::FormerHome(old);
                }
            }
            page.home = dest;
            page.note(day, Event::Home(dest));
        }
    }
    pub(super) fn entries(&self) -> usize {
        self.pages.len()
    }
}
pub fn address(id: Id) -> String {
    named_address(id, id)
}

fn named_address(id: Id, gate: Id) -> String {
    let vertical = id.abs_diff(gate) == 1;
    let (along, across) = if vertical {
        (id % PLANE / SIDE, gate % SIDE)
    } else {
        (id % SIDE, gate % PLANE / SIDE)
    };
    let number = if id == gate {
        along + 1
    } else {
        along * 2 + 1 + u16::from(id > gate)
    };
    let stem = [
        "Ash", "Briar", "Hazel", "Oak", "Elm", "Ivy", "Beech", "Fox", "Rose", "Pine", "Moss",
        "Pear", "Lark", "Snow", "Willow", "Alder",
    ][usize::from(across) % 16];
    let tail =
        ["", "bank", "mere", "field", "wood", "hill", "vale", "brook"][usize::from(across) / 16];
    let suffix = if vertical { "Lane" } else { "Street" };
    let level = match floor(id) {
        1 => "Mine ",
        2 => "Canopy ",
        3 => "Loft ",
        _ => "",
    };
    format!("{level}{number} {stem}{tail} {suffix}")
}

// Preserve every legacy combination. In newly mixed lines a given name
// may come from either parent. An inherited surname always uses the
// original family key, so a new sibling cannot change the family name.
fn name_tradition(id: u64, roots: u8) -> u8 {
    if roots <= 7 || roots.is_power_of_two() {
        return roots;
    }
    let ticket = id.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32;
    let mut index = ticket % u64::from(roots.count_ones());
    for bit in 0..u8::BITS {
        if roots & (1 << bit) != 0 {
            if index == 0 {
                return 1 << bit;
            }
            index -= 1;
        }
    }
    roots
}

pub(super) fn given_name(id: u64, roots: u8) -> &'static str {
    let given = match name_tradition(id, roots) {
        8 => [
            "Tavi", "Merren", "Pella", "Orbin", "Nib", "Elka", "Tibben", "Wenna", "Perrit", "Ista",
            "Ollo", "Kipra", "Venn", "Bindi", "Dabren", "Tessa",
        ],
        16 => [
            "Merrybell",
            "Robin",
            "Dilly",
            "Jory",
            "Tansy",
            "Milo",
            "Poppy",
            "Perry",
            "Della",
            "Wren",
            "Hal",
            "Minta",
            "Clover",
            "Ned",
            "Fennel",
            "Elsie",
        ],
        32 => [
            "Azara", "Varesh", "Iskar", "Nyra", "Tazir", "Soreth", "Kessa", "Dravin", "Azhir",
            "Vaska", "Sariel", "Ivara", "Rhaz", "Tirra", "Zarek", "Oriss",
        ],
        64 => [
            "Goran", "Rokka", "Uren", "Dara", "Korga", "Marek", "Yorra", "Gral", "Rovan", "Usha",
            "Thora", "Varo", "Norga", "Aruk", "Sava", "Torren",
        ],
        128 => [
            "Zib", "Ketti", "Brik", "Yana", "Rigga", "Nix", "Mib", "Kiva", "Zel", "Gitta", "Tekk",
            "Riz", "Viki", "Zuna", "Bex", "Drix",
        ],
        2 => [
            "Dagna", "Borin", "Orik", "Astrid", "Tova", "Gimliar", "Vera", "Garr", "Bera", "Kora",
            "Ulf", "Gerta", "Tarn", "Runa", "Dori", "Falk",
        ],
        4 => [
            "Neris", "Aelira", "Thalen", "Lyra", "Fael", "Eryl", "Linde", "Sylan", "Maia", "Laer",
            "Oriel", "Aster", "Nell", "Veya", "Ari", "Fae",
        ],
        _ => [
            "Aster", "Rowan", "Sage", "Pip", "Elm", "Juno", "Ivy", "Finch", "Otis", "Ash", "Bram",
            "Rue", "Lark", "Nell", "Kit", "Sorrel",
        ],
    };
    given[id as usize % 16]
}

fn personal_name(id: u64, roots: u8, family: (u64, u8)) -> String {
    let (prefix, suffix) = match name_tradition(family.0, family.1) {
        8 => (
            [
                "Copper", "Brass", "Amber", "Glass", "Spark", "Quill", "Clock", "Bell",
            ],
            [
                "wick", "spring", "wheel", "gear", "pin", "lock", "chime", "whistle",
            ],
        ),
        16 => (
            [
                "Apple", "Barley", "Honey", "Cider", "Bramble", "Hazel", "Pear", "Berry",
            ],
            [
                "bank", "hollow", "dale", "gate", "mead", "croft", "row", "hedge",
            ],
        ),
        32 => (
            [
                "Ember", "Dawn", "Cloud", "Cinder", "Bronze", "Opal", "Flame", "Sky",
            ],
            [
                "crest", "spire", "scale", "wing", "fall", "watch", "flare", "reach",
            ],
        ),
        64 => (
            [
                "Storm", "High", "Wolf", "Rain", "Swift", "North", "Wild", "River",
            ],
            [
                "ridge", "step", "peak", "song", "field", "path", "mere", "heart",
            ],
        ),
        128 => (
            [
                "Penny", "Twine", "Patch", "Reed", "Tin", "Moss", "Slate", "Lantern",
            ],
            [
                "bridge", "knot", "wick", "stitch", "run", "stone", "mill", "key",
            ],
        ),
        2 => (
            [
                "Iron", "Deep", "Bram", "Rune", "Stone", "Flint", "Fire", "Grey",
            ],
            [
                "hall", "helm", "forge", "beard", "hand", "vein", "ore", "peak",
            ],
        ),
        4 => (
            [
                "Moon", "Silver", "Sun", "Mist", "Leaf", "Rose", "Lark", "Star",
            ],
            [
                "leaf", "wood", "veil", "wind", "dew", "bow", "song", "bloom",
            ],
        ),
        _ => (
            [
                "Ash", "West", "Black", "Oak", "Red", "Fox", "Birch", "White",
            ],
            [
                "ford", "field", "brook", "hill", "wood", "vale", "bank", "well",
            ],
        ),
    };
    let key = family.0.saturating_sub(1) as usize;
    // Rotate over blocks of given names so namesakes meet different surnames.
    let n = (key % 16 * 17 + key / 16) % 64;
    format!(
        "{} {}{}",
        given_name(id, roots),
        prefix[n % 8],
        suffix[n / 8]
    )
}
impl City {
    pub fn street_address(&self, id: Id) -> String {
        named_address(id, self.world.plots.get(&id).map_or(id, |p| p.front))
    }
    pub fn workplace_site(&self, who: u64) -> Option<Id> {
        self.world
            .services
            .sites
            .iter()
            .find_map(|(&id, s)| s.workers.contains(&who).then_some(id))
            .or_else(|| {
                self.world
                    .castle
                    .estates
                    .iter()
                    .find_map(|(&id, s)| s.workers.contains(&who).then_some(id))
            })
            .or_else(|| self.world.economy.residents.get(&who)?.job)
    }
    pub fn journal_friend(&self, who: u64) -> Option<u64> {
        self.world
            .journals
            .pages
            .get(&who)?
            .friend
            .filter(|i| self.world.economy.residents.contains_key(i))
    }
    pub fn friendship_line(&self, id: u64) -> String {
        let Some(friend) = self.journal_friend(id) else {
            return "No close friend yet".into();
        };
        let page = &self.world.journals.pages[&id];
        let name = self.resident_name(friend);
        if page.meetings == 0 {
            return format!("Friend   {name}");
        }
        format!(
            "{name}    Shared outings   {}    Last met on day {}",
            page.meetings, page.met_day
        )
    }
    pub fn resident_history(&self, who: u64) -> Vec<String> {
        let Some(r) = self.world.economy.residents.get(&who) else {
            return Vec::new();
        };
        if let Some(p) = self.world.journals.pages.get(&who) {
            p.events
                .iter()
                .rev()
                .map(|&(day, e)| format!("Day {day}   {}", self.memory(who, day, e)))
                .collect()
        } else {
            let mut lines = vec![format!("Settled at {}", self.street_address(r.home))];
            if self.workplace_site(who).is_some() {
                lines.push(format!("Joined the staff at {}", self.workplace_label(who)));
            }
            lines
        }
    }
    fn family_line(&self, id: u64) -> (u64, u8) {
        let cached = |key: &u64| self.world.journals.pages.get(key).and_then(|p| p.family);
        let people = &self.world.economy.residents;
        let Some(r) = people.get(&id) else {
            return (id, 1);
        };
        if let Some(line) = cached(&id) {
            return line;
        }
        if let (_, Some([parent, _]), _) = self.close_kin(r.home, id) {
            return cached(&parent).unwrap_or_else(|| {
                (
                    parent,
                    people.get(&parent).map_or(r.ancestry, |p| p.ancestry),
                )
            });
        }
        (id, r.ancestry)
    }
    pub fn resident_name(&self, id: u64) -> String {
        if let Some(name) = self.world.camp.as_ref().and_then(|c| c.home.moved.get(&id)) {
            return name.clone();
        }
        self.world.economy.residents.get(&id).map_or_else(
            || "Former resident".into(),
            |r| personal_name(id, r.ancestry, self.family_line(id)),
        )
    }
    pub fn workplace_label(&self, id: u64) -> String {
        if let Some(kind) = self.institution_job(id) {
            return kind.label().into();
        }
        if let Some(kind) = self.castle_job(id) {
            return format!("{kind:?} staff");
        }
        let Some(job) = self.world.economy.residents.get(&id).and_then(|r| r.job) else {
            return "No regular job".into();
        };
        let Some(lot) = self.world.lots.get(&job) else {
            return "Workplace closed".into();
        };
        match lot.kind {
            Commerce => self.venue_name(job),
            Industry => "Workshop".into(),
            Farms => "Farm".into(),
            _ => lot.kind.label().into(),
        }
    }
    fn memory(&self, id: u64, day: u64, event: Event) -> String {
        use Event::*;
        if matches!(
            event,
            Gathering(services::Kind::Library | services::Kind::Guild)
        ) {
            if let Some((_, memory)) = self
                .world
                .economy
                .residents
                .get(&id)
                .and_then(|r| Self::craft_session(id, r.ancestry, day))
            {
                return memory.into();
            }
        }
        match event {
            FormerHome(h) => format!("Former home at {}", address(h)),
            Home(h) => format!("Home at {}", self.street_address(h)),
            Job(j) => format!("Started work at {}", self.street_address(j)),
            Left(j) => format!("Left job at {}", self.street_address(j)),
            Friend(f) => format!("Met {}", self.resident_name(f)),
            Farewell(_) => "A friend moved away".into(),
            Gathering(services::Kind::Hospital) => "Visited the hospital for a checkup".into(),
            Gathering(services::Kind::Academy | services::Kind::University) => {
                "Attended a public lesson".into()
            }
            Gathering(services::Kind::Cathedral | services::Kind::Temple) => {
                "Joined a service".into()
            }
            Gathering(services::Kind::TownHall) => "Visited the petition hall".into(),
            Gathering(kind) => format!("Attended a gathering at the {}", kind.label()),
            Feast(site) => format!("Founders' Day meal at {}", self.street_address(site)),
            Hungry => "Short of food".into(),
            Fed => "Pantry refilled".into(),
            Gave(f) => format!("Fed {}", self.resident_name(f)),
            Received(f) => format!("Meal from {}", self.resident_name(f)),
        }
    }
    pub(super) fn journals_day(&mut self) {
        let ticks = self.world.ticks;
        if ticks % 720 != 480 || ticks <= self.world.journals.last_tick {
            return;
        }
        self.record_place_rosters();
        let day = self.day();
        let mut journal = std::mem::take(&mut self.world.journals);
        journal.last_tick = ticks;
        let people = &self.world.economy.residents;
        let civic: BTreeMap<_, _> = self
            .world
            .services
            .sites
            .iter()
            .flat_map(|(&site, s)| s.workers.iter().map(move |&id| (id, site)))
            .collect();
        journal.favorites.retain(|id| people.contains_key(id));
        journal.pages.retain(|id, _| people.contains_key(id));
        // Each street tile has a single waiting contact. Pairing considers at
        // most five tiles per walker even in crowded markets.
        let mut waiting = BTreeMap::<(Id, Id), u64>::new();
        for (&id, r) in people {
            let family = if journal.pages.get(&id).is_some_and(|p| p.family.is_some()) {
                None
            } else {
                self.close_kin(r.home, id).1.map(|[parent, _]| {
                    journal
                        .pages
                        .get(&parent)
                        .and_then(|p| p.family)
                        .unwrap_or_else(|| {
                            (
                                parent,
                                people.get(&parent).map_or(r.ancestry, |p| p.ancestry),
                            )
                        })
                })
            };
            let page = journal.pages.entry(id).or_insert_with(|| Page {
                family,
                home: r.home,
                job: None,
                hungry: false,
                friend: None,
                meetings: 0,
                met_day: 0,
                events: VecDeque::from([(day, Event::Home(r.home))]),
            });
            page.family = page.family.or(family);
            page.record(
                day,
                r.job.or_else(|| civic.get(&id).copied()),
                self.hungry(r.home),
            );
            if let Some(peer) = page.friend {
                if people.contains_key(&peer) {
                    continue;
                }
                page.note(day, Event::Farewell(peer));
                page.friend = None;
                page.meetings = 0;
                page.met_day = 0;
            }
            let Some(net) = self.district(r.home) else {
                continue;
            };
            // A shared road coordinate does not mean two people can
            // socialize. Exclude passengers, illness and interrupted journeys.
            if self.network[r.at as usize] != net
                || self.on_duty(id)
                || self.riding(id)
                || self.recovering(id)
                || r.blocked
            {
                continue;
            }
            let met = std::iter::once(r.at).chain(adjacent(r.at)).find_map(|at| {
                let &other = waiting.get(&(net, at))?;
                let peer = &people[&other];
                // When both are inside different destinations, adjacent
                // front doors are not a meeting. Preserve passing contacts.
                let inside = |p: &Resident| {
                    p.at == p.next && p.target.is_some_and(|site| self.door(site) == Some(p.at))
                };
                (peer.home != r.home && !(inside(peer) && inside(r) && peer.target != r.target))
                    .then_some((at, other))
            });
            if let Some((at, other)) = met {
                waiting.remove(&(net, at));
                for (a, b) in [(id, other), (other, id)] {
                    let page = journal.pages.get_mut(&a).unwrap();
                    page.friend = Some(b);
                    page.note(day, Event::Friend(b));
                }
            } else {
                waiting.entry((net, r.at)).or_insert(id);
            }
        }
        if self.world.society.relief {
            let pairs: Vec<_> = journal
                .pages
                .iter()
                .filter_map(|(&a, p)| p.friend.filter(|&b| a < b).map(|b| (a, b)))
                .collect();
            for (a, b) in pairs {
                let (giver, taker) = if journal.pages[&a].hungry {
                    (b, a)
                } else {
                    (a, b)
                };
                let from = journal.pages[&giver].home;
                let to = journal.pages[&taker].home;
                if !self.hungry(to)
                    || self.district(from).is_none()
                    || self.district(from) != self.district(to)
                    || self.world.economy.stock[&from] <= self.family(from).0
                {
                    continue;
                }
                *self.world.economy.stock.get_mut(&from).unwrap() -= 1;
                *self.world.economy.stock.get_mut(&to).unwrap() += 1;
                journal.shared = journal.shared.saturating_add(1);
                journal
                    .pages
                    .get_mut(&giver)
                    .unwrap()
                    .note(day, Event::Gave(taker));
                journal
                    .pages
                    .get_mut(&taker)
                    .unwrap()
                    .note(day, Event::Received(giver));
            }
        }
        self.world.journals = journal;
    }
    fn favorite_root(&self, id: Id) -> Option<Id> {
        if id >= SIZE {
            return None;
        }
        let root = self.root(id);
        if self.world.plots.contains_key(&root) {
            return Some(root);
        }
        self.service_at(id).or_else(|| self.estate_at(id))
    }

    /// Favorites are local to the town and shared by every tile of a property.
    pub fn is_favorite_place(&self, id: Id) -> bool {
        let places = &self.world.journals.favorite_places;
        !places.is_empty() && self.favorite_root(id).is_some_and(|r| places.contains(&r))
    }

    /// Return the new favorite state. Roads and unclaimed land cannot be starred.
    pub fn toggle_favorite_place(&mut self, id: Id) -> bool {
        let Some(root) = self.favorite_root(id) else {
            return false;
        };
        let places = &mut self.world.journals.favorite_places;
        if places.remove(&root) {
            return false;
        }
        places.insert(root)
    }

    pub(super) fn prune_favorite_places(&mut self) {
        let w = &mut self.world;
        w.journals.favorite_places.retain(|id| {
            w.plots.contains_key(id)
                || w.services.sites.contains_key(id)
                || w.castle.estates.contains_key(id)
        });
    }

    pub fn valid_journals(&self) -> bool {
        let j = &self.world.journals;
        let next = self.world.economy.next_id;
        // Demolition can leave yesterday's entry until the next live midnight.
        j.favorites.iter().all(|&id| id > 0 && id <= next)
            && j.favorite_places.iter().all(|&id| {
                id < SIZE
                    && (self.world.plots.contains_key(&id)
                        || self.world.services.sites.contains_key(&id)
                        || self.world.castle.estates.contains_key(&id))
            })
            && j.last_tick <= self.world.ticks
            && (j.last_tick == 0 && j.pages.is_empty() || j.last_tick % 720 == 480)
            && j.pages.len() <= SIZE as usize * 6
            && j.pages.iter().all(|(&id, p)| {
                let peer = |n| n > 0 && n <= next && n != id;
                id > 0
                    && id <= next
                    && p.family
                        .is_none_or(|(key, roots)| key > 0 && key <= next && roots != 0)
                    && p.home < SIZE
                    && p.job.is_none_or(|s| s < SIZE)
                    && self
                        .world
                        .economy
                        .residents
                        .get(&id)
                        .is_none_or(|r| r.home == p.home)
                    && p.met_day <= self.day()
                    && u64::from(p.meetings) <= p.met_day
                    && (p.meetings == 0) == (p.met_day == 0)
                    && (p.meetings == 0 || p.friend.is_some())
                    && p.friend.is_none_or(|f| {
                        peer(f)
                            && j.pages.get(&f).is_some_and(|q| {
                                q.friend == Some(id)
                                    && q.home != p.home
                                    && q.meetings == p.meetings
                                    && q.met_day == p.met_day
                            })
                    })
                    && (1..=KEEP).contains(&p.events.len())
                    && p.events.iter().map(|e| e.0).is_sorted()
                    && p.events.iter().all(|&(day, event)| {
                        day > 0
                            && day <= self.day()
                            && match event {
                                Event::Home(site) => site == p.home,
                                Event::Feast(site)
                                | Event::FormerHome(site)
                                | Event::Job(site)
                                | Event::Left(site) => site < SIZE,
                                Event::Friend(f)
                                | Event::Farewell(f)
                                | Event::Gave(f)
                                | Event::Received(f) => peer(f),
                                _ => true,
                            }
                    })
            })
    }

    pub fn street_story(&self, id: u64) -> Option<(String, Option<String>)> {
        self.world.economy.residents.get(&id)?;
        let last = self
            .world
            .journals
            .pages
            .get(&id)
            .and_then(|p| p.events.back())
            .map(|&(day, event)| format!("Day {day}  {}", self.memory(id, day, event)));
        Some((self.resident_name(id), last))
    }
    pub fn journal_id(&self, home: Option<Id>, index: usize) -> Option<u64> {
        let residents = &self.world.economy.residents;
        let home = home.filter(|&h| h < SIZE).map(|h| self.root(h));
        if let Some(h) = home {
            // The common next-person query can stop at the requested entry.
            // Wrap only when we know the final household count.
            let ids = || {
                residents
                    .iter()
                    .filter_map(|(&id, r)| (r.home == h).then_some(id))
            };
            let mut count = 0;
            for id in ids() {
                if count == index {
                    return Some(id);
                }
                count += 1;
            }
            if count != 0 {
                return ids().nth(index % count);
            }
        }
        if residents.is_empty() {
            return None;
        }
        residents.keys().nth(index % residents.len()).copied()
    }
    pub fn resident_stage(&self, id: u64) -> &'static str {
        let Some(r) = self.world.economy.residents.get(&id) else {
            return "Unknown";
        };
        let age = self.live_age(id).unwrap_or_default();
        let span = lives::span(r.ancestry);
        if age < span.grown {
            "Child"
        } else if age >= span.elder {
            "Elder"
        } else {
            "Adult"
        }
    }
    pub fn family_summary(&self, id: u64) -> (Option<u64>, usize) {
        let Some(r) = self.world.economy.residents.get(&id) else {
            return (None, 0);
        };
        let (partner, _, children) = self.close_kin(r.home, id);
        (partner, children)
    }
    pub fn family_links(&self, id: u64) -> Vec<(&'static str, u64)> {
        let people = &self.world.economy.residents;
        let Some(person) = people.get(&id) else {
            return Vec::new();
        };
        let (spouse, parents, _) = self.close_kin(person.home, id);
        let mut links = Vec::new();
        if let Some(partner) = spouse {
            links.push(("Spouse", partner));
        }
        if let Some(pair) = parents {
            links.extend(pair.map(|p| ("Parent", p)));
        }
        links.extend(
            self.live_children(id)
                .into_iter()
                .map(|child| ("Child", child)),
        );
        links.retain(|(_, pid)| people.contains_key(pid));
        links
    }
    pub fn founding_story(&self, id: u64) -> Option<Vec<String>> {
        let camp = self.world.camp.as_ref()?;
        let ancestor = if camp.home.memories.contains_key(&id) {
            id
        } else {
            self.family_line(id).0
        };
        let record = camp.home.memories.get(&ancestor)?;
        let head = camp
            .home
            .moved
            .get(&record.family)
            .or_else(|| camp.home.moved.get(&ancestor))?;
        Some(vec![
            format!("{} / {}", camp.scenario.label(), head),
            format!("{} / {:?}", record.tradition.label(), record.skill),
            format!(
                "{}h in camp / {} cold nights",
                record.hours_in_camp, record.cold_nights
            ),
        ])
    }
    pub fn journal_lines(&self, home: Option<Id>, index: usize) -> Vec<String> {
        let Some(id) = self.journal_id(home, index) else {
            return vec!["Waiting for new residents".into()];
        };
        let r = &self.world.economy.residents[&id];
        let mut lines = vec![self.resident_name(id)];
        lines.extend(self.life_lines(id, r));
        if let Some(memory) = self.founding_story(id) {
            lines.extend(memory);
        }
        lines.push(format!("Home   {}", self.street_address(r.home)));
        let (spouse, parents, children) = self.close_kin(r.home, id);
        if let Some(i) = spouse {
            lines.push(format!("Spouse   {}", self.resident_name(i)))
        }
        if let Some([a, b]) = parents {
            lines.push(format!("Parent   {}", self.resident_name(a)));
            lines.push(format!("Parent   {}", self.resident_name(b)));
        }
        if children > 0 {
            lines.push(format!("Children at home   {children}"))
        }
        lines.push(format!("Now   {}", self.daily_action(id)));
        lines.push(self.coat_history(id));
        let (bed, joy) = self.sleep_report(id);
        lines.push(format!(
            "{bed} / morale {joy} / {}",
            self.sleeping_plan(r.home)
        ));
        if let Some(line) = self.morale_history(id) {
            lines.push(line);
        }
        if r.blocked {
            lines.push("Waiting for a reachable route".into());
        }
        if let Some(root) = r.target.filter(|t| self.world.plots.contains_key(t)) {
            lines.push(format!("Going to {}", self.street_address(root)));
        }
        if let Some(a) = self.world.finance.households.get(&r.home) {
            lines.push(format!("Household wages {} / cash {}", a.wages, a.cash));
        }
        if let Some(slip) = self.wage_receipt(id) {
            lines.push(slip);
        }
        if self.night_watch(id) {
            lines.push("Keep watch   20:00 - 06:00".into());
        }
        if let Some(whereabouts) = self.location_record(self.district_number(), id) {
            lines.push(whereabouts);
        }
        if let Some(cargo) = self.carrying_line(id) {
            lines.push(cargo)
        }
        lines.push(self.workplace_label(id));
        if let Some(job) = r.job {
            let hours = self
                .working_hours(id)
                .expect("assigned job has a timetable");
            lines.push(format!(
                "{}   {:02}:00 - {:02}:00",
                self.street_address(job),
                hours.start / 60,
                hours.end / 60
            ));
        }
        lines.push(format!("Outings   {}", r.leisure_visits));
        lines.push(self.club_line(id));
        let Some(p) = self.world.journals.pages.get(&id) else {
            lines.push("Check after a live midnight".into());
            return lines;
        };
        lines.push(p.friend.map_or_else(
            || "No close friend yet".into(),
            |f| format!("Friend {}", self.resident_name(f)),
        ));
        lines.push("Latest memories".into());
        for &(day, event) in p.events.iter().rev() {
            let text = self.memory(id, day, event);
            lines.push(format!("Day {day}   {text}"));
        }
        lines
    }
}

pub fn journals_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(14, 35).unwrap();
    c.edit(road, road + 8, Road);
    c.edit(road + SIDE, road + SIDE + 1, Homes);
    while c.world.ticks < 1199 {
        c.step();
    }
    let (&a, page) = c
        .world
        .journals
        .pages
        .iter()
        .find(|(_, p)| p.friend.is_some())
        .ok_or("No street encounter")?;
    let b = page.friend.unwrap();
    let home = page.home;
    let target = c.world.journals.pages[&b].home;
    // Place one surplus meal in the donor pantry and book its source.
    let amount = c.family(home).0 + 1;
    *c.world
        .economy
        .stock
        .get_mut(&home)
        .ok_or("Missing pantry")? += amount;
    c.world.economy.produced += u64::from(amount);
    let save = c.encode()?;
    let mut control = c.clone();
    control.society_action(society::Action::Relief)?;
    control.step();
    let mut cut = c.clone();
    let gate = cut.door(target).ok_or("No front door")?;
    cut.edit(gate, gate, Erase);
    cut.step();
    if control.world.journals.shared != 0 || cut.world.journals.shared != 0 {
        return Err("Sharing crossed a policy or network boundary".into());
    }
    c.step();
    let state = &c.world.journals;
    if state.shared != 1
        || !c.world.economy.conserved()
        || !c.valid_journals()
        || !state.pages[&a].events.contains(&(c.day(), Event::Gave(b)))
        || !state.pages[&b]
            .events
            .contains(&(c.day(), Event::Received(a)))
    {
        return Err("Missing local meal or journal entry".into());
    }
    let expected = c.encode()?;
    c.restore(&save)?;
    c.step();
    if expected != c.encode()? {
        return Err("Individual history replay drift".into());
    }
    let snapshot = c.world.journals.clone();
    c.project(30, None);
    if c.world.journals != snapshot {
        return Err("Street memories advanced in projection".into());
    }
    Ok(
        serde_json::json!({"replay":true,"resident":a,"friend":b,"shared":snapshot.shared,"pages":snapshot.pages.len()}),
    )
}

#[test]
fn favorite_place_round_trip_and_demolition() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let street = tile(44, 46).unwrap();
    c.edit(street, street + 8, Road);
    c.edit(street + SIDE, street + SIDE + 1, Homes);
    for _ in 0..90 {
        c.step();
    }
    let home = c.world.economy.residents.values().next().unwrap().home;
    let empty = c.encode()?;
    assert!(!c.toggle_favorite_place(street));
    assert!(!c.toggle_favorite_place(SIZE));
    assert!(c.toggle_favorite_place(home));
    let saved = c.encode()?;
    c.restore(&empty)?;
    assert!(!c.is_favorite_place(home));
    c.restore(&saved)?;
    assert!(c.is_favorite_place(home));
    let mut invalid = c.clone();
    invalid.world.journals.favorite_places.insert(street);
    assert!(c.restore(&invalid.encode()?).is_err());
    assert!(c.is_favorite_place(home));
    assert!(c.edit(home, home, Erase) > 0);
    assert!(c.world.journals.favorite_places.is_empty());
    assert!(c.undo(false));
    assert!(c.is_favorite_place(home));
    assert!(!c.toggle_favorite_place(home));
    assert!(!c.is_favorite_place(home));
    Ok(())
}

#[test]
fn contact_meals_are_local_and_replayable() {
    journals_check().unwrap();
}

#[test]
fn bounded_work_and_hardship_changes() {
    let mut p = Page {
        family: None,
        home: 1,
        job: None,
        hungry: false,
        friend: None,
        meetings: 0,
        met_day: 0,
        events: VecDeque::new(),
    };
    for day in 1..40 {
        p.record(day, Some(day as Id + 1), day % 2 == 1);
    }
    assert_eq!(p.events.len(), KEEP);
    assert_eq!(p.events.back(), Some(&(39, Event::Hungry)));
    assert!(p.events.contains(&(39, Event::Left(39))));
    assert!(p.events.contains(&(39, Event::Job(40))));
}

#[test]
fn names_and_addresses_are_stable_and_readable() {
    assert_eq!(personal_name(1, 1, (1, 1)), "Rowan Ashford");
    assert_eq!(personal_name(8, 4, (1, 1)), "Maia Ashford");
    assert_ne!(personal_name(1, 1, (1, 1)), personal_name(17, 1, (17, 1)));
    assert_eq!(address(tile(44, 46).unwrap()), "45 Willowmere Street");
}

#[test]
fn resident_arrival_uses_the_live_clock_and_street_frontage() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(44, 46).unwrap();
    c.edit(road, road + 8, Road);
    c.edit(road + SIDE, road + SIDE + 1, Homes);
    for _ in 0..90 {
        c.step();
    }
    let person = c.journal_id(None, 0).unwrap();
    let age = c.live_age(person).unwrap();
    assert!(c.resident_profile(person).unwrap()[0].contains(&format!("Age {}", age / lives::YEAR)));
    let residence = c.world.economy.residents[&person].home;
    assert_eq!(c.street_address(residence), "90 Willowmere Street");
    assert_eq!(named_address(road - SIDE, road), "89 Willowmere Street");
    assert_eq!(named_address(road + 1, road), "94 Larkmere Lane");
    while c.world.ticks < 480 {
        c.step();
    }
    assert_eq!(c.live_age(person), Some(age + 1));
}

#[test]
fn extended_name_pools_cover_inheritance_and_preserve_legacy_names() {
    for roots in [1, 3, 5, 6, 7] {
        assert_eq!(personal_name(1, roots, (1, roots)), "Rowan Ashford");
    }
    assert_eq!(personal_name(1, 2, (1, 2)), "Borin Ironhall");
    assert_eq!(personal_name(1, 4, (1, 4)), "Aelira Moonleaf");
    let mut given = std::collections::BTreeSet::new();
    let mut surnames = std::collections::BTreeSet::new();
    for roots in [8, 16, 32, 64, 128] {
        for id in 1..=16 {
            assert!(given.insert(given_name(id, roots)));
        }
        for id in 1..=1024 {
            let name = personal_name(id, roots, (id, roots));
            assert!(name.is_ascii() && name.len() <= 24);
            surnames.insert(name.split_once(' ').unwrap().1.to_owned());
        }
    }
    assert_eq!(surnames.len(), 5 * 64);
    for roots in 8..=u8::MAX {
        let family = (123, roots);
        let surname = personal_name(123, roots, family);
        for id in [11, 12, 13, u64::MAX] {
            assert_ne!(name_tradition(id, roots) & roots, 0);
            let child = personal_name(id, roots | 1, family);
            assert_eq!(
                child.split_once(' ').unwrap().1,
                surname.split_once(' ').unwrap().1
            );
        }
    }
}
#[test]
fn journal_follows_actual_activity_for_a_week() -> Result<(), String> {
    let mut c = City::living_street([36, 12, 16, 30, 24])?;
    for _ in 0..7 {
        let id = c.journal_id(None, 0).ok_or("missing resident")?;
        let lines = c.journal_lines(None, 0);
        assert!(lines.contains(&format!("Now   {}", c.daily_action(id))));
        assert!(lines.contains(&c.location_record(c.district_number(), id).unwrap()));
        for _ in 0..720 {
            c.step();
        }
    }
    Ok(())
}
#[test]
fn household_browser_wraps_in_resident_order() -> Result<(), String> {
    let c = City::living_street([36, 12, 16, 30, 24])?;
    let residents = &c.world.economy.residents;
    assert!(!residents.is_empty());
    for resident in residents.values() {
        let home = resident.home;
        let ids: Vec<_> = residents
            .iter()
            .filter_map(|(&id, r)| (r.home == home).then_some(id))
            .collect();
        for index in (0..=ids.len()).chain([usize::MAX]) {
            assert_eq!(
                c.journal_id(Some(home), index),
                Some(ids[index % ids.len()])
            );
        }
    }
    assert_eq!(
        c.journal_id(None, residents.len()),
        residents.keys().next().copied()
    );
    Ok(())
}
