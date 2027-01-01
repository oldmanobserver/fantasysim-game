//! Dated household records. A resident ID anchors the original household.
//! Later generations share its economic slots and have distinct archive IDs.
use super::{Economy, Id, SIZE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const YEAR: u64 = 360;
const ARCHIVE: u64 = 1 << 63;
const LIMIT: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub home: Id,
    pub since: u64,
    pub died: Option<u64>,
    pub long_lived: bool,
    pub spouse: Option<u64>,
    pub married: Option<u64>,
    /// Legal parent through whom the title descends.
    pub parent: Option<u64>,
    pub other_parent: Option<u64>,
    pub adopted: bool,
    pub heir: Option<u64>,
    pub acquired: Option<u64>,
    pub released: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Event {
    Wedding,
    Child,
    Transfer,
    Death,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lineage {
    pub people: BTreeMap<u64, Person>,
    pub titles: BTreeMap<Id, Vec<u64>>,
    pub advisor: Option<u64>,
    pub mandate: u32,
    /// Effective day, officeholder (None for vacancy).
    pub terms: Vec<(u64, Option<u64>)>,
    pending: BTreeMap<u64, Vec<(u64, Event)>>,
    weddings: BTreeMap<u64, Vec<u64>>,
    /// The resident slot for each occupied property, reused across generations.
    anchors: BTreeMap<Id, u64>,
    count: usize,
    last_resident: u64,
    issued: u64,
}

impl Lineage {
    pub fn founder(&self, home: Id) -> Option<u64> {
        self.titles.get(&home)?.first().copied()
    }
    pub fn owner(&self, home: Id) -> Option<u64> {
        let id = *self.titles.get(&home)?.last()?;
        self.people.get(&id)?.released.is_none().then_some(id)
    }
    pub fn leader(&self) -> Option<u64> {
        self.terms.last()?.1
    }
    pub fn wedding(&self, day: u64) -> Option<u64> {
        self.weddings.get(&day)?.first().copied()
    }
    pub fn wed_on(&self, id: u64, day: u64) -> bool {
        self.people.get(&id).is_some_and(|p| p.married == Some(day))
    }
    pub fn witness(&self, day: u64) -> Option<u64> {
        self.people.iter().find_map(|(&id, p)| {
            (p.long_lived && p.since <= day && p.died.is_none_or(|d| day < d)).then_some(id)
        })
    }
    pub fn authorize(&mut self, leader: u64, cost: u32) -> bool {
        if self.leader() != Some(leader) || cost > self.mandate {
            return false;
        }
        self.mandate -= cost;
        true
    }
    pub fn label(id: u64) -> String {
        if id >= ARCHIVE {
            format!("H{}", id - ARCHIVE)
        } else {
            format!("#{id}")
        }
    }
    /// Follow legal descent independently of changes to the deed register.
    pub fn ancestors(&self, id: u64, skip: usize, take: usize) -> Vec<u64> {
        std::iter::successors(self.people.get(&id).and_then(|p| p.parent), |i| {
            self.people.get(i)?.parent
        })
        .take(self.people.len())
        .skip(skip)
        .take(take)
        .collect()
    }
    pub fn summary(&self, home: Id, day: u64) -> Vec<String> {
        let Some(first) = self.founder(home) else {
            return vec!["No deed recorded here".into()];
        };
        let mut lines = vec![format!(
            "Founder {}   Day {}",
            Self::label(first),
            self.people[&first].since
        )];
        let Some(id) = self.owner(home) else {
            lines.push("Property vacated".into());
            return lines;
        };
        let p = &self.people[&id];
        lines.push(format!(
            "Owner {}   Deed {}",
            Self::label(id),
            self.titles[&home].len()
        ));
        lines.push(match (p.spouse, p.married) {
            (Some(s), Some(d)) => format!("Wed {} on day {d}", Self::label(s)),
            _ => "Unmarried".into(),
        });
        let link = if p.adopted { "Adopted by" } else { "Child of" };
        lines.push(p.parent.map_or_else(
            || "Founding household".into(),
            |parent| format!("{link} {}", Self::label(parent)),
        ));
        lines.push(p.heir.map_or_else(
            || "No heir yet".into(),
            |h| {
                let kind = if self.people[&h].adopted {
                    "Adopted heir"
                } else {
                    "Heir"
                };
                format!("{kind} {}", Self::label(h))
            },
        ));
        lines.push(format!(
            "{} years in title",
            day.saturating_sub(p.acquired.unwrap_or(day)) / YEAR
        ));
        lines
    }

    fn create(&mut self, day: u64, home: Id, resident: Option<u64>) -> u64 {
        let long_lived = self.people.is_empty();
        let id = resident.unwrap_or_else(|| {
            self.issued += 1;
            ARCHIVE + self.issued
        });
        self.people.insert(
            id,
            Person {
                home,
                since: day,
                died: None,
                long_lived,
                spouse: None,
                married: None,
                parent: None,
                other_parent: None,
                adopted: false,
                heir: None,
                acquired: None,
                released: None,
            },
        );
        self.schedule(
            day.saturating_add(if long_lived { 1200 * YEAR } else { 70 * YEAR }),
            id,
            Event::Death,
        );
        id
    }
    fn schedule(&mut self, day: u64, id: u64, event: Event) {
        self.pending.entry(day).or_default().push((id, event));
    }
    fn appoint(&mut self, day: u64, id: Option<u64>) {
        self.terms.push((day, id));
        self.mandate = if id.is_some() { LIMIT } else { 0 };
        self.advisor = None;
    }
    fn grant(&mut self, day: u64, id: u64) {
        let p = self.people.get_mut(&id).unwrap();
        p.acquired = Some(day);
        self.titles.entry(p.home).or_default().push(id);
        self.schedule(day.saturating_add(7), id, Event::Wedding);
        self.schedule(day.saturating_add(2 * YEAR), id, Event::Child);
        self.schedule(day.saturating_add(30 * YEAR), id, Event::Transfer);
        if self.leader().is_none() {
            self.appoint(day, Some(id))
        }
    }
    pub(super) fn succeed(&mut self, day: u64, home: Id, old: u64, heir: u64) {
        // Keep a historical successor if a projection already transferred
        // the deed. Only the current street anchor needs replacement then.
        if self.anchors.get(&home) != Some(&old) {
            return;
        }
        if !self.people.contains_key(&heir) {
            self.create(day, home, Some(heir));
        }
        self.anchors.insert(home, heir);
        if self.owner(home) != Some(old) || self.people[&heir].died.is_some() {
            return;
        }
        let p = self.people.get_mut(&old).unwrap();
        p.released = Some(day);
        p.died = Some(day);
        if self.advisor == Some(old) {
            self.advisor = None;
        }
        self.grant(day, heir);
        if self.leader() == Some(old) {
            self.appoint(day, Some(heir));
        }
    }
    fn census(&mut self, day: u64, e: &Economy) {
        self.last_resident = e.next_id;
        self.count = e.residents.len();
        self.anchors.retain(|_, id| e.residents.contains_key(id));
        let mut lost_office = false;
        for (&home, history) in &self.titles {
            if !self.anchors.contains_key(&home) {
                let id = *history.last().unwrap();
                lost_office |= self.leader() == Some(id);
                self.people
                    .get_mut(&id)
                    .unwrap()
                    .released
                    .get_or_insert(day);
            }
        }
        if lost_office {
            let next = self.anchors.keys().find_map(|&home| self.owner(home));
            self.appoint(day, next);
        }
        // Both registries are ordered. Walk them together during growth instead
        // of looking up every existing resident in the family archive. For a
        // depleted town, skip deep historical gaps with direct lookups.
        let mut known = self.people.keys().copied().peekable();
        let sparse = self.people.len() > e.residents.len().saturating_mul(8);
        let mut arrivals = Vec::new();
        for (&id, r) in &e.residents {
            let recorded = if sparse {
                self.people.contains_key(&id)
            } else {
                while known.next_if(|&key| key < id).is_some() {}
                known.peek() == Some(&id)
            };
            if !recorded {
                arrivals.push((id, r.home));
            }
        }
        for (id, home) in arrivals {
            self.create(day, home, Some(id));
            if let std::collections::btree_map::Entry::Vacant(slot) = self.anchors.entry(home) {
                slot.insert(id);
                self.grant(day, id);
            }
        }
    }
    pub fn day(&mut self, day: u64, economy: &Economy) {
        if self.count != economy.residents.len() || self.last_resident != economy.next_id {
            self.census(day, economy);
        }
        let Some(events) = self.pending.remove(&day) else {
            return;
        };
        for (id, event) in events {
            let home = self.people[&id].home;
            if event == Event::Death {
                self.people.get_mut(&id).unwrap().died.get_or_insert(day);
                if self.advisor == Some(id) {
                    self.advisor = None
                }
                continue;
            }
            if self.owner(home) != Some(id) {
                continue;
            }
            match event {
                Event::Wedding => {
                    if self.people[&id].spouse.is_some() {
                        continue;
                    }
                    // The next member of an arriving household can be a partner.
                    let spouse = id
                        .checked_add(1)
                        .filter(|s| {
                            *s < ARCHIVE
                                && self
                                    .people
                                    .get(s)
                                    .is_some_and(|p| p.spouse.is_none() && p.died.is_none())
                                && economy.residents.get(s).is_some_and(|r| r.home == home)
                        })
                        .unwrap_or_else(|| self.create(day, home, None));
                    for (a, b) in [(id, spouse), (spouse, id)] {
                        let p = self.people.get_mut(&a).unwrap();
                        p.spouse = Some(b);
                        p.married = Some(day);
                    }
                    self.weddings.entry(day).or_default().push(id);
                    if self.leader() == Some(id) && self.advisor.is_none() {
                        self.advisor = Some(spouse)
                    }
                }
                Event::Child => {
                    let child = self.create(day, home, None);
                    let parent = self.people.get_mut(&id).unwrap();
                    parent.heir = Some(child);
                    let spouse = parent.spouse;
                    let p = self.people.get_mut(&child).unwrap();
                    p.parent = Some(id);
                    p.other_parent = spouse;
                    let anchor = self.anchors[&home];
                    p.adopted = economy.residents[&anchor].blocked
                        || (u64::from(home) + self.titles[&home].len() as u64).is_multiple_of(3);
                }
                Event::Transfer => {
                    let p = self.people.get_mut(&id).unwrap();
                    let Some(heir) = p.heir else { continue };
                    p.released = Some(day);
                    self.grant(day, heir);
                    if self.leader() == Some(id) {
                        self.appoint(day, Some(heir));
                        self.advisor = Some(id);
                    }
                }
                Event::Death => unreachable!(),
            }
        }
    }

    pub fn valid(&self, day: u64) -> bool {
        if self.issued > self.people.len() as u64
            || self.mandate > LIMIT
            || self
                .advisor
                .is_some_and(|id| self.people.get(&id).is_none_or(|p| p.died.is_some()))
            || self.leader().is_some_and(|id| {
                self.people
                    .get(&id)
                    .is_none_or(|p| self.owner(p.home) != Some(id))
            })
            || self.terms.iter().any(|(d, id)| {
                *d > day
                    || id.is_some_and(|i| {
                        self.people.get(&i).is_none_or(|p| {
                            p.acquired.is_none_or(|a| a > *d) || p.released.is_some_and(|r| r < *d)
                        })
                    })
            })
            || self.terms.windows(2).any(|w| w[0].0 > w[1].0)
        {
            return false;
        }
        for (&home, ids) in &self.titles {
            if ids.is_empty() || self.owner(home).is_some() != self.anchors.contains_key(&home) {
                return false;
            }
            let mut last_end = Some(0);
            for id in ids {
                let Some(p) = self.people.get(id) else {
                    return false;
                };
                if p.home != home
                    || p.acquired
                        .is_none_or(|d| last_end.is_none_or(|end| d < end))
                {
                    return false;
                }
                last_end = p.released;
            }
        }
        self.anchors.iter().all(|(&home, id)| {
            self.titles.contains_key(&home) && self.people.get(id).is_some_and(|p| p.home == home)
        }) && self.people.iter().all(|(&id, p)| {
            id != 0
                && id <= ARCHIVE + self.issued
                && p.since <= day
                && p.home < SIZE
                && p.died.is_none_or(|d| d >= p.since && d <= day)
                && p.acquired.is_none_or(|d| d >= p.since && d <= day)
                && p.released
                    .is_none_or(|d| p.acquired.is_some_and(|a| a <= d) && d <= day)
                && p.spouse.is_some() == p.married.is_some()
                && p.married.is_none_or(|d| d >= p.since && d <= day)
                && p.spouse.is_none_or(|s| {
                    s != id
                        && self
                            .people
                            .get(&s)
                            .is_some_and(|q| q.spouse == Some(id) && q.married == p.married)
                })
                && p.parent.is_none_or(|a| {
                    self.people.get(&a).is_some_and(|q| {
                        q.since < p.since
                            && q.home == p.home
                            && q.heir == Some(id)
                            && q.spouse == p.other_parent
                    })
                })
                && p.heir
                    .is_none_or(|a| self.people.get(&a).is_some_and(|q| q.parent == Some(id)))
        }) && self.pending.iter().all(|(&d, events)| {
            d > day && events.iter().all(|(id, _)| self.people.contains_key(id))
        }) && self
            .weddings
            .iter()
            .all(|(&d, ids)| d <= day && ids.iter().all(|&id| self.wed_on(id, d)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Resident, PLANE};
    use super::*;
    fn family() -> Economy {
        let mut economy = Economy {
            next_id: 1,
            ..Default::default()
        };
        economy.residents.insert(
            1,
            Resident {
                ancestry: 2,
                home: PLANE,
                job: None,
                at: PLANE + 1,
                next: PLANE + 1,
                shopping: false,
                target: None,
                blocked: true,
                basket: 0,
                leisure: false,
                leisure_day: 0,
                leisure_visits: 0,
            },
        );
        economy
    }
    #[test]
    fn succession_retains_a_witness_and_two_paths_to_the_founder() {
        let e = family();
        let mut l = Lineage::default();
        for d in 1..=8 {
            l.day(d, &e);
        }
        assert_eq!(l.wedding(8), Some(1));
        assert!(l.authorize(1, 75));
        assert!(!l.authorize(1, 26));
        let checkpoint = serde_json::to_vec(&l).unwrap();
        let mut copy: Lineage = serde_json::from_slice(&checkpoint).unwrap();
        for d in 9..=30 * YEAR + 1 {
            l.day(d, &e);
            copy.day(d, &e);
        }
        assert_eq!(l, copy);
        let heir = l.leader().unwrap();
        assert!(l.people[&heir].adopted);
        assert_eq!(l.advisor, Some(1));
        assert!(!l.authorize(1, 1));
        assert!(l.authorize(heir, LIMIT));
        for d in 30 * YEAR + 2..=1000 * YEAR {
            l.day(d, &e);
        }
        assert!(l.valid(1000 * YEAR));
        assert_eq!(l.witness(1000 * YEAR), Some(1));
        let owner = l.owner(PLANE).unwrap();
        let tree = l.ancestors(owner, 0, 100);
        assert_eq!(tree.len(), 33);
        assert_eq!(tree.last().copied(), l.founder(PLANE));
        assert_eq!(l.ancestors(owner, 31, 2), tree[31..]);
        l.people.get_mut(&owner).unwrap().parent = Some(owner);
        assert!(!l.valid(1000 * YEAR));
    }
    #[test]
    fn thousand_year_household_archive_survives_repeated_restores() {
        let mut e = family();
        for id in 2..=64 {
            let mut resident = e.residents[&1].clone();
            resident.home = PLANE + id as Id;
            resident.ancestry = 1 << (id % 8);
            e.residents.insert(id, resident);
        }
        e.next_id = 64;
        let mut restored = Lineage::default();
        let mut control = Lineage::default();
        for day in 1..=1000 * YEAR {
            restored.day(day, &e);
            control.day(day, &e);
            if day % (100 * YEAR) == 0 {
                let bytes = serde_json::to_vec(&restored).unwrap();
                restored = serde_json::from_slice(&bytes).unwrap();
                assert!(restored.valid(day) && restored == control);
                eprintln!(
                    "year={} people={} terms={} archive_bytes={}",
                    day / YEAR,
                    restored.people.len(),
                    restored.terms.len(),
                    bytes.len()
                );
            }
        }
        assert_eq!(restored.titles.len(), 64);
        for (&id, resident) in &e.residents {
            let current = restored.owner(resident.home).unwrap();
            let ancestors = restored.ancestors(current, 0, 100);
            assert_eq!(ancestors.len(), 33);
            assert_eq!(ancestors.last(), Some(&id));
        }
    }
    #[test]
    fn vacant_title_keeps_the_original_deed_and_cancels_the_wedding() {
        let mut e = family();
        let mut l = Lineage::default();
        l.day(1, &e);
        let resident = e.residents.remove(&1).unwrap();
        for d in 2..=8 {
            l.day(d, &e);
        }
        assert_eq!(l.owner(PLANE), None);
        assert_eq!(l.leader(), None);
        assert_eq!(l.wedding(8), None);
        e.next_id = 2;
        e.residents.insert(2, resident);
        l.day(9, &e);
        assert_eq!(l.owner(PLANE), Some(2));
        assert_eq!(l.founder(PLANE), Some(1));
        assert!(l.valid(9));
    }
}
