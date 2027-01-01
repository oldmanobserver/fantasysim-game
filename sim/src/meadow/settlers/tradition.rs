use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tradition {
    RiverFarm,
    StoneTerrace,
    ForestGarden,
    FishTrap,
    KitchenGarden,
    Dryland,
    Pastoral,
    Wetland,
}
impl Tradition {
    pub fn label(self) -> &'static str {
        match self {
            Self::RiverFarm => "River farm",
            Self::StoneTerrace => "Stone terrace",
            Self::ForestGarden => "Forest garden",
            Self::FishTrap => "Fish trap",
            Self::KitchenGarden => "Kitchen garden",
            Self::Dryland => "Dryland farming",
            Self::Pastoral => "Pasture and hunting",
            Self::Wetland => "Wetland gathering",
        }
    }
    pub(in crate::meadow) fn inherited(roots: u8, member: usize) -> Self {
        let index = (0..8)
            .filter(|bit| roots & (1 << bit) != 0)
            .nth(member % roots.count_ones() as usize)
            .unwrap();
        [
            Self::RiverFarm,
            Self::StoneTerrace,
            Self::ForestGarden,
            Self::FishTrap,
            Self::KitchenGarden,
            Self::Dryland,
            Self::Pastoral,
            Self::Wetland,
        ][index]
    }
    pub(super) fn food_order(self) -> [usize; 3] {
        match self {
            Self::RiverFarm | Self::FishTrap => [1, 0, 2],
            Self::ForestGarden | Self::Wetland => [0, 1, 2],
            Self::StoneTerrace | Self::KitchenGarden => [0, 2, 1],
            Self::Pastoral | Self::Dryland => [2, 0, 1],
        }
    }
    pub(super) fn garden(self, land: &crate::meadow::survey::Survey) -> u32 {
        let optimal = match self {
            Self::RiverFarm => land.water >= 35 && land.flood < 10,
            Self::StoneTerrace => land.stone >= 30,
            Self::ForestGarden => land.forest_years >= 15,
            Self::FishTrap => land.fish > 0,
            Self::KitchenGarden => land.soil >= 30,
            Self::Dryland => land.water < 30,
            Self::Pastoral => land.pasture >= 30,
            Self::Wetland => land.water >= 45,
        };
        if optimal {
            40
        } else {
            45
        }
    }
}
#[test]
fn inherited_traditions() {
    for roots in 1..=255u8 {
        let mut city = City::new_game(13, [1; 5]);
        let mut c = Camp::new(Scenario::Wilderness, &mut city, 4500, roots).unwrap();
        for _ in 0..48 {
            c.advance_hour(&city);
        }
        assert!(c
            .people
            .values()
            .all(|p| p.ancestry == roots && !p.tradition.label().is_empty()));
        assert_eq!(c.hungry, 0);
    }
}
