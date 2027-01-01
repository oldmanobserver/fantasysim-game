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
    pub(super) fn garden(
        self,
        land: &crate::meadow::survey::Survey,
        stock: &mut Stores,
        water_reserve: u32,
    ) -> u32 {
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
        if !optimal {
            return 45;
        }
        // Only use surplus beyond the drinking reserve. Otherwise hand sow a plain plot.
        let (water, timber, fodder, tools) = match self {
            Self::RiverFarm => (4, 0, 0, false),    // flooded furrows
            Self::StoneTerrace => (0, 0, 0, true),  // hand tools to place the retaining stones
            Self::ForestGarden => (0, 1, 0, false), // vine supports
            Self::FishTrap => (0, 1, 0, true),      // small drainage channels
            Self::KitchenGarden => (2, 0, 0, false),
            Self::Dryland => (0, 0, 1, false),  // straw mulch
            Self::Pastoral => (0, 2, 0, false), // stock barriers
            Self::Wetland => (0, 2, 0, true),   // raised beds
        };
        if stock.water.saturating_sub(water_reserve) < water
            || stock.timber < timber
            || stock
                .fodder
                .saturating_sub(stock.horses.saturating_add(stock.livestock))
                < fodder
            || (tools && stock.tools == 0)
        {
            return 45;
        }
        stock.water -= water;
        stock.timber -= timber;
        stock.fodder -= fodder;
        40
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

impl Camp {
    pub(super) fn teach_children(&mut self, teacher: u64) {
        let adult = &self.people[&teacher];
        let practice = adult.tradition;
        if !adult.adult() || adult.injured_until > self.hours {
            return;
        }
        for (&who, child) in &mut self.people {
            if child.adult() || child.injured_until > self.hours {
                continue;
            }
            let education = self.home.instruction.entry(who).or_insert((teacher, 0));
            if education.0 != teacher {
                *education = (teacher, 0);
            }
            education.1 = education.1.saturating_add(1).min(3);
            if education.1 == 3 {
                child.tradition = practice;
            }
        }
    }
}
#[test]
fn caregiver_teaches_practice_without_changing_ancestry() {
    let (_, base) = tests::camp(Scenario::Wilderness);
    for practice in [Tradition::Dryland, Tradition::FishTrap] {
        let mut c = base.clone();
        let teacher = *c.people.iter().find(|(_, p)| p.adult()).unwrap().0;
        let who = *c.people.iter().find(|(_, p)| !p.adult()).unwrap().0;
        c.people.get_mut(&teacher).unwrap().tradition = practice;
        for _ in 0..2 {
            c.teach_children(teacher);
        }
        assert_eq!(c.people[&who].tradition, base.people[&who].tradition);
        let mut c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        c.teach_children(teacher);
        assert_eq!(c.people[&who].tradition, practice);
        assert_eq!(c.people[&who].ancestry, base.people[&who].ancestry);
        assert_eq!(c.people[&who].skill, base.people[&who].skill);
        assert_eq!(c.people[&who].age_days, base.people[&who].age_days);
    }
}

#[test]
fn all_practices_fall_back_without_materials() {
    let (city, c) = tests::camp(Scenario::Wilderness);
    let mut land = crate::meadow::survey::scout(&city, c.site, c.site, 1).unwrap();
    land.flood = 0;
    land.stone = 55;
    land.forest_years = 20;
    land.pasture = 55;
    land.soil = 48;
    land.fish = 5;
    for bit in 0..8 {
        let method = Tradition::inherited(1 << bit, 0);
        land.water = if method == Tradition::Dryland { 10 } else { 50 };
        let mut stock = Stores {
            water: 18,
            ..Default::default()
        };
        assert_eq!(method.garden(&land, &mut stock, 18), 45);
        assert_eq!(stock.water, 18);
        stock.water = 22;
        stock.timber = 2;
        stock.tools = 1;
        stock.fodder = 2;
        assert_eq!(method.garden(&land, &mut stock, 18), 40);
        assert!(stock.water >= 18);
    }
}
