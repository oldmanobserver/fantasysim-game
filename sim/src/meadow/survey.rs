//! Local field estimates. Scores are relative abundance, never inventory.
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Survey {
    pub forage: u8,
    pub fish: u8,
    pub game: u8,
    pub timber: u8,
    pub water: u8,
    pub pasture: u8,
    pub soil: u8,
    pub stone: u8,
    pub clay: u8,
    pub flood: u8,
    pub slope: u8,
    pub minutes: u16,
    pub forest_years: u8,
}
fn grade(city: &City, id: Id) -> u8 {
    let phase = (city.landscape_seed() % 997) as f32 * 0.13;
    let shift = if city.region_independent() && city.district_number() != city.capital_number() {
        phase
    } else {
        0.
    };
    let elevation = |dx: f32, dz: f32| {
        let x = f32::from(id % SIDE) * 2. - SIDE as f32 + dx;
        let z = f32::from(id / SIDE) * 2. - SIDE as f32 + dz;
        let u = (x * 0.079 + z * 0.048 + shift).sin();
        let v = (z * 0.121 - x * 0.035 - shift).cos();
        let meadow = ((x.abs().max(z.abs()) - 8.) / 32.).clamp(0., 1.);
        let h = (1.48 + 1.1 * u + 0.98 * v + 0.31 * (x * 0.23 + z * 0.17).sin()).max(0.)
            * (0.29 + 0.71 * meadow);
        match city.world.landform {
            Landform::Vale => h,
            Landform::Ridges => (h * 0.42
                + 3.1 * (x * 0.106 + z * 0.038 + phase + v * 0.65).sin().powi(2))
            .min(3.95),
            Landform::Lowlands => 0.14 * h + 0.38 * (1. + (z * 0.05 + phase + u).sin()),
        }
    };
    let h = elevation(0., 0.);
    ((h - elevation(2., 0.)).hypot(h - elevation(0., 2.)) * 50.) as u8
}
pub fn scout(city: &City, camp: Id, site: Id, day: u32) -> Option<Survey> {
    if camp >= PLANE || site >= PLANE || river_tile(site) {
        return None;
    }
    let x = site % SIDE;
    let z = site / SIDE;
    let dist = (camp % SIDE).abs_diff(x) + (camp / SIDE).abs_diff(z);
    let bank = (0..SIDE)
        .filter(|n| river_tile(z * SIDE + n))
        .map(|n| n.abs_diff(x))
        .min()? as u8;
    let slope = grade(city, site);
    let (wet, rock) = match city.world.landform {
        Landform::Vale => (30, 20),
        Landform::Ridges => (5, 60),
        Landform::Lowlands => (55, 5),
    };
    let seed = city
        .landscape_seed()
        .wrapping_add(u32::from(site))
        .wrapping_mul(2654435761);
    let variety = (seed >> 28) as u8;
    let water = (wet + 45u8.saturating_sub(bank.saturating_mul(4))).saturating_sub(slope / 2);
    let (_, weather, growth) = seasons::climate(u64::from(day.max(1)), city.landscape_seed());
    let flood = (water + if weather == "Heavy rain" { 20 } else { 0 }).saturating_sub(50);
    let soil = (35 + water / 2 + variety).saturating_sub(slope + flood / 2);
    let forest_years =
        if city.world.strata.trees.contains(&site) || seed % 100 < u32::from(wet + 10) {
            5 + (seed % 75) as u8
        } else {
            0
        };
    let timber = if city.world.strata.protected.contains(&site) {
        0
    } else {
        forest_years
    };
    let forage = (u64::from(soil) * growth / 130) as u8;
    Some(Survey {
        water,
        fish: if bank <= 2 { forage / 2 + 10 } else { 0 },
        game: forage / 3 + forest_years / 2,
        timber,
        forest_years,
        forage,
        soil,
        pasture: soil.saturating_sub(forest_years / 2),
        stone: rock + slope / 2 + variety,
        clay: water / 2 + variety,
        flood,
        slope,
        minutes: (dist * (4 + u16::from(slope) / 5)).div_ceil(60),
    })
}
#[test]
fn survey_repeats_and_distinguishes_land_and_travel() {
    let mut c = City::new_game(17, [8; 5]);
    let site = tile(38, 48).unwrap();
    let s = scout(&c, site, site, 1).unwrap();
    assert_eq!(Some(s), scout(&c, site, site, 1));
    assert!(scout(&c, 0, site, 1).unwrap().minutes > s.minutes);
    c.world.landform = Landform::Ridges;
    let ridge = scout(&c, site, site, 1).unwrap();
    c.world.landform = Landform::Lowlands;
    let low = scout(&c, site, site, 1).unwrap();
    assert!(ridge.stone > low.stone && ridge.water < low.water);
    assert!(low.forage > scout(&c, site, site, 310).unwrap().forage);
    assert!(scout(&c, site, PLANE, 1).is_none());
}
