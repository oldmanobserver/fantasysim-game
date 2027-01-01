use observer_sim::meadow::{
    province::Extent,
    settlers::{Camp, Scenario},
    tile, City, Landform, PEOPLES,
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
        assert_eq!(
            spring.len(),
            PEOPLES.len(),
            "A viable meadow must support every founding ancestry"
        );
    }
    Ok(())
}
#[test]
fn all_mixed_pairs_keep_their_traditions_across_three_terrains() -> Result<(), String> {
    for left in 0..8 {
        for right in left + 1..8 {
            for (i, (terrain, x, z)) in [
                (Landform::Vale, 41, 48),
                (Landform::Lowlands, 62, 62),
                (Landform::Ridges, 88, 36),
            ]
            .into_iter()
            .enumerate()
            {
                let mut city = City::new_game(112 + i as u32, [36, 12, 16, 30, 24]);
                city.world.landform = terrain;
                let ancestry = (1 << left) | (1 << right);
                let mut camp = Camp::assemble(
                    Scenario::Wilderness,
                    &mut city,
                    tile(x, z).unwrap(),
                    ancestry,
                    (i + 1) as u8,
                    i == 2,
                )?;
                assert_ne!(camp.people[&1].tradition, camp.people[&2].tradition);
                for _ in 0..24 * 3 {
                    camp.advance_hour(&city);
                }
                let mut resumed: Camp =
                    serde_json::from_slice(&serde_json::to_vec(&camp).unwrap()).unwrap();
                for _ in 0..24 * 4 {
                    camp.advance_hour(&city);
                    resumed.advance_hour(&city);
                }
                assert_eq!(camp, resumed);
                assert_eq!(camp.people.len(), 3 * (i + 1));
                assert!(camp.people.values().all(|p| p.ancestry == ancestry));
            }
        }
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
