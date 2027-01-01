//! Match day is a normal playable town. Let the street simulation build,
//! hire, supply, book and walk the guests before handing control to the player.
use super::*;
mod chronicle;
pub(super) use chronicle::Chronicle;
impl City {
    fn fair_site(&self) -> Option<Id> {
        let e = &self.world.economy;
        self.venue_ids()
            .into_iter()
            .filter(|&id| {
                self.district(id).is_some() && e.residents.values().any(|r| r.job == Some(id))
            })
            .filter_map(|id| {
                let seats = self.taproom(id)?.capacity() as u32;
                (seats > self.venue_attendance(id)).then_some((seats, id))
            })
            .max()
            .map(|(_, id)| id)
    }
    pub fn visitor_event(&self) -> Option<(Id, &'static str)> {
        if self.day() % 7 == 4 {
            return self.fair_site().map(|i| (i, "Festival"));
        }
        self.match_day()
            .then(|| {
                self.world
                    .services
                    .sites
                    .keys()
                    .copied()
                    .find(|&i| self.arena_open(i))
            })
            .flatten()
            .map(|i| (i, "Skyball"))
    }
}

impl City {
    pub fn festival(capacity: [u32; 5]) -> Result<Self, String> {
        Self::match_town(capacity, true)
    }
    #[cfg(test)]
    pub(crate) fn neighborhood_match(capacity: [u32; 5]) -> Result<Self, String> {
        Self::match_town(capacity, false)
    }
    pub fn league_visit(capacity: [u32; 5], extent: Extent) -> Result<Self, String> {
        let mut city = Self::match_site(capacity, true)?;
        let mut guests = Self::match_site(capacity, true)?;
        city.edit(tile(86, 46).unwrap(), tile(123, 46).unwrap(), Road);
        guests.edit(tile(0, 46).unwrap(), tile(31, 46).unwrap(), Road);
        city.found_region(extent);
        guests.world.independent = true;
        let home = city.district_number();
        let away = home + 1;
        let p = city.province.as_mut().unwrap();
        p.state.epochs.insert(away, 0);
        p.others.insert(away, guests);
        while city.minute() < 1140 {
            city.step();
        }
        let stadium = tile(56, 36).unwrap();
        if !city.fixture_live(stadium)
            || !city.team_present(away, home, stadium)
            || city.world.away_club.is_none()
        {
            return Err(format!(
                "Missing squad {:?}, {:?}, {:?}",
                city.region_report(),
                city.regional_riders(),
                city.venue_lines(stadium)
            ));
        }
        Ok(city)
    }
    fn match_site(capacity: [u32; 5], professional: bool) -> Result<Self, String> {
        let mut city = Self::new(46, capacity);
        city.author_depot(tile(56, 36).unwrap());
        city.welcome_all_peoples();
        let at = |x, z| tile(x, z).unwrap();
        for (kind, x, z, end_x, end_z) in [
            (Road, 32, 46, 65, 46),
            (Homes, 36, 47, 48, 49),
            (Farms, 44, 42, 47, 45),
            (Commerce, 50, 47, 51, 48),
            (Industry, 60, 47, 61, 48),
            (Homes, 54, 47, 59, 49),
        ] {
            if city.edit(at(x, z), at(end_x, end_z), kind) == 0 {
                return Err(format!("Festival site unavailable at {x},{z}"));
            }
        }
        let arena = at(51, 43);
        city.place_service(arena, services::Kind::Arena)?;
        let stadium = at(56, 36);
        if professional {
            city.world.landform = Landform::Lowlands;
            city.edit(at(66, 46), at(85, 46), Road);
            city.place_service(stadium, services::Kind::Stadium)?;
            for (kind, x, z, u, v) in [
                (Road, 32, 54, 85, 54),
                (Road, 32, 47, 32, 53),
                (Road, 85, 47, 85, 53),
                (Road, 63, 47, 63, 53),
                (Homes, 33, 51, 62, 53),
                (Homes, 64, 47, 84, 49),
                (Homes, 64, 51, 84, 53),
                (Farms, 68, 42, 79, 45),
                (Commerce, 52, 47, 53, 48),
                (Commerce, 80, 44, 83, 45),
                (Homes, 34, 42, 43, 45),
                // Local households supply both squads, event crews and the stands.
                (Farms, 33, 55, 48, 58),
                (Commerce, 49, 55, 52, 56),
                (Homes, 53, 55, 72, 57),
                (Commerce, 73, 55, 76, 56),
                (Farms, 77, 55, 84, 58),
            ] {
                if city.edit(at(x, z), at(u, v), kind) == 0 {
                    return Err(format!("Unavailable match site {x},{z}"));
                }
            }
        }
        Ok(city)
    }
    fn match_town(capacity: [u32; 5], professional: bool) -> Result<Self, String> {
        let mut city = Self::match_site(capacity, professional)?;
        let at = |x, z| tile(x, z).unwrap();
        let arena = at(51, 43);
        let stadium = at(56, 36);
        let tavern = at(50, 47);
        while city.minute() < 1140 {
            city.step();
        }
        if professional && (!city.fixture_live(stadium) || city.venue_attendance(stadium) == 0) {
            return Err(format!(
                "Stadium unavailable {:?} people {}",
                city.venue_lines(stadium),
                city.total.people
            ));
        }
        if !city.fixture_live(arena)
            || city.venue_attendance(arena) == 0
            || city.venue_kind(tavern) != "Tavern"
            || city.venue_attendance(tavern) == 0
        {
            return Err(format!(
                "Match day did not open. Arena {} visitors. Sites {:?}",
                city.venue_attendance(arena),
                city.venue_ids()
                    .into_iter()
                    .map(|id| (id, city.venue_kind(id), city.venue_attendance(id)))
                    .collect::<Vec<_>>()
            ));
        }
        city.undo.clear();
        city.redo.clear();
        Ok(city)
    }
}

#[test]
fn match_and_tavern_share_a_playable_evening() -> Result<(), String> {
    let mut city = City::festival([36, 12, 16, 30, 24])?;
    let arena = city.next_arena(None).unwrap();
    assert_eq!(arena, tile(56, 36).unwrap());
    assert!(city.fixture_live(tile(51, 43).unwrap()));
    assert!(
        city.venue_attendance(arena) >= 100,
        "{} at stadium, {} residents",
        city.venue_attendance(arena),
        city.total.people
    );
    assert!(city.venue_attendance(tile(51, 43).unwrap()) > 0);
    let tavern = city
        .venue_ids()
        .into_iter()
        .find(|&id| city.venue_kind(id) == "Tavern")
        .unwrap();
    assert!(city.fixture_live(arena));
    let room = city.taproom(tavern).unwrap();
    assert!(room.wide && room.deep);
    for site in [arena, tavern] {
        assert!(city.venue_attendance(site) > 0);
    }
    assert!(!city.undo(false));
    let save = city.encode()?;
    let mut copy = City::new(46, city.capacity);
    copy.restore(&save)?;
    assert_eq!(save, copy.encode()?);
    for _ in 0..65 {
        city.step();
        copy.step();
    }
    assert!(!city.fixture_live(arena));
    assert_eq!(city.venue_attendance(arena), 0);
    assert_eq!(city.encode()?, copy.encode()?);
    Ok(())
}
#[test]
fn festival_needs_staff_and_seats() -> Result<(), String> {
    let mut c = City::festival([36, 12, 16, 30, 24])?;
    while c.minute() < 1300 {
        c.step();
    }
    c.world.ticks += 3 * 720;
    assert_eq!(c.visitor_event().map(|v| v.1), Some("Festival"));
    for r in c.world.economy.residents.values_mut() {
        r.job = None;
    }
    assert_eq!(c.visitor_event(), None);
    Ok(())
}
#[test]
fn league_visit_delivers_away_team() -> Result<(), String> {
    let mut city = City::league_visit([36, 12, 16, 30, 24], Extent::Kingdom)?;
    city.restore(&city.encode()?)?;
    while city.minute() < 1262 {
        city.step();
    }
    assert!(city.region_report().iter().any(|s| s.contains("points")));
    Ok(())
}
