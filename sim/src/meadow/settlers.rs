//! Optional landing party. Founders reserve resident IDs before any permanent lots exist.
use super::{lives, City, Id, PLANE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod field;
mod home;
mod tradition;
pub use tradition::Tradition;
mod night;
mod village;
pub use village::Village;
mod rescue;
mod winter;
pub use field::Field;
pub use home::Homestead;
pub use night::Duty;
pub use winter::Winter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scenario {
    Wilderness,
    Homesteaders,
    Merchants,
    Religious,
    Refugees,
    Sponsored,
}

impl Scenario {
    pub const ALL: [Self; 5] = [
        Self::Wilderness,
        Self::Homesteaders,
        Self::Merchants,
        Self::Religious,
        Self::Refugees,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Wilderness => "Wilderness expedition",
            Self::Homesteaders => "Homesteaders",
            Self::Merchants => "Merchant expedition",
            Self::Religious => "Religious settlement",
            Self::Refugees => "Refugees",
            Self::Sponsored => "Sponsored colony",
        }
    }
    pub fn purpose(self) -> &'static str {
        match self {
            Self::Wilderness => "Scout food and safe shelter",
            Self::Homesteaders => "Save seed and feed the herd",
            Self::Merchants => "Find buyers or live on reserves",
            Self::Religious => "Share the full harvest",
            Self::Refugees => "Mend clothes and cover dependants",
            Self::Sponsored => "Establish an independent settlement",
        }
    }
    fn cargo(self) -> Result<Stores, String> {
        let mut s = Stores {
            food: 30,
            water: 12,
            fuel: 4,
            seed: 4,
            tools: 2,
            tents: 2,
            cloth: 3,
            ..Default::default()
        };
        match self {
            Self::Wilderness => {}
            Self::Refugees => {
                s.food = 12;
                s.tools = 1;
                s.tents = 1;
                s.seed = 1;
                s.cloth = 1;
            }
            Self::Religious => {
                s.food = 36;
                s.cloth = 6;
            }
            Self::Homesteaders => {
                s.food = 72;
                s.seed = 20;
                s.wagons = 1;
                s.horses = 2;
                s.fodder = 28;
                s.livestock = 4;
                s.timber = 12;
            }
            Self::Merchants => {
                s.food = 120;
                s.wagons = 2;
                s.horses = 2;
                s.fodder = 42;
                s.cloth = 60;
                s.tools = 10;
            }
            Self::Sponsored => {
                return Err("Dispatch people and cargo from a real settlement".into())
            }
        }
        Ok(s)
    }
}

// One food portion or bundle weighs 1 kg, water is in litres, fodder in
// 8 kg horse-days, tools 3 kg, tents 10 kg, timber 5 kg per carried piece.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stores {
    pub food: u32,
    pub water: u32,
    pub fuel: u32,
    pub seed: u32,
    pub tools: u32,
    pub tents: u32,
    pub horses: u32,
    pub livestock: u32,
    pub wagons: u32,
    pub fodder: u32,
    pub cloth: u32,
    pub timber: u32,
}
impl Stores {
    pub fn kg(self) -> u64 {
        let mut sum = 0;
        for (count, mass) in [
            (self.food, 1),
            (self.water, 1),
            (self.fuel, 1),
            (self.seed, 1),
            (self.tools, 3),
            (self.tents, 10),
            (self.fodder, 8),
            (self.cloth, 1),
            (self.timber, 5),
        ] {
            sum += u64::from(count) * mass;
        }
        sum
    }
    pub fn capacity(self, adults: usize) -> u64 {
        22 * adults as u64 + 500 * u64::from(self.wagons.min(self.horses))
    }
    fn values(&mut self) -> [&mut u32; 12] {
        [
            &mut self.food,
            &mut self.water,
            &mut self.fuel,
            &mut self.seed,
            &mut self.tools,
            &mut self.tents,
            &mut self.horses,
            &mut self.livestock,
            &mut self.wagons,
            &mut self.fodder,
            &mut self.cloth,
            &mut self.timber,
        ]
    }
    fn withdraw(&mut self, mut requested: Self) -> Result<(), String> {
        let mut remaining = *self;
        for (held, units) in remaining.values().into_iter().zip(requested.values()) {
            *held = held.checked_sub(*units).ok_or("Insufficient supplies")?;
        }
        *self = remaining;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skill {
    Foraging,
    Carpentry,
    Gardening,
    AnimalCare,
    Learning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settler {
    pub family: u64,
    pub name: String,
    pub ancestry: u8,
    pub age_days: u32,
    pub skill: Skill,
    pub tradition: Tradition,
    pub clothing: bool,
    pub duty: Duty,
    pub fatigue: u8,
    pub injured_until: u32,
}
impl Settler {
    pub fn adult(&self) -> bool {
        self.age_days >= lives::span(self.ancestry).grown
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub scenario: Scenario,
    pub site: Id,
    pub people: BTreeMap<u64, Settler>,
    /// Duty changes in camp hours since arrival, oldest to newest.
    #[serde(default)]
    pub history: BTreeMap<u64, Vec<(u32, Duty)>>,
    /// Shared founding property, separated by place of custody.
    pub stores: Stores,
    pub cargo: Stores,
    pub hours: u32,
    pub pitched: u32,
    pub cooked: u32,
    pub hungry: u32,
    pub dry: u32,
    pub tethered: bool,
    pub cared: bool,
    pub field: Field,
    pub home: Homestead,
    pub village: Village,
    pub winter: Winter,
}
impl Camp {
    pub(in crate::meadow) fn party(
        scenario: Scenario,
        site: Id,
        people: BTreeMap<u64, Settler>,
        cargo: Stores,
    ) -> Result<Self, String> {
        let adults = people.values().filter(|p| p.adult()).count();
        if site >= PLANE
            || super::river_tile(site)
            || adults == 0
            || cargo.wagons > cargo.horses
            || cargo.wagons as usize > adults
            || cargo.kg() > cargo.capacity(adults)
        {
            return Err("Check campsite, carriers, drivers and team capacity".into());
        }
        Ok(Self {
            scenario,
            site,
            people,
            history: BTreeMap::new(),
            cargo,
            stores: Stores::default(),
            hours: 0,
            pitched: 0,
            cooked: 0,
            hungry: 0,
            dry: 0,
            tethered: false,
            cared: false,
            field: Field::default(),
            home: Homestead::default(),
            village: Village::default(),
            winter: Winter::default(),
        })
    }
    pub fn new(
        scenario: Scenario,
        city: &mut City,
        site: Id,
        ancestry: u8,
    ) -> Result<Self, String> {
        Self::assemble(scenario, city, site, ancestry, 2, false)
    }
    pub fn assemble(
        scenario: Scenario,
        city: &mut City,
        site: Id,
        ancestry: u8,
        families: u8,
        pack_seed: bool,
    ) -> Result<Self, String> {
        if !(1..=3).contains(&families) {
            return Err("Choose one of the three family groups".into());
        }
        if ancestry == 0
            || !city.world.economy.residents.is_empty()
            || city.world.economy.next_id != 0
        {
            return Err("Choose a founding heritage and unoccupied map".into());
        }
        let grown = lives::span(ancestry).grown;
        let people = [
            "Mira", "Ren", "Pip", "Rowan", "Tess", "Vale", "Kit", "Nell", "Aspen",
        ]
        .into_iter()
        .take(usize::from(families) * 3)
        .enumerate()
        .map(|(i, first)| {
            let family = 1 + 3 * (i / 3) as u64;
            let skill = [
                Skill::Foraging,
                Skill::Carpentry,
                Skill::Learning,
                Skill::Gardening,
                Skill::AnimalCare,
                Skill::Learning,
                Skill::Gardening,
                Skill::Foraging,
                Skill::Learning,
            ][i];
            let age_days = if skill == Skill::Learning {
                grown / 3
            } else {
                grown + (5 + i as u32) * lives::YEAR
            };
            let name = format!("{} {}", first, ["Reed", "Birch", "Ash"][i / 3]);
            (
                i as u64 + 1,
                Settler {
                    family,
                    name,
                    ancestry,
                    age_days,
                    skill,
                    duty: Duty::Rest,
                    tradition: Tradition::inherited(ancestry, i),
                    fatigue: 0,
                    injured_until: 0,
                    clothing: scenario != Scenario::Refugees || i != 0,
                },
            )
        })
        .collect();
        let mut cargo = scenario.cargo()?;
        // A wagon train carries the same shared stock regardless of passengers.
        // Pack walkers carry each family's own share, rounded up by item.
        if cargo.wagons == 0 {
            for quantity in cargo.values() {
                *quantity = (*quantity * u32::from(families)).div_ceil(2);
            }
        }
        if pack_seed {
            // Exchange one day's rations for seed by weight before departure.
            let trade = 3 * u32::from(families);
            cargo.food = cargo
                .food
                .checked_sub(trade)
                .ok_or("Too little food to exchange")?;
            cargo.seed += trade;
        }
        let mut party = Self::party(scenario, site, people, cargo)?;
        party.winter.late_days = (city.day().saturating_sub(1) % 360) as u32;
        city.world.economy.next_id = *party.people.last_key_value().unwrap().0;
        Ok(party)
    }
    pub fn split(
        &mut self,
        household: u64,
        destination: Id,
        stock: Stores,
    ) -> Result<Camp, String> {
        let mut people = self.people.clone();
        people.retain(|_, p| p.family == household);
        if !self
            .people
            .values()
            .any(|p| p.family != household && p.adult())
        {
            return Err("An adult must remain".into());
        }
        let mut away = Self::party(Scenario::Sponsored, destination, people, stock)?;
        if self.village.loan.is_some() {
            return Err("Wait for the borrowed team to return".into());
        }
        self.stores.withdraw(stock)?;
        if let Some(grain) = self.village.grain.remove(&household) {
            away.village.grain.insert(household, grain);
        }
        self.people.retain(|_, p| p.family != household);
        self.history.retain(|id, _| !away.people.contains_key(id));
        Ok(away)
    }
    fn unload(&mut self) -> bool {
        if self.cargo == Stores::default() {
            return false;
        }
        let mut effort = 22;
        // A person can unload 22 kg per hour. Animals and wagons are led,
        // not lifted, and cost one unit of handling time each.
        for ((stored, packed), effort_per_item) in self
            .stores
            .values()
            .into_iter()
            .zip(self.cargo.values())
            .zip([1, 1, 1, 1, 3, 10, 1, 1, 1, 8, 1, 5])
        {
            let amount = (*packed).min(effort / effort_per_item);
            *packed -= amount;
            *stored += amount;
            effort -= amount * effort_per_item;
        }
        true
    }
    fn pitch(&mut self) -> bool {
        if self.stores.tents == 0 {
            return false;
        }
        self.stores.tents -= 1;
        self.pitched += 1;
        true
    }

    pub fn summary(&self) -> String {
        format!(
            "{} / {} people / {} kg packed / {} meals / {}",
            self.scenario.label(),
            self.people.len(),
            self.cargo.kg(),
            self.stores.food + self.cargo.food,
            self.scenario.purpose()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn camp(s: Scenario) -> (City, Camp) {
        let mut city = City::new_game(13, [1; 5]);
        let camp = Camp::new(s, &mut city, 4500, 1).unwrap();
        (city, camp)
    }
    #[test]
    fn party_sizes_and_seed_exchange_respect_baggage() {
        for start in Scenario::ALL {
            for n in 1..=3 {
                let mut city = City::new_game(46, [1; 5]);
                let standard =
                    Camp::assemble(start, &mut city.clone(), 4500, 255, n, false).unwrap();
                let packed = Camp::assemble(start, &mut city, 4500, 255, n, true).unwrap();
                assert_eq!(packed.cargo.kg(), standard.cargo.kg());
                assert_eq!(packed.food_days() + 1, standard.food_days());
                assert_eq!(packed.people.len(), n as usize * 3);
                assert!(packed.valid_in(&city.world));
                city.world.camp = Some(packed);
                city.restore(&city.encode().unwrap()).unwrap();
            }
        }
    }
    #[test]
    fn founders() {
        for s in Scenario::ALL {
            let (mut city, mut c) = camp(s);
            assert!(Camp::new(s, &mut city, 4500, 1).is_err());
            let stock = c.cargo;
            while c.unload() {}
            assert_eq!(c.stores, stock);
            assert!(!c.unload());
            while c.pitch() {}
            assert_eq!(c.pitched, stock.tents);
            assert_eq!(c.stores.tents, 0);
            let bytes = serde_json::to_vec(&c).unwrap();
            assert_eq!(c, serde_json::from_slice(&bytes).unwrap());
        }
    }
    #[test]
    fn colony_conserves() {
        let (_, mut c) = camp(Scenario::Homesteaders);
        while c.unload() {}
        let start = c.clone();
        assert!(c
            .split(
                1,
                81,
                Stores {
                    food: 999,
                    ..Default::default()
                }
            )
            .is_err());
        assert_eq!(start, c);
        let out = c
            .split(
                1,
                81,
                Stores {
                    food: 10,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(out.people.len() + c.people.len(), start.people.len());
        assert_eq!(out.cargo.food + c.stores.food, start.stores.food);
    }
}
impl Camp {
    /// Keep arithmetic headroom for a full day's harvest, weather losses and
    /// combined cargo. These archive checks never set household capacity.
    pub(in crate::meadow) fn valid(&self) -> bool {
        let mut cargo = self.cargo;
        let mut stock = self.stores;
        let safe = |q: u32| q <= u32::MAX / 128;
        let land = |id: Id| id < PLANE && !super::river_tile(id);
        let name =
            |n: &str| !n.trim().is_empty() && n.len() <= 256 && !n.chars().any(char::is_control);
        let counts = [
            self.pitched,
            self.cooked,
            self.dry,
            self.hungry,
            self.home.beams,
            self.home.offcuts,
            self.home.labour_hours,
            self.home.dried,
            self.home.harvest,
            self.field.spoiled,
            self.field.journeys,
            self.field.harvested,
            self.village.orders,
            self.village.wages,
            self.village.loans,
            self.winter.short_days,
            self.winter.rationed,
            self.winter.rescues,
            self.winter.animals_lost,
            self.winter.cold_nights,
        ];
        if self.field.routes.values().any(|path| {
            path.first() != Some(&self.site)
                || path.len() > 13
                || path.iter().any(|&i| !land(i))
                || path
                    .windows(2)
                    .any(|w| !super::adjacent(w[0]).any(|v| v == w[1]))
        }) {
            return false;
        }
        if self.field.surveyed.iter().any(|&id| !land(id))
            || !land(self.site)
            || !self.field.last.is_none_or(land)
            || self.hours > u32::MAX / 2
            || !counts.into_iter().all(safe)
            || self.home.infill.iter().copied().map(u64::from).sum::<u64>()
                > u64::from(self.home.beams)
            || self.home.planted > 6
            || self.home.racks > self.cabins() + 3
            || self.home.dry_loss >= 180
            || self.home.wear > 12
            || self.village.barn_beams > 8
            || self.winter.late_days >= 360
            || self.village.wages != self.village.orders
            || !cargo
                .values()
                .into_iter()
                .chain(stock.values())
                .all(|n| safe(*n))
            || !self.village.grain.values().all(|&n| safe(n))
            || self.home.memories.iter().any(|(id, m)| {
                !self.home.moved.contains_key(id)
                    || m.hours_in_camp > self.hours
                    || m.cold_nights > self.winter.cold_nights
            })
            || !self.home.moved.values().all(|n| name(n))
            || self.village.loan.is_some_and(|id| {
                !self.people.contains_key(&id) && !self.home.moved.contains_key(&id)
            })
        {
            return false;
        }
        if self.history.iter().any(|(id, entries)| {
            (!self.people.contains_key(id) && !self.home.moved.contains_key(id))
                || entries.len() > 3
                || entries.iter().any(|(at, _)| *at > self.hours)
                || entries.windows(2).any(|pair| pair[0].0 >= pair[1].0)
        }) {
            return false;
        }
        let mut prior = None;
        for (&id, p) in &self.people {
            if id == 0
                || id > u64::MAX / 16
                || p.ancestry == 0
                || !name(&p.name)
                || p.age_days > u32::MAX / 2
                || self.home.moved.contains_key(&id)
                || (id != p.family && prior != Some((id - 1, p.family)))
            {
                return false;
            }
            prior = Some((id, p.family));
        }
        true
    }
    pub(super) fn valid_in(&self, w: &super::World) -> bool {
        self.valid()
            && self
                .people
                .keys()
                .all(|id| *id <= w.economy.next_id && !w.economy.residents.contains_key(id))
            && self
                .home
                .moved
                .keys()
                .all(|id| *id > 0 && *id <= w.economy.next_id)
    }
}
#[test]
fn invalid_camps_do_not_replace_live_town() {
    let (mut city, camp) = tests::camp(Scenario::Wilderness);
    city.world.camp = Some(camp.clone());
    let good = city.encode().unwrap();
    city.restore(&good).unwrap();
    for damage in [
        (|c: &mut Camp| c.site = PLANE) as fn(&mut Camp),
        |c| c.stores.water = u32::MAX,
        |c| c.cargo.food = u32::MAX,
        |c| c.people.get_mut(&2).unwrap().family = 9,
        |c| c.hours = u32::MAX,
        |c| c.home.beams = u32::MAX,
        |c| c.people.get_mut(&1).unwrap().ancestry = 0,
    ] {
        let mut invalid = city.clone();
        damage(invalid.world.camp.as_mut().unwrap());
        assert!(city.restore(&invalid.encode().unwrap()).is_err());
        assert_eq!(city.encode().unwrap(), good);
    }
}
