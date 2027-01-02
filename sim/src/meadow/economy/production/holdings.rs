//! Farm planting, grazing, livestock and preserved food.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holding {
    pub fields: u16,
    pub garden: u16,
    pub barn: u16,
    pub pasture: u16,
    pub orchard: u16,
    pub paths: u16,
}
impl Holding {
    pub(super) fn new(area: u16, pasture: u16) -> Self {
        let paths = u16::from(area >= 4);
        let barn = u16::from(area >= 6);
        let garden = u16::from(area >= 8);
        let orchard = u16::from(area >= 12);
        let grow = area - (paths + barn + garden + orchard);
        let pasture = pasture.min(grow);
        Self {
            fields: grow - pasture,
            garden,
            barn,
            pasture,
            orchard,
            paths,
        }
    }
    pub(super) fn expand(&mut self, area: u16) {
        let used = self.fields + self.garden + self.barn + self.orchard + self.paths + self.pasture;
        if area > used {
            *self = Self::new(area, self.pasture);
        }
    }
    pub fn graze(&mut self, tiles: u16) -> bool {
        let usable = self.pasture + self.fields;
        if tiles > usable {
            return false;
        }
        self.fields = usable - tiles;
        self.pasture = tiles;
        true
    }
}
impl Production {
    pub(in crate::meadow::economy) fn crop_share(&self, site: Id, rate: u64) -> u64 {
        let Some(f) = self.farms.get(&site) else {
            return rate;
        };
        let food = u64::from(f.fields + f.garden + f.orchard);
        rate * food / (food + u64::from(f.pasture)).max(1)
    }
}
#[test]
fn pasture_competes_with_fields() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 0));
    assert_eq!(p.crop_share(2, 140), 140);
    assert!(p.farms.get_mut(&2).unwrap().graze(7));
    assert_eq!(p.crop_share(2, 140), 70);
    assert!(!p.farms.get_mut(&2).unwrap().graze(20));
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soil {
    #[serde(default)]
    pub year: u64,
    #[serde(default)]
    pub fallow: u16,
    pub planted: u16,
    pub fertility: u16,
    pub water: u16,
    #[serde(default)]
    pub irrigation: u16,
    pub harvested: u16,
}
impl Production {
    // Leaseholders adjust each spring without tearing up standing crops.
    // A reserve grazing tile permits breeding when a stall is available.
    pub(super) fn tenant_rotation(&mut self, site: Id) {
        let Some(f) = self.farms.get_mut(&site) else {
            return;
        };
        let herd = self.herds.get(&site).map_or(0, Vec::len) as u16;
        let planted = self.soil.get(&site).map_or(0, |s| s.planted);
        let available = (f.fields + f.pasture).saturating_sub(planted.max(1));
        let target = (herd + u16::from(herd >= 2)).min(f.barn * 8).min(available);
        if target >= herd {
            f.graze(target);
        }
    }
    pub(super) fn tend(&mut self, site: Id, day: u64, workers: u16, weather: &str) {
        let date = (day - 1) % seasons::YEAR;
        let f = &self.farms[&site];
        let fields = f.fields;
        let grazing = f.pasture;
        if date < 270
            && grazing > 0
            && weather != "Drought"
            && self.available(site, Hay) < u32::from(grazing) * 100
        {
            let cut = grazing.min(workers * 8);
            let surplus = if day.is_multiple_of(2) { cut } else { 0 };
            self.deposit(site, Hay, cut + surplus, day);
        }
        let mut soil = self.soil.remove(&site).unwrap_or_default();
        let year = (day - 1) / seasons::YEAR;
        if soil.year != year {
            soil.fertility = soil
                .fertility
                .saturating_add(soil.fallow.saturating_mul(3))
                .min(100);
            soil.harvested = 0;
            soil.planted = 0;
            soil.water = 0;
            soil.irrigation = 0;
            soil.year = year;
        }
        if soil.planted == 0 && date < 90 {
            soil.fallow = if soil.fertility < 35 { fields / 3 } else { 0 };
        }
        let fields = fields.saturating_sub(soil.fallow);
        // Converted plots cannot continue producing a standing crop.
        soil.planted = soil.planted.min(fields);
        if date < 90 && soil.planted < fields {
            let n = workers
                .min(fields - soil.planted)
                .min(self.available(site, Seed) as u16);
            if n > 0 && self.use_units(site, Seed, n) {
                soil.planted += n;
            }
        }
        if date < 180 && soil.planted > 0 {
            // Irrigate four plots per water unit and worker. In a
            // drought, partial coverage contributes proportional moisture.
            if weather != "Drought" {
                soil.water = soil.water.saturating_add(1);
            } else {
                let covered = soil
                    .planted
                    .div_ceil(4)
                    .min(workers)
                    .min(self.available(site, Water).min(u32::from(u16::MAX)) as u16);
                if covered > 0 && self.use_units(site, Water, covered) {
                    let weighted = (covered * 4).min(soil.planted);
                    let progress = u32::from(soil.irrigation) + u32::from(weighted);
                    soil.water = soil
                        .water
                        .saturating_add((progress / u32::from(soil.planted)) as u16);
                    soil.irrigation = (progress % u32::from(soil.planted)) as u16;
                }
            }
            if self.use_units(site, Manure, 1) {
                soil.fertility = (soil.fertility + 1).min(100);
            }
        }
        if (180..270).contains(&date) && soil.planted > 0 {
            let n = workers.min(soil.planted);
            soil.planted -= n;
            let yield_n =
                (u32::from(n) * u32::from(soil.fertility / 20 + 1) * u32::from(soil.water.min(90))
                    / 90) as u16;
            if yield_n > 0 {
                self.deposit(site, Grain, yield_n, day);
                soil.harvested += yield_n;
                soil.fertility = soil.fertility.saturating_sub(n);
            }
        }
        if date >= 270 {
            soil.planted = 0;
            soil.water = 0;
        }

        if self.available(site, Seed) < u32::from(fields) && self.use_units(site, Grain, 1) {
            self.deposit(site, Seed, 1, day);
        }
        self.soil.insert(site, soil);
    }
}
#[test]
fn seed_and_irrigation_limit_crop() {
    for (seed, weather, success) in [
        (1, "Showers", true),
        (0, "Showers", false),
        (1, "Drought", false),
    ] {
        let mut p = Production::default();
        p.farms.insert(4, Holding::new(2, 0));
        if seed > 0 {
            p.deposit(4, Seed, seed, 1);
        }
        for d in 1..=200 {
            p.tend(4, d, 1, weather);
        }
        assert_eq!(p.soil[&4].harvested > 0, success);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    Cattle,
    Sheep,
    Fowl,
    Horse,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animal {
    pub serial: u64,
    pub species: Species,
    pub origin: Id,
    pub age: u32,
    pub health: u8,
    pub female: bool,
    pub training: u16,
    pub nursing: u16,
}
impl Species {
    pub fn maturity_days(self) -> u32 {
        match self {
            Self::Fowl => 150,
            Self::Sheep => 360,
            Self::Cattle | Self::Horse => 720,
        }
    }
}
impl Animal {
    pub(super) fn new(species: Species, origin: Id, age: u32, female: bool) -> Self {
        Self {
            serial: 0,
            species,
            origin,
            age,
            health: 100,
            female,
            training: 0,
            nursing: 0,
        }
    }
}
impl Production {
    fn tag(&mut self) -> u64 {
        self.tags += 1;
        (u64::from(self.region) << 48) | self.tags
    }
    pub fn space(&self, site: Id) -> usize {
        self.farms.get(&site).map_or(0, |f| {
            usize::from(
                f.pasture
                    .saturating_add(
                        f.fields
                            .saturating_sub(self.soil.get(&site).map_or(1, |s| s.planted.max(1))),
                    )
                    .min(8u16.saturating_mul(f.barn)),
            )
        })
    }
    pub fn receive_animal(&mut self, farm: Id, mut animal: Animal) -> Result<(), Animal> {
        if self.herds.get(&farm).map_or(0, Vec::len) >= self.space(farm) {
            return Err(animal);
        }
        if animal.serial == 0 {
            animal.serial = self.tag();
        } else if self
            .herds
            .values()
            .flatten()
            .any(|a| a.serial == animal.serial)
        {
            return Err(animal);
        }
        // A newly imported animal can convert uncommitted field area into grazing.
        let herd = self.herds.entry(farm).or_default();
        let f = self
            .farms
            .get_mut(&farm)
            .expect("space requires existing farm");
        if usize::from(f.pasture) <= herd.len() {
            f.graze((herd.len() + 1) as u16);
            if let Some(soil) = self.soil.get_mut(&farm) {
                soil.planted = soil.planted.min(f.fields);
            }
        }
        herd.push(animal);
        Ok(())
    }
    pub fn butcher(&mut self, farm: Id, index: usize, day: u64) -> bool {
        if self
            .herds
            .get(&farm)
            .and_then(|v| v.get(index))
            .is_some_and(|a| self.hired(a.serial))
        {
            return false;
        }
        let Some(a) = self.herds.get_mut(&farm).filter(|v| v.len() > index) else {
            return false;
        };
        let small = a.remove(index).species == Species::Fowl;
        self.deposit(farm, Meat, if small { 1 } else { 6 }, day);
        if !small {
            self.deposit(farm, Hide, 1, day);
            self.deposit(farm, Tallow, 1, day);
        }
        true
    }
    pub(super) fn husbandry(&mut self, site: Id, day: u64, water: bool, workers: u16) {
        let capacity = self
            .farms
            .get(&site)
            .map_or(0, |f| usize::from(f.pasture))
            .min(self.space(site));
        let Some(mut herd) = self.herds.remove(&site) else {
            return;
        };
        let mut handlers = workers;
        let mut births = vec![];
        // Both parents must actually receive today's care. Count available
        // rations before walking the herd so ordering cannot invent a fed sire.
        let care = if water {
            (usize::from(workers) * 8).min(self.available(site, Hay) as usize)
        } else {
            0
        };
        let sires: Vec<_> = herd
            .iter()
            .take(care)
            .filter(|a| !self.hired(a.serial))
            .filter(|a| !a.female && a.age >= a.species.maturity_days() && a.health > 80)
            .map(|a| a.species)
            .collect();
        let count = herd.len();
        for (i, a) in herd.iter_mut().enumerate() {
            a.age = a.age.saturating_add(1);
            if i >= care || !self.use_units(site, Hay, 1) {
                // A missed care day costs a conditioning session before resale.
                if a.species == Species::Horse {
                    a.training = a.training.saturating_sub(1);
                }
                a.health = a.health.saturating_sub(4);
                continue;
            }
            a.health = a.health.saturating_add(1).min(100);
            if day.is_multiple_of(7) && self.available(site, Manure) < 12 {
                self.deposit(site, Manure, 1, day);
            }
            if handlers > 0
                && a.species == Species::Horse
                && a.age >= 660
                && a.health >= 85
                && a.nursing == 0
                && !self.hired(a.serial)
                && a.training < 60
            {
                handlers -= 1;
                let steps = if a.temperament() == "Eager" {
                    2
                } else if a.temperament() == "Wary" && day.is_multiple_of(3) {
                    0
                } else {
                    1
                };
                a.training = (a.training + steps).min(60);
            }
            if a.age < a.species.maturity_days() || a.health < 70 {
                continue;
            }
            a.nursing = a.nursing.saturating_sub(1);
            if day % 360 == 40
                && a.female
                && !self.hired(a.serial)
                && sires.contains(&a.species)
                && count + births.len() < capacity
            {
                if a.species != Species::Fowl {
                    a.nursing = 120;
                }
                births.push(Animal::new(
                    a.species,
                    site,
                    0,
                    (day + u64::from(site) + i as u64).is_multiple_of(2),
                ));
            }
            let output = match a.species {
                Species::Cattle if a.nursing > 0 => Some(Milk),
                Species::Fowl if a.female => Some(Eggs),
                Species::Sheep if day % 180 == 60 => Some(Wool),
                _ => None,
            };
            if let Some(g) = output {
                if self.available(site, g) < 12 {
                    self.deposit(site, g, 1, day);
                }
            }
        }
        herd.retain(|a| {
            if a.health == 0 {
                self.deaths += 1;
                false
            } else {
                true
            }
        });
        for a in &mut births {
            a.serial = self.tag();
        }
        herd.extend(births);
        self.herds.insert(site, herd);
    }
}
#[test]
fn cow_cannot_be_both_meat_and_milk() {
    let mut p = Production::default();
    p.farms.insert(3, Holding::new(16, 6));
    for female in [true, false] {
        p.receive_animal(3, Animal::new(Species::Cattle, 3, 720, female))
            .unwrap();
    }
    p.deposit(3, Hay, 6, 1);
    p.husbandry(3, 40, true, 1);
    assert_eq!(p.herds[&3].len(), 3);
    assert_eq!(p.available(3, Milk), 1);
    assert!(p.butcher(3, 0, 41));
    p.husbandry(3, 41, true, 1);
    assert_eq!(p.available(3, Milk), 1);
    assert_eq!(p.available(3, Meat), 6);
}

impl Animal {
    /// Temperament follows the birth tag across sales and district moves.
    pub fn temperament(&self) -> &'static str {
        match self.serial % 5 {
            0 => "Wary",
            4 => "Eager",
            _ => "Steady",
        }
    }
    pub fn ready(&self) -> bool {
        self.species == Species::Horse
            && self.training >= 60
            && self.health >= 85
            && self.age >= 720
            && self.nursing == 0
    }
}
impl Production {
    pub fn spare_horses(&self, farm: Id) -> usize {
        self.herds
            .get(&farm)
            .into_iter()
            .flatten()
            .filter(|a| a.ready() && !self.hired(a.serial))
            .count()
    }
    pub fn take_horse(&mut self, farm: Id) -> Option<Animal> {
        let i = self
            .herds
            .get(&farm)?
            .iter()
            .position(|a| a.ready() && !self.hired(a.serial))?;
        let herd = self.herds.get_mut(&farm)?;
        Some(herd.remove(i))
    }
}
#[test]
fn transfer_removes_a_real_horse() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 6));
    p.receive_animal(2, Animal::new(Species::Horse, 2, 700, true))
        .unwrap();
    p.deposit(2, Hay, 60, 1);
    p.husbandry(2, 1, false, 1);
    assert_eq!(p.herds[&2][0].training, 0);
    for day in 2..=61 {
        p.husbandry(2, day, true, 1);
    }
    assert_eq!(p.herds[&2][0].training, 60);
    p.herds.get_mut(&2).unwrap()[0].age = 719;
    assert_eq!(p.spare_horses(2), 0);
    p.herds.get_mut(&2).unwrap()[0].age = 750;
    let horse = p.take_horse(2).unwrap();
    assert!(p.take_horse(2).is_none());
    let horse = p.receive_animal(5, horse).unwrap_err();
    assert_eq!(horse.origin, 2);
    p.receive_animal(2, horse).unwrap();
    p.herds.get_mut(&2).unwrap()[0].nursing = 5;
    assert_eq!(p.spare_horses(2), 0);
}

impl Production {
    pub(super) fn preserve(&mut self, site: Id, day: u64, rain: bool) {
        if self.available(site, Dried) < 32 {
            // During rain the drying racks cannot be used. A smoker needs fuel.
            const RACK: &[&[(Good, u16)]] =
                &[&[(Fish, 1)], &[(Meat, 1)], &[(Game, 1)], &[(Fruit, 1)]];
            const SMOKE: &[&[(Good, u16)]] = &[
                &[(Fish, 1), (Charcoal, 1)],
                &[(Meat, 1), (Charcoal, 1)],
                &[(Game, 1), (Charcoal, 1)],
            ];
            let choices = if rain { SMOKE } else { RACK };
            for inputs in choices {
                if self.make(site, day, (Dried, inputs)) {
                    break;
                }
            }
        }
        if self.available(site, Cheese) < 8 {
            self.make(site, day, (Cheese, &[(Milk, 2)]));
        }
    }
    pub fn feed_days(&self, site: Id) -> Option<u32> {
        self.available(site, Hay)
            .checked_div(self.herds.get(&site)?.len() as u32)
    }
    pub(super) fn share(&mut self, site: Id, home: Id, need: u32, e: &mut Economy) {
        let Some(n) = e.stock.get_mut(&home).filter(|n| **n < need) else {
            return;
        };
        for g in [Eggs, Bread, Cheese, Dried, Grain, Seed] {
            let n_food = self
                .available(site, g)
                .min(need - *n)
                .min(u32::from(u16::MAX));
            if n_food > 0 && self.use_units(site, g, n_food as u16) {
                *n += n_food;
                self.shared_meals += u64::from(n_food);
                if *n == need {
                    break;
                }
            }
        }
    }
}
#[test]
fn emergency_meals_debit_stock() {
    let mut p = Production::default();
    let mut e = Economy::default();
    e.stock.insert(2, 0);
    p.deposit(2, Game, 1, 1);
    p.preserve(2, 1, false);
    p.share(2, 2, 1, &mut e);
    p.share(2, 2, 1, &mut e);
    assert_eq!(e.stock[&2], 1);
    assert_eq!(p.available(2, Game) + p.available(2, Dried), 0);
    e.production = p;
    assert_eq!(e.produced, 0);
    assert!(e.conserved());
}

#[test]
fn market_farm_converts_field_only_on_arrival() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 0));
    assert!(p.space(2) > 0);
    assert_eq!(p.farms[&2].pasture, 0);
    let old = p.farms[&2].fields;
    p.receive_animal(2, Animal::new(Species::Horse, 7, 1000, true))
        .unwrap();
    assert_eq!(p.farms[&2].fields + 1, old);
    assert_eq!(p.farms[&2].pasture, 1);
    for day in 1..=25 {
        p.husbandry(2, day, false, 0);
    }
    assert_eq!(p.deaths, 1);
}
#[test]
fn settlers_keep_horse_custody_on_arrival() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let mut party = settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap();
    for _ in 0..8 {
        party.advance_hour(&c);
    }
    assert_eq!(party.stores.horses, 2);
    c.world.camp = Some(party);
    for (k, x, z, x2, z2) in [
        (Road, 1, 5, 45, 5),
        (Homes, 1, 6, 12, 8),
        (Farms, 1, 1, 4, 4),
        (Commerce, 18, 3, 19, 4),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(x2, z2).unwrap(), k) > 0);
    }
    for _ in 0..720 * 6 {
        c.step();
    }
    let p = &c.world.economy.production;
    let transferred = p
        .herds
        .values()
        .flatten()
        .filter(|a| a.species == Species::Horse)
        .count();
    assert_eq!(transferred, 2);
    assert_eq!(c.world.camp.as_ref().unwrap().stores.horses, 0);
    assert_eq!(p.deaths, 0);
    assert!(c.validate_economy());
    assert!(p.balanced());
}

#[test]
fn farm_growth_protects_sown_ground() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(12, 1));
    p.soil.insert(
        2,
        Soil {
            planted: 7,
            ..Default::default()
        },
    );
    assert_eq!(p.space(2), 1);
    p.farms.get_mut(&2).unwrap().expand(16);
    assert_eq!(p.space(2), 5);
    assert_eq!(p.farms[&2].pasture, 1);
    assert_eq!(p.soil[&2].planted, 7);
}

#[test]
fn fallow_rebuilds_soil_but_not_a_missed_crop() {
    let mut p = Production::default();
    p.farms.insert(1, Holding::new(16, 0));
    p.deposit(1, Seed, 12, 1);
    p.tend(1, 1, 12, "Showers");
    assert_eq!((p.soil[&1].planted, p.soil[&1].fallow), (8, 4));
    p.tend(1, 470, 12, "Showers");
    assert_eq!((p.soil[&1].planted, p.soil[&1].fertility), (0, 12));
    assert_eq!(p.available(1, Seed), 4);
}

#[test]
fn barn_capacity_and_winter_reserves_constrain_births() {
    let mut p = Production::default();
    p.farms.insert(1, Holding::new(40, 12));
    for i in 0..8 {
        p.receive_animal(1, Animal::new(Species::Cattle, 1, 750, i % 2 == 0))
            .unwrap();
    }
    for d in 1..=360 {
        p.tend(1, d, 2, "Clear");
        p.husbandry(1, d, true, 2);
    }
    assert_eq!(p.herds[&1].len(), 8);
    assert_eq!(p.deaths, 0);
    assert!(p.balanced());
}

#[test]
fn cattle_keep_birth_tags_across_purchase_and_reload() {
    let mut p = Production {
        region: 2,
        ..Default::default()
    };
    let mut q = Production {
        region: 3,
        ..Default::default()
    };
    for ranch in [&mut p, &mut q] {
        ranch.farms.insert(3, Holding::new(16, 6));
        ranch
            .receive_animal(3, Animal::new(Species::Horse, 3, 750, false))
            .unwrap();
    }
    let a = p.herds.get_mut(&3).unwrap().remove(0);
    let id = a.serial;
    q.receive_animal(3, a.clone()).unwrap();
    assert!(q.receive_animal(3, a).is_err());
    let loaded: Production = serde_json::from_slice(&serde_json::to_vec(&q).unwrap()).unwrap();
    assert_eq!(loaded.herds[&3][1].serial, id);
    assert_ne!(loaded.herds[&3][0].serial, id);
}

#[test]
fn emergency_seed_reduces_next_sowing() {
    let mut p = Production::default();
    let mut e = Economy::default();
    e.stock.insert(2, 0);
    p.farms.insert(1, Holding::new(3, 0));
    p.deposit(1, Dried, 1, 260);
    p.deposit(1, Seed, 3, 260);
    p.share(1, 2, 3, &mut e);
    p.tend(1, 361, 3, "Clear");
    assert_eq!(p.soil[&1].planted, 1);
    assert_eq!(e.stock[&2], 3);
    assert!(p.balanced());
    e.production = p;
    assert!(e.conserved());
}

#[test]
fn tenant_rotation_preserves_acreage_and_planted_area() {
    let mut p = Production::default();
    p.farms.insert(3, Holding::new(16, 5));
    for female in [true, false] {
        p.receive_animal(3, Animal::new(Species::Cattle, 3, 720, female))
            .unwrap();
    }
    p.tenant_rotation(3);
    let f = &p.farms[&3];
    assert_eq!((f.fields, f.pasture), (9, 3));
    assert_eq!(
        f.fields + f.pasture + f.paths + f.garden + f.orchard + f.barn,
        16
    );
    p.soil.entry(3).or_default().planted = 9;
    p.tenant_rotation(3);
    assert_eq!(p.farms[&3].fields, 9);
    p.herds.clear();
    p.tenant_rotation(3);
    assert_eq!(p.farms[&3].fields, 12);
}

#[test]
fn drought_uses_water_by_planted_area_and_workers() {
    let mut p = Production::default();
    p.farms.insert(1, Holding::new(16, 0));
    p.soil.insert(
        1,
        Soil {
            planted: 8,
            fertility: 60,
            ..Default::default()
        },
    );
    p.deposit(1, Water, 4, 1);
    p.tend(1, 100, 1, "Drought");
    assert_eq!((p.available(1, Water), p.soil[&1].water), (3, 0));
    p.tend(1, 101, 1, "Drought");
    assert_eq!(p.soil[&1].water, 1);
    p.tend(1, 102, 3, "Drought");
    assert_eq!((p.available(1, Water), p.soil[&1].water), (0, 2));
    p.tend(1, 103, 3, "Drought");
    assert_eq!(p.soil[&1].water, 2);
}

#[test]
fn hens_lay_only_after_maturity_and_feeding() {
    let mut p = Production::default();
    p.farms.insert(1, Holding::new(16, 4));
    p.receive_animal(1, Animal::new(Species::Fowl, 1, 148, true))
        .unwrap();
    p.deposit(1, Hay, 2, 1);
    for day in 1..=3 {
        p.husbandry(1, day, true, 1);
        assert_eq!(p.available(1, Eggs), if day == 1 { 0 } else { 1 });
    }
}

#[test]
fn horse_training_requires_handler_water_and_rations() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 4));
    for _ in 0..2 {
        p.receive_animal(2, Animal::new(Species::Horse, 2, 720, false))
            .unwrap();
    }
    p.husbandry(2, 1, true, 1);
    assert_eq!(p.herds[&2][0].training, 0);
    p.deposit(2, Hay, 4, 1);
    p.husbandry(2, 2, true, 1);
    assert_eq!(p.herds[&2][0].training, 1);
    assert_eq!(p.herds[&2][1].training, 0);
    p.husbandry(2, 3, true, 2);
    assert_eq!(p.herds[&2][1].training, 1);
}

#[test]
fn wet_preservation_needs_fuel_and_carries_condition() {
    let mut p = Production::default();
    let fish = p.deposit(1, Fish, 1, 1);
    p.lots.get_mut(&fish).unwrap().quality = 30;
    p.preserve(1, 2, true);
    assert_eq!(p.available(1, Fish), 1);
    p.deposit(1, Charcoal, 1, 2);
    p.preserve(1, 2, true);
    assert_eq!(p.available(1, Charcoal), 0);
    assert_eq!(p.lots.values().next().unwrap().quality, 30);
    for day in 3..=9 {
        p.weather(day, false, &BTreeMap::new());
    }
    assert_eq!(p.exposure_losses, 1);
    assert_eq!(p.storage_losses, 0);
}

#[test]
fn mixed_ranch_needs_two_fed_parents_and_conditioning_before_sale() {
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 4));
    for female in [true, false] {
        p.receive_animal(2, Animal::new(Species::Horse, 2, 720, female))
            .unwrap();
    }
    p.deposit(2, Hay, 1, 40);
    p.husbandry(2, 40, true, 1);
    assert_eq!(p.herds[&2].len(), 2);
    p.deposit(2, Hay, 2, 400);
    p.husbandry(2, 400, true, 1);
    assert_eq!(p.herds[&2].len(), 3);
    let tag = p.herds[&2][2].serial;
    for day in 401..=1120 {
        p.deposit(2, Hay, 4, day);
        p.husbandry(2, day, true, 4);
    }
    assert!(p.herds[&2][2].ready());
    p.husbandry(2, 1121, true, 0);
    assert!(p.take_horse(2).is_none());
    for day in 1122..=1124 {
        p.husbandry(2, day, true, 4);
    }
    assert!(p.herds[&2].iter().any(|a| a.serial == tag && a.ready()));
    assert!(p.balanced());
}

impl Production {
    // Reserve two days for every animal still pulling loads at camp.
    pub(super) fn move_hay(
        &mut self,
        site: Id,
        day: u64,
        camp: &mut crate::meadow::settlers::Camp,
    ) {
        let left = camp.stores.horses + camp.stores.livestock.div_ceil(4);
        let herd = self.herds.get(&site).map_or(0, Vec::len) as u32;
        let need = (2 * herd).saturating_sub(self.available(site, Hay));
        let n = camp.stores.fodder.saturating_sub(2 * left).min(need).min(8);
        if n > 0 {
            camp.stores.fodder -= n;
            self.deposit(site, Hay, n as u16, day);
        }
    }
}
#[test]
fn phase392_feed_and_sale() {
    let mut city = crate::meadow::City::new_game(46, [36, 12, 16, 30, 24]);
    use crate::meadow::settlers::{Camp, Scenario};
    let mut camp = Camp::new(
        Scenario::Homesteaders,
        &mut city,
        crate::meadow::tile(48, 43).unwrap(),
        1,
    )
    .unwrap();
    camp.stores.horses = 1;
    camp.stores.livestock = 0;
    camp.stores.fodder = 3;
    let mut p = Production::default();
    p.farms.insert(2, Holding::new(16, 6));
    let mut a = Animal::new(Species::Horse, 2, 800, true);
    a.training = 60;
    p.receive_animal(2, a).unwrap();
    p.move_hay(2, 271, &mut camp);
    p.move_hay(2, 271, &mut camp);
    assert_eq!(p.feed_days(2), Some(1));
    assert_eq!(camp.stores.fodder, 2);
    assert!(p.take_horse(2).is_some());
    assert!(p.take_horse(2).is_none());
}

impl Production {
    /// A hand quern or the oven takes the day's spare shift. Leave the
    /// seed bin alone. A real fuel lot must be available for baking.
    pub(super) fn hand_mill(&mut self, site: Id, day: u64) {
        if self.available(site, Bread) >= 4 {
            return;
        }
        if self.available(site, Flour) == 0 {
            self.make(site, day, (Flour, &[(Grain, 1)]));
        } else if !self.make(site, day, (Bread, &[(Flour, 1), (Charcoal, 1)])) {
            self.make(site, day, (Bread, &[(Flour, 1), (Timber, 1)]));
        }
    }
}
#[test]
fn phase393_household_flour_and_fuel() {
    let mut p = Production::default();
    p.deposit(2, Seed, 1, 1);
    p.deposit(2, Grain, 1, 1);
    p.hand_mill(2, 1);
    p.hand_mill(2, 2);
    assert_eq!(
        (
            p.available(2, Grain),
            p.available(2, Flour),
            p.available(2, Bread)
        ),
        (0, 1, 0)
    );
    p.deposit(2, Timber, 1, 3);
    p.hand_mill(2, 3);
    assert_eq!(
        (
            p.available(2, Seed),
            p.available(2, Timber),
            p.available(2, Flour),
            p.available(2, Bread)
        ),
        (1, 0, 0, 1)
    );
    assert!(p.balanced());
}
