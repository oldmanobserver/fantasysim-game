//! Foreign settlements occupy permanent addresses outside the player's deed.
//! Land and household sites are derived from the seed and saved civic decisions.
//! A camera visit cannot advance a shipment, spend money or unlock a site.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub east: bool,
    pub latitude: i16,
    pub population: u64,
    pub towns: u32,
    pub isolated: bool,
    pub works: bool,
    pub climate: u32,
}
impl Reach {
    pub fn capital(self) -> [f32; 2] {
        [
            if self.east { CAPITAL_X } else { -CAPITAL_X },
            f32::from(self.latitude),
        ]
    }
    pub fn village(self, index: u32) -> [f32; 2] {
        let [x, z] = self.capital();
        let row = index.div_ceil(2) as f32 * if index.is_multiple_of(2) { -12. } else { 12. };
        [x, z + row]
    }
    pub fn homes(self, index: u32) -> u32 {
        let n = self
            .population
            .saturating_sub(u64::from(index) * 50)
            .min(50);
        n.div_ceil(5) as u32
    }
}
impl City {
    pub fn reaches(&self) -> [Reach; 2] {
        let w = &self.world;
        std::array::from_fn(|i| {
            let s = &w.neighbors.states[i];
            let key = (w.seed ^ (i as u32 + 173))
                .wrapping_mul(0x9e3779b9)
                .rotate_left(13);
            let mut reach = Reach {
                east: i == 1,
                latitude: ((key % 13) as i16 - 6) * 4,
                climate: (key >> 12) % 3,
                population: if i == 0 && w.realms.founded.is_none() {
                    // Use the same pre-settlement census that Realms::day adopts.
                    w.realms
                        .eras
                        .last()
                        .map_or(64, |era| era.estimated_population)
                } else if i == 0 {
                    w.realms.haven_population
                } else {
                    w.neighbors.copper_population
                },
                towns: s.towns,
                isolated: s.isolated,
                works: s.works,
            };
            // Existing wards can predate council recognition and taxation.
            reach.towns = reach.towns.max(reach.population.div_ceil(50) as u32);
            if w.independent {
                reach.population = 0;
                reach.towns = 0;
                reach.works = false;
                reach.isolated = true;
            }
            reach
        })
    }
    pub fn partner_works(&mut self, index: usize) -> &'static str {
        if self.world.independent {
            return "Found a town on the region map";
        }
        let Some(partner) = self.world.neighbors.states.get(index) else {
            return "Unknown neighbor";
        };
        if self.world.realms.founded.is_none() {
            return "Wait for the first households.";
        }
        if partner.works {
            return "Joint works already built.";
        }
        if partner.isolated {
            return "Reopen trade and wait for council.";
        }
        if self.world.finance.arrears > 0 || self.world.finance.available() < 100 {
            return "Need 100 crowns and no arrears.";
        }
        self.checkpoint();
        self.finance_charge(100);
        self.world.neighbors.states[index].works = true;
        if index == 0 {
            "Haven mill. Aid pact earns Haven 4 more crowns weekly."
        } else {
            "Copperdeep forge. Road gate earns Copperdeep 4 more crowns weekly."
        }
    }
}

#[test]
fn stable_physical_realms_and_funded_joint_works() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 4 {
        c.step();
    }
    let first = c.reaches();
    assert!(
        (47..55).any(|seed| City::new(seed, c.capacity).reaches()[0].latitude != first[0].latitude)
    );
    let cash = c.world.finance.cash;
    let mut comparison = c.clone();
    c.partner_works(1);
    c.partner_works(1);
    assert_eq!(c.world.finance.cash, cash - 100);
    c.restore(&c.encode()?)?;
    for town in [&mut c, &mut comparison] {
        town.trade_action(a, TradeAction::Gate)?;
        while town.day() < 9 {
            town.step();
        }
    }
    let state = c.reaches()[1];
    assert!(state.works && state.towns > 1);
    assert_eq!(state.capital(), first[1].capital());
    assert_ne!(state.village(1), state.capital());
    assert_eq!(
        c.world.neighbors.states[1].reserves,
        comparison.world.neighbors.states[1].reserves + 4
    );
    Ok(())
}
