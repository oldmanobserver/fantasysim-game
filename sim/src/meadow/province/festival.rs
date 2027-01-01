//! Match day is a normal playable town. Let the street simulation build,
//! hire, supply, book and walk the guests before handing control to the player.
use super::*;

impl City {
    pub fn festival(capacity: [u32; 5]) -> Result<Self, String> {
        let mut city = Self::new(46, capacity);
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
        let tavern = at(50, 47);
        while city.minute() < 1140 {
            city.step();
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
