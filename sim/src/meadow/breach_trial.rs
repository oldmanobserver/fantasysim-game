//! Headless replay and capture builders. No alternate player start.
use super::*;
use serde_json::{json, Value};
fn road(z: i32) -> Id {
    tile(48, z).unwrap()
}
pub fn breach_town(threats: bool) -> Result<City, String> {
    use DefenseAction::*;
    let mut c = castle_fixture();
    c.edit(road(53) - 1, road(57) - 1, Homes);
    for _ in 0..10 {
        c.step();
    }
    setup_expedition(&mut c)?;
    if threats {
        c.defense_action(0, Threats)?;
    }
    for (z, action) in [
        (52, Rally),
        (48, Shelter),
        (49, Depot),
        (52, Start),
        (52, Evacuate),
        (49, Supply),
    ] {
        c.defense_action(road(z), action)?;
    }
    Ok(c)
}
fn replay(threats: bool) -> Result<Value, String> {
    let mut c = breach_town(threats)?;
    for _ in 0..6 {
        c.step();
    }
    if c.party_state() != "Encounter" {
        return Err(format!("Missed encounter: {}", c.party_state()));
    }
    let mut off = City::new(c.world.seed, c.capacity);
    off.restore(&c.encode()?)?;
    for town in [&mut c, &mut off] {
        let wall = tile(41, 46).unwrap();
        town.castle_action(wall, wall, CastleAction::Wall)?;
        town.castle_action(wall, wall, CastleAction::Build)?;
    }
    for _ in 0..12 {
        for _ in 0..4 {
            c.step();
        }
        for _ in 0..4 {
            off.step();
        }
        if c.world != off.world {
            return Err("Offscreen command diverged".into());
        }
    }
    if !c.world.castle.parts[&tile(41, 46).unwrap()].built
        || c.world.defense.carriage.is_some()
        || !c.valid_defense()
        || !c.defense_success()
    {
        return Err(format!("Response incomplete {:?}", c.defense_info()));
    }
    Ok(
        json!({"threats":threats,"party":c.expedition_info(0),"response":c.defense_info(),"stone":c.castle_stone(),"end_tick":c.world.ticks}),
    )
}
pub fn breach_check() -> Result<Value, String> {
    let estates = estate_check()?;
    let castle = castle_check()?;
    let party = expedition_check()?;
    let drill = replay(false)?;
    let raid = replay(true)?;
    Ok(
        json!({"estates":estates,"castle":castle,"expedition":party,"drill":drill,"raid":raid,"replay":true,"peaceful":true}),
    )
}
#[test]
fn integrated_breach() {
    breach_check().unwrap();
}
#[test]
fn closing_a_gate_strands_the_column_until_reopened() {
    let mut c = breach_town(false).unwrap();
    let gate = road(50);
    c.castle_action(gate, gate, CastleAction::Toggle).unwrap();
    assert_eq!(c.network[gate as usize], SIZE);
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(c.world.defense.carriage, Some(road(49)));
    let save = c.encode().unwrap();
    c.restore(&save).unwrap();
    c.castle_action(gate, gate, CastleAction::Toggle).unwrap();
    for _ in 0..45 {
        c.step();
    }
    assert!(c.defense_success(), "{:?}", c.defense_info());
    c.defense_action(0, DefenseAction::Release).unwrap();
    assert!(!c.world.defense.active);
}
