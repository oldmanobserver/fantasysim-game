use super::*;
use crate::meadow::{seasons::climate, survey::scout};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Homestead {
    /// Completed structural sections, including local infill.
    pub beams: u32,
    /// Local stone, earth and reeds used for walls, in section equivalents.
    #[serde(default)]
    pub infill: [u32; 3],
    #[serde(default)]
    pub tool_stones: u32,
    pub offcuts: u32,
    pub labour_hours: u32,
    pub fenced: bool,
    pub planted: u32,
    pub harvest_day: u32,
    #[serde(default)]
    pub garden_practice: Option<Tradition>,
    pub dried: u32,
    /// A rack keeps a fortnight's meals for a three-person cabin indoors.
    #[serde(default)]
    pub racks: u32,
    #[serde(default)]
    pub(super) dry_loss: u16,
    pub wear: u32,
    pub harvest: u32,
    pub moved: BTreeMap<u64, String>,
    #[serde(default)]
    pub memories: BTreeMap<u64, FoundingMemory>,
    /// Child, named teacher and hours of instruction during actual care shifts.
    #[serde(default)]
    pub instruction: BTreeMap<u64, (u64, u8)>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundingMemory {
    pub family: u64,
    pub skill: Skill,
    pub tradition: Tradition,
    pub hours_in_camp: u32,
    pub cold_nights: u32,
}
pub type FamilyMove = (Vec<(u64, Settler)>, u32);
impl Camp {
    pub fn cabins(&self) -> u32 {
        self.home.beams / 12
    }
    pub(super) fn rack_capacity(&self) -> u32 {
        self.home
            .racks
            .min(self.cabins() + 3 * u32::from(self.village.barn_beams >= 8))
            * 42
    }
    pub(super) fn build(&mut self, city: &City, day: u32, id: u64) -> Option<Duty> {
        if self.stores.food < 9 {
            return None;
        }
        let land = scout(city, self.site, self.site, day)?;
        if land.flood > 35 || land.slope > 50 {
            return None;
        }
        let racks = self.cabins() + 3 * u32::from(self.village.barn_beams >= 8);
        let room = self.rack_capacity().saturating_sub(self.home.dried);
        let h = &mut self.home;
        // A carpenter can lash a knapped stone to a windfall handle. Retain
        // the last roof timber if a shelter is already nearing completion.
        if self.stores.tools == 0
            && self.people[&id].skill == Skill::Carpentry
            && self.stores.timber > 0
            && self.stores.cloth > 0
            && h.beams % 12 < 8
            && land.stone >= 2
            && h.infill[0].saturating_add(h.tool_stones) < u32::from(land.stone) / 2
        {
            h.tool_stones += 1;
            self.stores.cloth -= 1;
            self.stores.timber -= 1;
            self.stores.tools += 1;
            h.labour_hours += 1;
            return Some(Duty::Repair);
        }
        if h.wear >= 12 && self.stores.timber > 0 {
            self.stores.timber -= 1;
            h.wear = 0;
            return Some(Duty::Repair);
        }
        // Keep timber for lintels and roofs. A local wall takes two hours
        // to gather and fit. Flooded ground rules out earthen walls.
        if h.beams < self.people.len().div_ceil(3) as u32 * 12 && h.beams % 12 < 8 {
            let preferred = match self.people[&id].tradition {
                Tradition::Dryland | Tradition::StoneTerrace => 0,
                Tradition::RiverFarm | Tradition::KitchenGarden | Tradition::Pastoral => 1,
                Tradition::Wetland | Tradition::FishTrap | Tradition::ForestGarden => 2,
            };
            let supply = [
                (u32::from(land.stone) / 2).saturating_sub(h.tool_stones),
                if land.flood == 0 {
                    u32::from(land.clay + land.soil) / 3
                } else {
                    0
                },
                if land.water >= 30 {
                    u32::from(land.forage) / 2
                } else {
                    0
                },
            ];
            let material = [preferred, 0, 1, 2]
                .into_iter()
                .find(|&m| (m == preferred || self.stores.timber == 0) && h.infill[m] < supply[m]);
            if let Some(index) = material {
                h.labour_hours += 1;
                if h.labour_hours.is_multiple_of(2) {
                    h.infill[index] += 1;
                    h.beams += 1;
                }
                return Some(Duty::Build);
            }
        }
        if self.stores.timber > 0 && h.beams < self.people.len().div_ceil(3) as u32 * 12 {
            h.labour_hours += 1;
            let rate = if self.people[&id].skill == Skill::Carpentry && self.stores.tools > 0 {
                1
            } else {
                2
            };
            if h.labour_hours.is_multiple_of(rate) {
                self.stores.timber -= 1;
                h.wear += 1;
                if h.wear == 6 {
                    h.offcuts += 1;
                    self.stores.fuel += 1;
                } else {
                    h.beams += 1;
                }
            }
            return Some(Duty::Build);
        }
        if !h.fenced && self.stores.timber >= 4 {
            self.stores.timber -= 4;
            h.fenced = true;
            return Some(Duty::Fence);
        }
        if h.fenced && h.planted == 0 && self.stores.seed > 0 && day % 360 < 210 && land.soil > 0 {
            h.planted = self.stores.seed.saturating_sub(1).clamp(1, 6);
            let method = self.people[&id].tradition;
            let duration = method.garden(&land, &mut self.stores, self.people.len() as u32 * 3);
            h.garden_practice = (duration < 45).then_some(method);
            h.harvest_day = day + duration;
            self.stores.seed -= h.planted;
            return Some(Duty::Sow);
        }
        if h.planted > 0 && h.harvest_day <= day {
            let factor = climate(day.into(), city.landscape_seed()).2 as u32;
            let crop = h.planted * u32::from(land.soil) * factor / 500;
            let seed = crop.min(h.planted);
            self.stores.seed += seed;

            h.harvest += crop;
            h.planted = 0;
            self.crop_shares(crop - seed);
            return Some(Duty::Reap);
        }
        if self.stores.food > 30 && self.stores.fuel > 1 {
            if room == 0 {
                if h.racks >= racks || self.stores.timber < 2 || self.stores.tools == 0 {
                    return None;
                }
                self.stores.timber -= 2;
                h.racks += 1;
                h.labour_hours += 1;
                return Some(Duty::Build);
            }
            let batch = room.min(5);
            self.stores.food -= batch;
            self.stores.fuel -= 1;
            h.dried += batch;
            return Some(Duty::Dry);
        }
        None
    }
    pub fn move_in(&mut self, capacity: u32, rule: crate::meadow::ZoneRule) -> Option<FamilyMove> {
        self.move_reserved(capacity, rule, None)
    }
    pub(in crate::meadow) fn move_reserved(
        &mut self,
        capacity: u32,
        rule: crate::meadow::ZoneRule,
        reserved: Option<u64>,
    ) -> Option<FamilyMove> {
        let family = reserved.unwrap_or(self.people.values().next()?.family);
        if !self.people.values().any(|p| p.family == family) {
            return None;
        }
        let ids: Vec<_> = self
            .people
            .iter()
            .filter_map(|(&id, p)| (p.family == family).then_some(id))
            .collect();
        if self.village.loan.is_some()
            || (ids.len() == self.people.len() && self.cargo != Stores::default())
        {
            return None;
        }
        if ids.len() > capacity as usize
            || ids
                .iter()
                .any(|id| !rule.eligible(self.people[id].ancestry))
        {
            return None;
        }
        let provisions = self.stores.food.min(ids.len() as u32);
        self.stores.food -= provisions;
        let provisions = provisions + self.village.grain.remove(&family).unwrap_or_default();
        let moved = ids
            .into_iter()
            .map(|id| {
                let p = self.people.remove(&id).unwrap();
                self.home.memories.insert(
                    id,
                    FoundingMemory {
                        family: p.family,
                        skill: p.skill,
                        tradition: p.tradition,
                        hours_in_camp: self.hours,
                        cold_nights: self.winter.cold_nights,
                    },
                );
                self.home.moved.insert(id, p.name.clone());
                (id, p)
            })
            .collect();
        Some((moved, provisions))
    }
}
#[test]
fn stone_walls_need_labour_and_timber_for_a_roof() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.food = 10;
    c.people.get_mut(&1).unwrap().tradition = Tradition::StoneTerrace;
    for _ in 0..16 {
        assert_eq!(c.build(&city, 1, 1), Some(Duty::Build));
    }
    assert_eq!(c.home.infill, [8, 0, 0]);
    assert_eq!(c.build(&city, 1, 1), None);
    assert_eq!(c.cabins(), 0);
    let mut c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    c.stores.timber = 4;
    for _ in 0..8 {
        assert_eq!(c.build(&city, 1, 1), Some(Duty::Build));
    }
    assert_eq!(c.cabins(), 1);
    assert_eq!(c.stores.timber, 0);
}
#[test]
fn shelter_and_migration() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    for _ in 0..(55 * 24) {
        c.advance_hour(&city);
    }
    assert_eq!(c.cabins(), 2);
    assert!(c.home.labour_hours >= 24 && c.home.harvest > 0 && c.stores.seed > 0);
    let eligible = city.zone_rule(4500);
    let wages = c.village.grain.get(&1).copied().unwrap_or_default();
    let (family, meals) = c.move_in(4, eligible).unwrap();
    assert_eq!(family.len(), 3);
    assert_eq!(meals, 3 + wages);
    assert!(!c.village.grain.contains_key(&1));
    assert_eq!(c.people.len(), 3);
    assert_eq!(c.home.moved.len(), 3);
}
#[test]
fn migration_keeps_identity() {
    use crate::meadow::{tile, Use};
    let (mut city, c) = tests::camp(Scenario::Wilderness);
    let name = c.people[&1].name.clone();
    city.world.camp = Some(c);
    city.edit(tile(8, 48).unwrap(), tile(87, 48).unwrap(), Use::Road);
    city.edit(tile(25, 49).unwrap(), tile(39, 51).unwrap(), Use::Homes);
    for _ in 0..600 {
        city.step();
        if city.world.economy.residents.contains_key(&1) {
            break;
        }
    }
    assert_eq!(city.resident_name(1), name);
    let before = city.founding_story(1).unwrap();
    assert!(before.iter().any(|line| line.contains("Wilderness")));
    let mut other = City::new(city.world.seed, city.capacity);
    other.restore(&city.encode().unwrap()).unwrap();
    assert_eq!(other.founding_story(1), Some(before));
    assert!(!city.world.camp.as_ref().unwrap().people.contains_key(&1));
    assert!(!city.working_age(3));
    let data = city.encode().unwrap();
    city.restore(&data).unwrap();
    assert_eq!(city.resident_name(1), name);
    let before = city.founding_story(1).unwrap();
    assert!(before.iter().any(|line| line.contains("Wilderness")));
    let mut other = City::new(city.world.seed, city.capacity);
    other.restore(&city.encode().unwrap()).unwrap();
    assert_eq!(other.founding_story(1), Some(before));
}
#[test]
fn last_family_unloads_first() {
    let (city, mut c) = tests::camp(Scenario::Homesteaders);
    let rule = city.zone_rule(c.site);
    assert!(c.move_in(4, rule).is_some());
    assert!(c.move_in(4, rule).is_none());
    while c.unload() {}
    assert!(c.move_in(4, rule).is_some());
    assert_eq!(c.stores.horses, 2);
}

#[test]
fn hand_tool_recovery_needs_lashing_stone_handle_and_work() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.stores.food = 12;
    c.stores.timber = 1;
    c.build(&city, 1, 2);
    assert_eq!(c.stores.tools, 0);
    c.stores.timber = 1;
    c.stores.cloth = 1;
    let hours = c.home.labour_hours;
    let mut restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert_eq!(restored.build(&city, 1, 2), Some(Duty::Repair));
    assert_eq!(
        (
            restored.stores.timber,
            restored.stores.cloth,
            restored.stores.tools
        ),
        (0, 0, 1)
    );
    assert_eq!(restored.home.labour_hours, hours + 1);
    assert_ne!(restored.build(&city, 1, 2), Some(Duty::Repair));
}

#[test]
fn racks_require_real_timber_and_keep_loss_fraction_through_reload() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    c.home.beams = 24;
    c.home.fenced = true;
    c.stores.seed = 0;
    c.stores.food = 60;
    c.stores.timber = 2;
    c.stores.tools = 1;
    c.stores.fuel = 14;
    assert_eq!(c.build(&city, 1, 1), Some(Duty::Build));
    assert_eq!((c.home.racks, c.stores.timber), (1, 0));
    c.stores.food = 100;
    for _ in 0..9 {
        assert_eq!(c.build(&city, 1, 1), Some(Duty::Dry));
    }
    assert_eq!((c.home.dried, c.stores.food, c.stores.fuel), (42, 58, 5));
    assert_eq!(c.build(&city, 1, 1), None);
    c.stores.food = 0;
    c.hours = 48;
    c.age_stores();
    let mut c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    for _ in 0..4 {
        c.age_stores();
    }
    assert_eq!((c.home.dried, c.field.spoiled), (41, 1));
    c.home.racks = 0;
    c.age_stores();
    assert_eq!((c.home.dried, c.field.spoiled), (40, 2));
}
