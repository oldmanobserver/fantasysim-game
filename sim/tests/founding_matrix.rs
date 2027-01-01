use observer_sim::meadow::{
    province::Extent,
    settlers::{Camp, Scenario},
    tile, City, PEOPLES,
};

#[test]
fn five_origins_and_eight_peoples_play_through_first_winter() -> Result<(), String> {
    for start in Scenario::ALL {
        let mut spring = Vec::new();
        for (i, name) in PEOPLES.iter().enumerate() {
            let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
            let mut party = Camp::new(start, &mut city, tile(38, 48).unwrap(), 1 << i)?;
            let people = party.people.keys().copied().collect::<Vec<_>>();
            for hour in 0..360 * 24 {
                party.advance_hour(&city);
                if hour == 180 * 24 {
                    let bytes = serde_json::to_vec(&party).unwrap();
                    let replay: Camp = serde_json::from_slice(&bytes).unwrap();
                    assert_eq!(party, replay);
                    party = replay;
                }
            }
            assert_eq!(people, party.people.keys().copied().collect::<Vec<_>>());
            if party.winter.abandoned {
                assert!(party.winter.short_days >= 7);
            } else {
                assert_eq!(party.hours, 360 * 24);
                spring.push(*name);
            }
        }
        println!("{} reached spring {:?}", start.label(), spring);
        assert!(!spring.is_empty() || start == Scenario::Refugees);
    }
    Ok(())
}
#[test]
fn eight_sponsored_starts_survive_a_border_reload() -> Result<(), String> {
    for i in 0..PEOPLES.len() {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.found_region(Extent::Village);
        city.world.camp = Some(Camp::new(
            Scenario::Wilderness,
            &mut city,
            tile(38, 48).unwrap(),
            1 << i,
        )?);
        for _ in 0..120 {
            city.step();
        }
        let to = city.district_number() + 1;
        city.sponsor_colony(to)?;
        city.restore(&city.encode()?)?;
        for _ in 0..8 {
            city.step();
        }
        assert_eq!(city.region_totals(), (2, 6));
        let camp = city.regional_city(to).unwrap().world.camp.as_ref().unwrap();
        assert!(camp.people.values().all(|p| p.ancestry == 1 << i));
    }
    Ok(())
}
