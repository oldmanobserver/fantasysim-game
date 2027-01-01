//! One shared review after all district clocks advance. Never run twice when changing view.
use super::*;
use society::Passport;
type Kin = (Passport, [Passport; 2]);
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::meadow::province) struct Chronicle {
    kin: Vec<Kin>,
    log: std::collections::VecDeque<String>,
    bookings: Vec<(u16, u16, Id)>,
    moves: u64,
    rescued: u64,
    grants: i64,
    table: BTreeMap<u16, [u32; 2]>,
    last: Option<(u16, u16, [u8; 2])>,
}
impl Chronicle {
    pub(in crate::meadow::province) fn valid(&self) -> bool {
        self.bookings
            .iter()
            .all(|&(h, v, i)| h != v && h < u16::MAX && v < u16::MAX && i < PLANE)
            && self.log.len() <= 64
            && self.log.iter().all(|s| s.len() <= 120)
            && self.moves < u64::MAX / 2
            && self.rescued <= self.moves
            && (0..i64::MAX / 2).contains(&self.grants)
            && self.kin.windows(2).all(|p| p[0].0 < p[1].0)
            && self
                .kin
                .iter()
                .all(|(child, parents)| !parents.contains(child))
    }
    fn migrate(&mut self, from: u16, a: &mut City, b: &mut City, bonus: u32) {
        if !a.world.society.permits_migration() || !b.world.society.permits_migration() {
            return;
        }
        if let Some((n, _, _, _)) = a.world.society.refugee_request() {
            let cost = 4 + 7 * n as i64;
            let f = &b.world.finance;
            if !b.world.society.camps_open()
                || f.arrears > 0
                || f.cash < cost
                || b.total.people == 0
            {
                return;
            }
            if let Some(party) = a
                .world
                .society
                .depart(1 + u64::from(a.world.seed), u64::from(from))
            {
                self.remember(&party.kin);
                b.receive(party);
                self.rescued += n as u64;
                let grant = (a.world.finance.cash.max(0) / 10).min(cost);
                a.world.finance.cash -= grant;
                a.world.finance.outside += grant;
                b.world.finance.cash += grant;
                b.world.finance.outside -= grant;
                self.grants += grant;
                self.moves += n as u64;
            }
            return;
        }
        let Some((score, _)) = b.lodging() else {
            return;
        };
        // The destination is exclusively borrowed and its lodging cannot change during transfer.
        let Some(party) = a.volunteer(1 + u64::from(a.world.seed), u64::from(from), score + bonus)
        else {
            return;
        };
        if !b.host_migrant(&party) {
            a.receive(party);
            return;
        }
        self.remember(&party.kin);
        self.moves += 1;
    }
}
impl City {
    pub(in crate::meadow) fn review_region(&mut self) {
        let now = self.region_tick();
        if !matches!(now % 720, 120 | 299 | 390)
            || self.province.as_ref().is_none_or(|p| p.others.is_empty())
        {
            return;
        }
        if now % 720 == 299 {
            self.regional_kickoff(now);
            return;
        }
        let mut pairs = std::collections::BTreeSet::new();
        for (a, _, b, _) in self.regional_links() {
            pairs.insert((a, b));
        }
        let routes: Vec<_> = pairs
            .into_iter()
            .filter(|&(a, b)| self.journey_path(a, b).is_some())
            .collect();
        if now % 720 == 120 {
            self.invite_teams(&routes, now / 5040);
            return;
        }
        let finals = self.league_results();
        let mut p = self.province.take().unwrap();
        let active = p.state.active;
        let book = &mut p.state.chronicle;
        book.bookings.clear();
        book.descendants(active, self);
        for (&site, city) in &p.others {
            book.descendants(site, city);
        }
        for (home, away, score) in finals {
            book.record_game(home, away, score);
            book.note(
                now,
                format!(
                    "Skyball   #{}   {} - {}   #{}",
                    home + 1,
                    score[0],
                    score[1],
                    away + 1
                ),
            );
        }
        let mut used = std::collections::BTreeSet::new();
        for (a, b) in routes {
            let distress = |i| {
                let c = if i == active { &*self } else { &p.others[&i] };
                c.world.society.refugee_request().is_some()
            };
            let (from, to) = if distress(a) {
                (a, b)
            } else if distress(b) {
                (b, a)
            } else if (now / 720 + u64::from(a)).is_multiple_of(2) {
                (a, b)
            } else {
                (b, a)
            };
            if used.contains(&from) || used.contains(&to) {
                continue;
            }
            let evacuated = book.rescued;
            let before = book.moves;
            let mut review =
                |source: &mut City, target: &mut City| book.migrate(from, source, target, 0);
            if from == active {
                review(self, p.others.get_mut(&to).unwrap());
            } else if to == active {
                review(p.others.get_mut(&from).unwrap(), self);
            } else {
                let mut source = p.others.remove(&from).unwrap();
                review(&mut source, p.others.get_mut(&to).unwrap());
                p.others.insert(from, source);
            }
            if book.moves > before {
                let action = if book.rescued > evacuated {
                    "evacuated"
                } else {
                    "moved"
                };
                book.note(
                    now,
                    format!(
                        "{} {action}   #{} to #{}",
                        book.moves - before,
                        from + 1,
                        to + 1
                    ),
                );
                used.extend([from, to]);
            }
        }
        self.province = Some(p);
    }
}
#[test]
fn migrant_keeps_identity_and_population() -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let id = tile(44, 46).unwrap();
    city.author(creator::Action::Village, id, id)?;
    for _ in 0..720 {
        city.step();
    }
    let mut other = city.clone();
    let n = city.total.people;
    let mut book = Chronicle::default();
    book.migrate(7, &mut city, &mut other, 500);
    assert_eq!(book.moves, 1);
    assert_eq!(n * 2, city.total.people + other.total.people);
    other.restore(&other.encode()?)?;
    assert!(other.world.economy.residents.keys().any(|&id| other
        .world
        .society
        .passport(47, 8, id)
        .map
        == 7));
    Ok(())
}
impl Chronicle {
    fn record_game(&mut self, home: u16, away: u16, score: [u8; 2]) {
        self.last = Some((home, away, score));
        for (site, a, b) in [(home, score[0], score[1]), (away, score[1], score[0])] {
            let team = self.table.entry(site).or_default();
            team[0] = team[0].saturating_add(1);
            team[1] = team[1].saturating_add(if a > b { 3 } else { u32::from(a == b) });
        }
    }
}
#[test]
fn finals_only() -> Result<(), String> {
    let mut c = City::festival([36, 12, 16, 30, 24])?;
    let site = tile(56, 36).unwrap();
    assert_eq!(c.final_skyball(site), None);
    while c.minute() < 1260 {
        c.step();
    }
    let mut book = Chronicle::default();
    book.record_game(
        4,
        5,
        c.final_skyball(site).expect("completed stadium match"),
    );
    assert_eq!(book.table[&4][0], 1);
    assert!((2..=3).contains(&(book.table[&4][1] + book.table[&5][1])));
    Ok(())
}

#[test]
fn relief_requires_funding_and_acceptance() -> Result<(), String> {
    let mut a = City::new(46, [36, 12, 16, 30, 24]);
    let id = tile(44, 46).unwrap();
    a.author(creator::Action::Village, id, id)?;
    for _ in 0..2880 {
        a.step();
    }
    let mut b = a.clone();
    let home = *a.world.finance.households.keys().next().unwrap();
    a.quake(home, false, false);
    let n = a.world.society.refugee_request().unwrap().0;
    let cash = a.world.finance.cash + b.world.finance.cash;
    let mut book = Chronicle::default();
    b.world.society.toggle_camp();
    book.migrate(7, &mut a, &mut b, 0);
    assert_eq!(book.moves, 0);
    b.world.society.toggle_camp();
    book.migrate(7, &mut a, &mut b, 0);
    assert_eq!(book.rescued, n as u64);
    assert_eq!(cash, a.world.finance.cash + b.world.finance.cash);
    assert!(b.world.society.waiting_families() > 0);
    b.restore(&b.encode()?)?;
    Ok(())
}

impl Chronicle {
    fn remember(&mut self, links: &[Kin]) {
        for &(child, parents) in links {
            if !parents.contains(&child) {
                if let Err(i) = self.kin.binary_search_by_key(&child, |x| x.0) {
                    self.kin.insert(i, (child, parents));
                }
            }
        }
    }
    fn descendants(&mut self, site: u16, c: &City) {
        let s = &c.world.society;
        let pass = |id| s.passport(1 + u64::from(c.world.seed), site as u64, id);
        for (&id, r) in &c.world.economy.residents {
            if let Some(parents) = s.parents_of(r.home, id) {
                let pair = parents.map(pass);
                if pair.iter().any(|p| p.map != site as u64) {
                    self.remember(&[(pass(id), pair)]);
                }
            }
        }
    }
}
impl City {
    pub fn regional_parents(&self, id: u64) -> Option<[Passport; 2]> {
        let p = self.province.as_ref()?;
        let pass = self.world.society.passport(
            1 + u64::from(self.world.seed),
            self.district_number() as u64,
            id,
        );
        let kin = &p.state.chronicle.kin;
        Some(kin[kin.binary_search_by_key(&pass, |x| x.0).ok()?].1)
    }
}
#[test]
fn family_archive_keeps_original_parents() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    city.open_province(Extent::County);
    let child = city
        .world
        .society
        .passport(47, city.district_number() as u64, 7);
    let parents = [1, 2].map(|i| city.world.society.passport(47, i, 7));
    let book = &mut city.province.as_mut().unwrap().state.chronicle;
    book.remember(&[(child, parents), (child, parents)]);
    assert_eq!(book.kin.len(), 1);
    assert!(book.valid());
    city.restore(&city.encode().unwrap()).unwrap();
    assert_eq!(city.regional_parents(7), Some(parents));
}

impl Chronicle {
    fn note(&mut self, now: u64, line: String) {
        if self.log.len() == 64 {
            self.log.pop_front();
        }
        self.log
            .push_back(format!("Day {}   {line}", 1 + now / 720));
    }
}
impl City {
    pub fn region_report(&self) -> Vec<String> {
        let Some(p) = self.province.as_ref() else {
            return vec!["Open a region to follow neighbouring towns.".into()];
        };
        let book = &p.state.chronicle;
        let site = self.district_number();
        let (districts, people) = self.region_totals();
        let name = |i| {
            self.town_name(i)
                .unwrap_or_else(|| format!("#{}", u32::from(i) + 1))
        };
        let mut lines = vec![
            format!(
                "{}   #{}   /   {}",
                name(site),
                site + 1,
                self.regional_resource(site).unwrap_or("Local")
            ),
            format!(
                "{districts} districts   {people} residents   {} crossings",
                self.regional_links().len()
            ),
            format!(
                "{} moved   {} evacuated   {} cr relief",
                book.moves - book.rescued,
                book.rescued,
                book.grants
            ),
            format!("{} family links across districts", book.kin.len()),
        ];
        if let Some((a, b, [x, y])) = book.last {
            lines.push(format!("{}  {x} - {y}  {}", name(a), name(b)));
        }
        let mut standings: Vec<_> = book.table.iter().collect();
        standings.sort_by_key(|(_, v)| std::cmp::Reverse(v[1]));
        for (&id, [games, pts]) in standings {
            lines.push(format!("{}   {games} games   {pts} points", name(id)));
        }
        lines.extend(self.traffic_lines());
        lines.extend(book.log.iter().rev().cloned());
        lines
    }
}
#[test]
fn history_round_trip() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.open_province(Extent::County);
    for i in 0..80 {
        c.province
            .as_mut()
            .unwrap()
            .state
            .chronicle
            .note(i * 720, "Road".into());
    }
    let data = c.encode().unwrap();
    c.restore(&data).unwrap();
    let lines = c.region_report();
    assert_eq!(lines.len(), 68);
    assert!(lines[4].starts_with("Day 80 "));
}
impl City {
    fn regional_kickoff(&mut self, now: u64) {
        let arrived: Vec<_> = self
            .province
            .as_ref()
            .unwrap()
            .state
            .chronicle
            .bookings
            .iter()
            .copied()
            .filter(|&(h, v, i)| self.team_present(v, h, i))
            .collect();
        let mut p = self.province.take().unwrap();
        for &(home, away, stadium) in &arrived {
            let town = if home == p.state.active {
                &mut *self
            } else if let Some(c) = p.others.get_mut(&home) {
                c
            } else {
                continue;
            };
            if town.arena_open(stadium) {
                town.world.away_club = Some((town.day(), stadium, away));
                p.state
                    .chronicle
                    .note(now, format!("Kickoff   #{} hosts #{}", home + 1, away + 1));
            }
        }
        self.province = Some(p);
    }
    fn invite_teams(&mut self, routes: &[(u16, u16)], week: u64) {
        let mut booked = std::collections::BTreeSet::new();
        let mut fixtures = vec![];
        for i in 0..routes.len() {
            let (a, b) = routes[(i + week as usize) % routes.len()];
            let mut options = [(a, b), (b, a)];
            if !week.is_multiple_of(2) {
                options.reverse();
            }
            for (home, away) in options {
                let (Some(h), Some(v)) = (self.settlement_root(home), self.settlement_root(away))
                else {
                    continue;
                };
                if h == v || booked.contains(&h) || booked.contains(&v) {
                    continue;
                }
                let host = self.regional_city(home).unwrap();
                if !host.match_day() {
                    continue;
                }
                let Some(stadium) = host.world.services.sites.iter().find_map(|(&i, s)| {
                    (s.kind == services::Kind::Stadium && host.arena_open(i)).then_some(i)
                }) else {
                    continue;
                };
                if self.team_coach(away, home, stadium) {
                    booked.extend([h, v]);
                    fixtures.push((home, away, stadium));
                    break;
                }
            }
        }
        self.province.as_mut().unwrap().state.chronicle.bookings = fixtures;
    }
    fn league_results(&self) -> Vec<(u16, u16, [u8; 2])> {
        self.province
            .as_ref()
            .unwrap()
            .state
            .chronicle
            .bookings
            .iter()
            .filter_map(|&(h, v, i)| {
                let host = self.regional_city(h)?;
                if host.world.away_club != Some((host.day(), i, v)) {
                    return None;
                }
                Some((
                    self.settlement_root(h)?,
                    self.settlement_root(v)?,
                    host.final_skyball(i)?,
                ))
            })
            .collect()
    }
}
#[test]
fn local_fixture_cannot_award_remote_points() -> Result<(), String> {
    let mut c = City::festival([36, 12, 16, 30, 24])?;
    while c.minute() < 1260 {
        c.step();
    }
    c.open_province(Extent::Village);
    let h = c.district_number();
    let v = h + 1;
    c.enter_district(v)?;
    c.enter_district(h)?;
    let id = tile(56, 36).unwrap();
    c.province
        .as_mut()
        .unwrap()
        .state
        .chronicle
        .bookings
        .push((h, v, id));
    assert!(c.league_results().is_empty());
    c.world.away_club = Some((c.day(), id, v));
    assert_eq!(c.league_results().len(), 1);
    c.enter_district(v)?;
    assert_eq!(c.league_results().len(), 1);
    Ok(())
}

#[test]
fn repeated_migration_records_preserve_kin_without_storage_growth() {
    let mut book = Chronicle::default();
    let pass = |person| Passport {
        world: 1,
        map: 2,
        person,
    };
    let links: Vec<_> = (3..=66).map(|i| (pass(i), [pass(1), pass(2)])).collect();
    book.remember(&links);
    for day in 0..64 {
        book.note(day * 720, "Departure".into());
    }
    let capacities = (book.log.capacity(), book.kin.capacity());
    for day in 64..36_000 {
        book.remember(&links);
        book.note(day * 720, "Arrival".into());
    }
    assert!(book.valid() && book.kin == links);
    assert_eq!((book.log.capacity(), book.kin.capacity()), capacities);
    assert_eq!(book.log.len(), 64);
    assert_eq!(book.log.front().unwrap(), "Day 35937   Arrival");
    assert_eq!(book.log.back().unwrap(), "Day 36000   Arrival");
}
