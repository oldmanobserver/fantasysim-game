//! The standard party matrix exercises all starting inventories. Sponsored groups
//! always come from a donor. The larger replay sweep is opt-in for balance review.
use super::super::{
    settlers::{Camp, Scenario},
    tile, City,
    Use::*,
};
const SEEDS: [u32; 10] = [46, 47, 48, 49, 50, 51, 52, 53, 54, 55];
#[test]
fn phase429_party_inventory_matrix() -> Result<(), String> {
    for scenario in Scenario::ALL {
        for (seed, ancestry) in SEEDS.into_iter().zip([1, 2, 4, 8, 16, 32, 64, 128, 7, 255]) {
            let mut city = City::new_game(seed, [36, 12, 16, 30, 24]);
            city.world.economy.all_peoples = true;
            let mut party = Camp::assemble(
                scenario,
                &mut city,
                tile(48, 43).unwrap(),
                ancestry,
                2,
                false,
            )?;
            let original = party.people.clone();
            assert_eq!(original.len(), 6);
            if scenario == Scenario::Homesteaders {
                let child = party.split(
                    original.values().next().unwrap().family,
                    tile(51, 43).unwrap(),
                    Default::default(),
                )?;
                assert_eq!(child.scenario, Scenario::Sponsored);
                assert!(child.people.keys().all(|id| !party.people.contains_key(id)));
                assert_eq!(party.people.len() + child.people.len(), 6);
            }
            city.world.camp = Some(party);
            city.begin_frontier(0)?;
            let before = city.register();
            let encoded = city.encode()?;
            city.restore(&encoded)?;
            assert_eq!(city.register(), before);
        }
    }
    Ok(())
}
