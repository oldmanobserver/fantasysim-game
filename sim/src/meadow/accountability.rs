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
        for (origin, id, map, _) in self
            .regional_drivers()
            .into_iter()
            .chain(self.regional_riders())
            .chain(self.regional_mechanics())
        {
            if !travelling.insert((origin, id)) {
                conflicts += 1;
            }
            if map == here && origin != here {
                visiting += 1;
            }
        }
        let playing = self.active_players();
        conflicts += playing
            .keys()
            .filter(|&&id| travelling.contains(&(here, id)))
            .count();
        let mut report = vec![
            format!("{} in town / {camp} in camp", w.economy.residents.len()),
            format!("{posts} sites / {} staff", staff.len()),
            format!("{vacant} open posts / {conflicts} conflicts"),
            format!("{} playing / {visiting} visiting", playing.len()),
            format!(
                "{} travelling from here",
                travelling.iter().filter(|(home, _)| *home == here).count()
            ),
        ];
        if let Some(c) = &w.camp {
            report.push(c.summary());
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
    assert_eq!(lines[0], "0 in town / 6 in camp");
    assert!(lines[2].ends_with("0 conflicts"));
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
                let job = self.stable_duty(origin, id).unwrap_or(job);
                return Some(format!("{job} / Map {map} at {at} / from {origin}"));
            }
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
