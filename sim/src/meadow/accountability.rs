use super::*;
use std::collections::BTreeSet;
impl City {
    pub fn staffing_audit(&self) -> Vec<String> {
        let w = &self.world;
        let mut staff = BTreeSet::new();
        let mut conflicts = 0;
        let mut vacant = 0;
        let mut posts = 0;
        for (crew, need) in w
            .services
            .sites
            .values()
            .filter(|s| s.progress == 6 && s.staffing != 2)
            .map(|s| (&s.workers, s.kind.required()))
            .chain(
                w.castle
                    .estates
                    .values()
                    .map(|e| (&e.workers, e.kind.required())),
            )
        {
            posts += 1;
            vacant += (need as usize).saturating_sub(crew.len());
            for id in crew {
                if !staff.insert(*id) || !w.economy.residents.contains_key(id) {
                    conflicts += 1;
                }
            }
        }
        let camp = w.camp.as_ref().map_or(0, |c| {
            conflicts += c
                .people
                .keys()
                .filter(|p| w.economy.residents.contains_key(*p))
                .count();
            c.people.len()
        });
        let here = self.district_number();
        let mut travelling = BTreeSet::new();
        let mut visiting = 0;
        let mut away = 0;
        for (origin, id, map, _) in self
            .regional_drivers()
            .into_iter()
            .chain(self.regional_riders())
            .chain(self.regional_mechanics())
        {
            if !travelling.insert((origin, id)) {
                conflicts += 1;
            } else if map == here && origin != here {
                visiting += 1;
            } else if origin == here && map != here {
                away += 1;
            }
            if !self
                .regional_city(origin)
                .is_some_and(|c| c.world.economy.residents.contains_key(&id))
            {
                conflicts += 1;
            }
        }
        let playing = self.active_players();
        conflicts += playing
            .keys()
            .filter(|&&id| travelling.contains(&(here, id)))
            .count();
        let mut responding = 0;
        for &id in w.economy.residents.keys().filter(|&&id| self.is_guard(id)) {
            responding += 1;
            if self.riding(id) || playing.contains_key(&id) || staff.contains(&id) {
                conflicts += 1;
            }
        }
        conflicts += w
            .passengers
            .iter()
            .filter(|&&id| !travelling.contains(&(here, id)))
            .count();
        let mut report = vec![
            format!("{} registered / {camp} in camp", w.economy.residents.len()),
            format!(
                "{responding} responding / {} on watch",
                w.castle
                    .estates
                    .keys()
                    .filter(|&&site| self.estate_round(site).is_some())
                    .count()
            ),
            format!("{posts} sites / {} staff", staff.len()),
            format!("{vacant} open posts / {conflicts} conflicts"),
            format!("{} playing / {visiting} visiting", playing.len()),
            format!(
                "{} travelling from here",
                travelling.iter().filter(|(home, _)| *home == here).count()
            ),
        ];
        report.push(format!(
            "{} present / {away} away",
            (w.economy.residents.len() + camp).saturating_sub(away) + visiting
        ));
        if let Some(c) = &w.camp {
            report.push(c.summary());
        }
        if w.settlement_source.is_some() {
            report.extend(self.village_report());
        }
        report
    }
}
#[test]
fn accountability_camp_is_counted_once() {
    let mut city = City::new_game(3, [8; 5]);
    city.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Wilderness, &mut city, 6000, 1).unwrap());
    let lines = city.staffing_audit();
    assert_eq!(lines[0], "0 registered / 6 in camp");
    assert!(lines.iter().any(|line| line.ends_with("/ 0 conflicts")));
}
impl City {
    pub fn location_record(&self, origin: u16, id: u64) -> Option<String> {
        let home = self
            .regional_city(origin)
            .or_else(|| (origin == self.district_number()).then_some(self))?;
        if let Some(c) = home
            .world
            .camp
            .as_ref()
            .filter(|c| c.people.contains_key(&id))
        {
            return Some(format!(
                "Map {origin} / Camp {} / {:?}",
                c.site, c.people[&id].duty
            ));
        }
        let resident = home.world.economy.residents.get(&id)?;
        for (job, trips) in [
            ("Driver", self.regional_drivers()),
            ("Axle repair", self.regional_mechanics()),
            ("Passenger", self.regional_riders()),
        ] {
            if let Some((_, _, map, at)) = trips
                .into_iter()
                .find(|&(m, p, _, _)| m == origin && p == id)
            {
                if job == "Passenger" {
                    if let Some((_, _, _, venue, reason)) = self
                        .regional_visitors()
                        .into_iter()
                        .find(|&(o, i, _, _, _)| o == origin && i == id)
                    {
                        return Some(format!("{reason} / Map {map} at {venue} / from {origin}"));
                    }
                    if let Some(host) = self.regional_city(map) {
                        for &site in host.world.services.sites.keys() {
                            if let Some(slot) = self
                                .visiting_lineup(map, site)
                                .iter()
                                .position(|&p| p == (origin, id))
                            {
                                return Some(format!(
                                    "Away player {} / Map {map} at {site} / from {origin}",
                                    slot + 1
                                ));
                            }
                        }
                    }
                }
                let job = self.stable_duty(origin, id).unwrap_or(job);
                return Some(format!("{job} / Map {map} at {at} / from {origin}"));
            }
        }
        if home.is_guard(id) {
            return Some(format!(
                "Map {origin} / Defense response / {} to {}",
                resident.at, resident.next
            ));
        }
        if let Some((site, slot)) = home.active_players().get(&id) {
            return Some(format!(
                "Map {origin} / {} / Player {}",
                home.venue_name(*site),
                slot + 1
            ));
        }
        Some(format!(
            "Map {origin} / {} to {}",
            resident.at, resident.next
        ))
    }
}
#[test]
fn accountability_no_cross_map_alias() {
    let mut town = City::new_game(7, [8; 5]);
    town.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Homesteaders, &mut town, 6000, 2).unwrap());
    let id = *town
        .world
        .camp
        .as_ref()
        .unwrap()
        .people
        .keys()
        .next()
        .unwrap();
    assert!(town
        .location_record(town.district_number(), id)
        .unwrap()
        .contains("Camp"));
    assert_eq!(town.location_record(u16::MAX, id), None);
}

#[test]
fn accountability_real_guests_only() -> Result<(), String> {
    let mut c = City::festival([36, 12, 16, 30, 24])?;
    let venue = c
        .venue_ids()
        .into_iter()
        .max_by_key(|&i| c.venue_attendance(i))
        .unwrap();
    let ids: BTreeSet<_> = c.venue_guests(venue).collect();
    assert!(ids.len() >= 10);
    assert_eq!(ids.len(), c.venue_attendance(venue) as usize);
    for &id in &ids {
        assert!(c.location_record(c.district_number(), id).is_some());
        assert!(!c.active_players().contains_key(&id));
    }
    let save = c.encode()?;
    let who = *ids.first().unwrap();
    c.world.economy.residents.get_mut(&who).unwrap().blocked = true;
    assert_eq!(c.venue_attendance(venue) as usize, ids.len() - 1);
    c.restore(&save)?;
    assert_eq!(ids, c.venue_guests(venue).collect());
    Ok(())
}

#[test]
fn accountability_away_lineup_keeps_one_identity() -> Result<(), String> {
    let mut c = City::league_visit([36, 12, 16, 30, 24], province::Extent::Kingdom)?;
    let host = c.district_number();
    let site = tile(56, 36).unwrap();
    let team = c.visiting_lineup(host, site);
    assert_eq!(team.len(), 7);
    assert_eq!(team.iter().collect::<BTreeSet<_>>().len(), 7);
    c.restore(&c.encode()?)?;
    for &(origin, id) in &team {
        assert_ne!(origin, host);
        assert!(c
            .location_record(origin, id)
            .unwrap()
            .starts_with("Away player"));
    }
    while c.minute() < 1262 {
        c.step();
    }
    assert!(c.visiting_lineup(host, site).is_empty());
    Ok(())
}

#[test]
fn accountability_civic_relief_while_away() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let library = tile(48, 46).unwrap();
    let road = library + 2 * SIDE;
    c.edit(road, road + 12, Road);
    c.edit(road + SIDE, road + SIDE + 12, Homes);
    c.place_service(library, services::Kind::Library)?;
    for _ in 0..65 {
        c.step();
    }
    let first = c.world.services.sites[&library].crew().to_vec();
    assert!(!first.is_empty());
    c.world.passengers.extend(first.iter().copied());
    assert!(!c
        .staffing_audit()
        .iter()
        .any(|s| s.ends_with("/ 0 conflicts")));
    c.service_staff();
    assert!(c.world.services.sites[&library]
        .crew()
        .iter()
        .all(|who| !first.contains(who)));
    c.world.passengers.clear();
    c.service_staff();
    assert_eq!(first, c.world.services.sites[&library].crew());
    Ok(())
}
