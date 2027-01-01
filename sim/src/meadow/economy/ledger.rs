//! Observation only. Never settle sales here: a grocery collection is a physical
//! transfer and a household's supplier bill is a separate financial event.
use super::*;
use std::collections::VecDeque;

const DAYS: u64 = 7;
const RECENT: usize = 32;
const MILESTONES: usize = 24;

// A missing deed is different from a city deed. Both would serialize to
// JSON null if the banking lookup's nested Option were stored directly.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum Title {
    Treasury,
    Syndicate,
    Household(Id),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum Action {
    Guest,
    Collected(u32),
    Joined,
    Left,
    Owner(Title),
    Removed,
    From(Id),
    To(Id),
    Expanded,
}

// The clock is sampled at the transfer, not at the later render or reload.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
struct Entry(u64, u16, Option<u64>, Action);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Place {
    // Per-day visitor counts survive turnover of the short activity feed.
    days: VecDeque<(u64, BTreeMap<u64, u32>)>,
    recent: VecDeque<Entry>,
    milestones: VecDeque<Entry>,
    crew: BTreeSet<u64>,
    ownership: Option<Title>,
}

impl Place {
    fn push(&mut self, entry: Entry) {
        let (queue, limit) = match entry.3 {
            Action::Guest | Action::Collected(_) => (&mut self.recent, RECENT),
            _ => (&mut self.milestones, MILESTONES),
        };
        if queue.len() == limit {
            queue.pop_front();
        }
        queue.push_back(entry);
    }

    fn prune(&mut self, day: u64) {
        while self
            .days
            .front()
            .is_some_and(|(d, _)| day.saturating_sub(*d) >= DAYS)
        {
            self.days.pop_front();
        }
    }

    fn valid(&self, today: u64) -> bool {
        let mut previous = 0;
        self.days.len() <= DAYS as usize
            && self.days.iter().all(|(day, visitors)| {
                let ok = *day > previous
                    && *day <= today
                    && !visitors.is_empty()
                    && visitors
                        .iter()
                        .all(|(&id, &n)| id > 0 && (1..=720).contains(&n));
                previous = *day;
                ok
            })
            && self.recent.len() <= RECENT
            && self.milestones.len() <= MILESTONES
            && !matches!(self.ownership, Some(Title::Household(i)) if i >= SIZE)
            && !self.crew.contains(&0)
            && self
                .recent
                .iter()
                .chain(&self.milestones)
                .all(|&Entry(day, minute, who, event)| {
                    day > 0
                        && day <= today
                        && minute < 1440
                        && who != Some(0)
                        && match event {
                            Action::Guest | Action::Joined | Action::Left => who.is_some(),
                            Action::Collected(n) => who.is_some() && n <= 12,
                            Action::From(i)
                            | Action::To(i)
                            | Action::Owner(Title::Household(i)) => i < SIZE && who.is_none(),
                            _ => who.is_none(),
                        }
                })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(in crate::meadow) struct Records(BTreeMap<Id, Place>);

impl Records {
    // Called only on edits and rebuilds. Retain dated milestones at the
    // address, but no live relationship belongs to its next occupant.
    pub(super) fn retire_missing(&mut self, city: &City) {
        let w = &city.world;
        for (&site, p) in &mut self.0 {
            if w.plots.contains_key(&site)
                || w.services.sites.contains_key(&site)
                || w.castle.estates.contains_key(&site)
                || w.crises.recovery.sites.contains_key(&site)
                || (p.ownership.is_none() && p.crew.is_empty() && p.recent.is_empty())
            {
                continue;
            }
            p.ownership = None;
            p.crew.clear();
            p.recent.clear();
            p.days.clear();
            p.push(Entry(city.day(), city.minute(), None, Action::Removed));
        }
    }

    pub(super) fn empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn valid(&self, day: u64) -> bool {
        self.0.iter().all(|(&site, p)| site < SIZE && p.valid(day))
    }

    pub(super) fn visit(&mut self, site: Id, day: u64, minute: u16, who: u64, amount: Option<u32>) {
        let p = self.0.entry(site).or_default();
        if !p.days.back().is_some_and(|(d, _)| *d == day) {
            p.prune(day);
            p.days.push_back((day, BTreeMap::new()));
        }
        let counts = &mut p.days.back_mut().unwrap().1;
        *counts.entry(who).or_default() += 1;
        p.push(Entry(
            day,
            minute,
            Some(who),
            amount.map_or(Action::Guest, Action::Collected),
        ));
    }
}

impl City {
    // Snapshot with the resident journals. A temporary absence, counter shift or
    // shopping trip must not produce a spurious change of employer.
    pub(in crate::meadow) fn record_place_rosters(&mut self) {
        let day = self.day();
        let minute = self.minute();
        let w = &self.world;
        let mut staff: BTreeMap<Id, BTreeSet<u64>> = BTreeMap::new();
        for (&who, resident) in &w.economy.residents {
            if let Some(site) = resident.job {
                staff.entry(site).or_default().insert(who);
            }
        }
        for (&site, service) in &w.services.sites {
            staff
                .entry(site)
                .or_default()
                .extend(service.workers.iter().copied());
        }
        for (&site, estate) in &w.castle.estates {
            staff
                .entry(site)
                .or_default()
                .extend(estate.workers.iter().copied());
        }
        for &site in w.finance.firms.keys() {
            staff.entry(site).or_default();
        }
        let w = &mut self.world;
        let places = &mut w.economy.records.0;
        for (&site, p) in places.iter_mut() {
            p.prune(day);
            if !p.crew.is_empty() {
                staff.entry(site).or_default();
            }
        }
        for (site, crew) in staff {
            let place = places.entry(site).or_default();
            let prior = std::mem::replace(&mut place.crew, crew);
            if prior != place.crew {
                let changed: Vec<_> = prior.symmetric_difference(&place.crew).copied().collect();
                for who in changed {
                    let event = if prior.contains(&who) {
                        Action::Left
                    } else {
                        Action::Joined
                    };
                    place.push(Entry(day, minute, Some(who), event));
                }
            }
            if w.finance.firms.contains_key(&site) {
                let equity = match w.banking.firm_equity(site) {
                    None => Title::Syndicate,
                    Some(None) => Title::Treasury,
                    Some(Some(home)) => Title::Household(home),
                };
                if place.ownership != Some(equity) {
                    place.push(Entry(day, minute, None, Action::Owner(equity)));
                    place.ownership = Some(equity);
                }
            }
        }
    }

    pub(in crate::meadow) fn note_business_move(&mut self, old: Id, new: Id) {
        let day = self.day();
        let minute = self.minute();
        let map = &mut self.world.economy.records.0;
        if old == new {
            map.entry(old)
                .or_default()
                .push(Entry(day, minute, None, Action::Expanded));
            return;
        }
        let mut business = map.remove(&old).unwrap_or_default();
        let shell = map.entry(old).or_default();
        shell.milestones.clone_from(&business.milestones);
        shell.push(Entry(day, minute, None, Action::To(new)));
        business.push(Entry(day, minute, None, Action::From(old)));
        map.insert(new, business);
    }

    /// All arrivals (including failed collections), then distinct residents today.
    pub fn visits_today(&self, site: Id) -> (u32, u32) {
        self.world
            .economy
            .records
            .0
            .get(&site)
            .and_then(|p| p.days.back())
            .filter(|(d, _)| *d == self.day())
            .map_or((0, 0), |(_, counts)| {
                (
                    counts.values().copied().fold(0u32, u32::saturating_add),
                    counts.len() as u32,
                )
            })
    }

    /// At least two visits during today and the preceding six days.
    pub fn place_regulars(&self, site: Id) -> Vec<(u64, u32)> {
        let mut counts = BTreeMap::new();
        if let Some(p) = self.world.economy.records.0.get(&site) {
            for (_, day) in p
                .days
                .iter()
                .filter(|(d, _)| self.day().saturating_sub(*d) < DAYS)
            {
                for (&who, &n) in day {
                    *counts.entry(who).or_insert(0u32) += n;
                }
            }
        }
        let mut rows: Vec<_> = counts
            .into_iter()
            .filter(|(id, n)| *n > 1 && self.world.economy.residents.contains_key(id))
            .collect();
        rows.sort_by_key(|&(id, n)| (std::cmp::Reverse(n), id));
        rows
    }

    /// Observed destinations, independent of the decision model's current preference.
    pub fn favorite_destinations(&self, who: u64) -> Vec<(Id, u32)> {
        let w = &self.world;
        let mut rows = Vec::new();
        for (&id, p) in &w.economy.records.0 {
            if !w.plots.contains_key(&id) && !w.services.sites.contains_key(&id) {
                continue;
            }
            let n: u32 = p
                .days
                .iter()
                .filter(|(d, _)| self.day().saturating_sub(*d) < DAYS)
                .filter_map(|(_, day)| day.get(&who))
                .sum();
            if n > 0 {
                rows.push((id, n));
            }
        }
        rows.sort_by_key(|&(id, n)| (std::cmp::Reverse(n), id));
        rows
    }

    /// Recent activity interleaved with separate longer-lived milestones.
    pub fn place_history(&self, site: Id) -> Vec<(Option<u64>, String)> {
        let Some(p) = self.world.economy.records.0.get(&site) else {
            return vec![];
        };
        let mut entries: Vec<_> = p.recent.iter().chain(&p.milestones).copied().collect();
        entries.sort_by_key(|e| (e.0, e.1));
        entries
            .into_iter()
            .rev()
            .map(|Entry(day, minute, who, action)| {
                let name = who.map(|id| self.resident_name(id)).unwrap_or_default();
                let text = match action {
                    Action::Guest => format!("{name} arrived"),
                    Action::Collected(0) => format!("{name} collected no food"),
                    Action::Collected(n) => format!("{name} collected {n} food"),
                    Action::Joined => format!("{name} joined staff"),
                    Action::Left => format!("{name} left staff"),
                    Action::Removed => "Premises removed".into(),
                    Action::Owner(Title::Syndicate) => "Owner: private syndicate".into(),
                    Action::Owner(Title::Treasury) => "Owner: treasury".into(),
                    Action::Owner(Title::Household(id)) => {
                        format!("Owner: household at {}", self.street_address(id))
                    }
                    Action::From(id) => format!("Moved from {}", self.street_address(id)),
                    Action::To(id) => format!("Moved to {}", self.street_address(id)),
                    Action::Expanded => "Premises expanded".into(),
                };
                let live = who.filter(|id| self.world.economy.residents.contains_key(id));
                (
                    live,
                    format!("D{day} {:02}:{:02}  {text}", minute / 60, minute % 60),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_live_visits_restore_and_read_only_queries() -> Result<(), String> {
        let mut c = super::super::tests::town();
        for _ in 0..430 {
            c.step();
        }
        let site = c.venue_ids()[0];
        let (total, unique) = c.visits_today(site);
        assert!(unique > 0 && total >= unique);
        assert!(c
            .place_history(site)
            .iter()
            .any(|(id, s)| id.is_some() && s.contains("arrived")));
        assert!(c.world.economy.conserved());
        let bytes = c.encode()?;
        let mut copy = super::super::tests::town();
        copy.restore(&bytes)?;
        assert_eq!(c.place_history(site), copy.place_history(site));
        assert_eq!(c.visits_today(site), copy.visits_today(site));
        assert_eq!(bytes, copy.encode()?);
        for _ in 0..100 {
            copy.step();
            c.step();
        }
        assert_eq!(copy.world, c.world);
        assert!(copy
            .place_history(site)
            .iter()
            .any(|(_, s)| s.contains("joined staff")));
        Ok(())
    }

    #[test]
    fn ledger_rolling_visits_distinguish_empty_baskets_and_relocation() {
        let mut c = super::super::tests::town();
        for _ in 0..90 {
            c.step();
        }
        let id = *c.world.economy.residents.keys().next().unwrap();
        let site = c.venue_ids()[0];
        let day = c.day();
        c.world.economy.records = Records::default();
        let ledger = &mut c.world.economy.records;
        ledger.visit(site, day, 555, id, Some(4));
        ledger.visit(site, day, 557, id, Some(0));
        assert_eq!(c.visits_today(site), (2, 1));
        assert_eq!(c.place_regulars(site), [(id, 2)]);
        assert_eq!(c.favorite_destinations(id), [(site, 2)]);
        assert!(c.place_history(site)[0].1.contains("no food"));
        assert!(c.place_history(site)[1].1.contains("4 food"));
        c.note_business_move(site, site + 1);
        assert!(c.place_history(site)[0].1.contains("Moved to"));
        assert!(c.place_history(site + 1)[0].1.contains("Moved from"));
        assert_eq!(c.visits_today(site), (0, 0));
        assert_eq!(c.visits_today(site + 1), (2, 1));
        c.world.archive.projected += DAYS;
        assert!(c.place_regulars(site + 1).is_empty());
    }

    #[test]
    fn ledger_city_title_roundtrip_and_reused_address() -> Result<(), String> {
        let mut c = super::super::tests::town();
        for _ in 0..110 {
            c.step();
        }
        let site = c.venue_ids()[0];
        let day = c.day();
        let who = *c.world.economy.residents.keys().next().unwrap();
        c.world.economy.records.visit(site, day, 555, who, Some(3));
        let p = c.world.economy.records.0.get_mut(&site).unwrap();
        for title in [Title::Syndicate, Title::Treasury] {
            p.push(Entry(day, 556, None, Action::Owner(title)));
            p.ownership = Some(title);
        }
        let history = c.place_history(site);
        let data = c.encode()?;
        c.restore(&data)?;
        assert_eq!(
            c.world.economy.records.0[&site].ownership,
            Some(Title::Treasury)
        );
        assert_eq!(c.place_history(site), history);
        assert!(c.edit(site, site, Erase) > 0);
        assert_eq!(c.visits_today(site), (0, 0));
        assert!(c.world.economy.records.0[&site].ownership.is_none());
        assert!(c
            .place_history(site)
            .iter()
            .any(|(_, s)| s.contains("treasury")));
        assert!(c
            .place_history(site)
            .iter()
            .any(|(_, s)| s.contains("Premises removed")));
        assert!(c.validate_economy());
        c.world.economy.records.visit(site, day, 705, who, None);
        assert_eq!(c.visits_today(site), (1, 1));
        assert!(c.place_regulars(site).is_empty());
        Ok(())
    }

    #[test]
    fn ledger_owner_and_worker_changes_are_recorded_once() {
        let mut c = super::super::tests::town();
        for _ in 0..90 {
            c.step();
        }
        let site = c.venue_ids()[0];
        let (&worker, resident) = c
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| r.job == Some(site))
            .unwrap();
        let home = resident.home;
        c.world.finance.firms.entry(site).or_default();
        c.record_place_rosters();
        c.world.banking.grant_test_firm(home, site);
        c.world.economy.residents.get_mut(&worker).unwrap().job = None;
        c.record_place_rosters();
        let history = c.place_history(site);
        assert!(history
            .iter()
            .any(|(id, text)| *id == Some(worker) && text.contains("left staff")));
        assert!(history
            .iter()
            .any(|(_, text)| text.contains(&c.street_address(home))));
        c.record_place_rosters();
        assert_eq!(history, c.place_history(site));
    }

    #[test]
    fn ledger_bounds_detailed_events_without_losing_daily_counts() {
        let mut ledger = Records::default();
        for day in 1..=30 {
            for who in 1..=64 {
                ledger.visit(5, day, 120, who, None);
            }
        }
        let p = &ledger.0[&5];
        assert_eq!(p.recent.len(), RECENT);
        assert_eq!(p.days.len(), DAYS as usize);
        assert_eq!(p.days.back().unwrap().1.len(), 64);
        assert!(ledger.valid(30));
        assert!(!ledger.valid(29));
    }
}
