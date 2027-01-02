use super::*;
use crate::meadow::survey::scout;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duty {
    #[default]
    Rest,
    Sleep,
    Watch,
    Unload,
    Pitch,
    Water,
    Fuel,
    Cook,
    Tend,
    Care,
    MakeNet,
    Gather,
    Fish,
    Hunt,
    Trap,
    Timber,
    Search,
    Survey,
    Build,
    Repair,
    Fence,
    Sow,
    Reap,
    Dry,
    Share,
    Mend,
    CutHay,
    SplitLogs,
    AwaitRescue,
    CollectAid,
    RaiseBarn,
    FitBench,
}
impl Camp {
    // A water run fits one work hour. Prefer clean, accessible water.
    // High flood risk implies turbid water, which costs fuel to boil.
    fn fetch_water(&mut self, city: &City, day: u32, id: u64) -> bool {
        let Some((source, land)) = std::iter::once(self.site)
            .chain(crate::meadow::adjacent(self.site))
            .filter(|&at| at == self.site || !city.world.lots.contains_key(&at))
            .filter_map(|at| scout(city, self.site, at, day).map(|land| (at, land)))
            .filter(|(_, s)| s.water > 0 && s.slope <= 55 && (s.flood < 35 || self.stores.fuel > 0))
            .max_by_key(|(at, s)| (s.flood < 35, s.water, *at == self.site))
        else {
            return false;
        };
        if source != self.site {
            self.record_trip(id, source, &BTreeMap::from([(source, self.site)]));
        }
        if land.flood >= 35 {
            self.stores.fuel -= 1;
        }
        self.stores.water += if city.founding_phase() && self.stores.horses > 0 {
            50
        } else {
            10
        };
        true
    }
    fn work(&mut self, city: &City, day: u32, id: u64) -> Duty {
        if self.unload() {
            // Several short trips between the wagon and its adjacent stockpile.
            if city.founding_phase() {
                for _ in 1..5 {
                    if !self.unload() {
                        break;
                    }
                }
            }
            return Duty::Unload;
        }
        if self.pitch() {
            return Duty::Pitch;
        }
        let humans = self.people.len() as u32;
        let water = self.water_need();
        if self.stores.water < water * 2 && self.fetch_water(city, day, id) {
            return Duty::Water;
        }
        if let Some(task) = self.light_fire(city, id, day) {
            return task;
        }
        if let Some(duty) = self.prepare(city, day, id) {
            return duty;
        }
        if self.cooked < humans && self.stores.food > 0 && self.stores.fuel > 0 {
            self.stores.fuel -= 1;
            let portions = self.stores.food.min(humans - self.cooked);
            self.stores.food -= portions;
            self.cooked += portions;
            return Duty::Cook;
        }
        if !self.tethered && self.stores.horses > 0 {
            self.tethered = true;
            return Duty::Tend;
        }
        if !self.cared && self.people.values().any(|p| !p.adult()) {
            self.cared = true;
            self.teach_children(id);
            return Duty::Care;
        }
        if city
            .world
            .works
            .as_ref()
            .is_some_and(|w| w.offers.contains_key(&id))
        {
            // Food, water, care and basic shelter retain priority.
            if self.stores.food < 12 {
                return self.gather(city, id, day);
            }
            return Duty::Build;
        }
        if self.hours < 22 {
            return Duty::Rest;
        }
        if let Some(task) = self.commission(id, day) {
            return task;
        }
        if let Some(task) = self.build(city, day, id) {
            return task;
        }
        self.gather(city, id, day)
    }
    pub fn exposed(&self) -> u32 {
        (self.people.len() as u32).saturating_sub((self.pitched + self.cabins()) * 3)
    }
    fn water_need(&self) -> u32 {
        self.people.len() as u32 * 2 + self.stores.horses * 20 + self.stores.livestock * 5
    }
    fn dawn(&mut self, city: &City, day: u32) {
        let water = self.water_need();
        self.dry = water.saturating_sub(self.stores.water);
        self.stores.water = self.stores.water.saturating_sub(water);
        self.hungry = (self.people.len() as u32).saturating_sub(self.cooked);
        self.cooked = 0;
        self.finish_day(city, day);
        self.cared = false;
        self.age_stores();
        self.tethered = false;
        for p in self.people.values_mut() {
            p.age_days += 1;
        }
    }
    pub fn advance_hour(&mut self, city: &City) {
        self.field.routes.clear();
        self.return_horse();
        let hour = (self.hours + 8) % 24;
        if self.winter.abandoned && !self.people.is_empty() {
            self.hours += 1;
            if hour == 5 {
                for p in self.people.values_mut() {
                    p.age_days += 1;
                }
                self.age_stores();
            }
            return;
        }
        if self.people.is_empty() {
            // Households still use the same patches after leaving camp.
            if city.world.works.is_some() {
                self.hours += 1;
                if hour == 5 {
                    self.age_stores();
                }
            }
            return;
        }
        let day = self.calendar_day();
        let adults: Vec<_> = self
            .people
            .iter()
            .filter_map(|(&id, p)| p.adult().then_some(id))
            .collect();
        let night = if (day - 1) % 360 >= 270 {
            !(8..18).contains(&hour)
        } else {
            !(6..21).contains(&hour)
        };
        for p in self.people.values_mut() {
            p.duty = if night { Duty::Sleep } else { Duty::Rest };
        }
        if night {
            if let Some(watch) = adults
                .iter()
                .cycle()
                .skip((self.hours / 3) as usize % adults.len().max(1))
                .take(adults.len())
                .find(|id| {
                    let worker = &self.people[id];
                    worker.injured_until <= self.hours && worker.fatigue < 10
                })
            {
                self.people.get_mut(watch).unwrap().duty = Duty::Watch;
            }
        } else {
            for id in adults {
                let p = &self.people[&id];
                let duty = if p.injured_until > self.hours || p.fatigue >= 10 {
                    Duty::Rest
                } else {
                    self.work(city, day, id)
                };
                self.people.get_mut(&id).unwrap().duty = duty;
            }
        }
        for p in self.people.values_mut() {
            p.fatigue = if matches!(p.duty, Duty::Rest | Duty::Sleep) {
                p.fatigue.saturating_sub(2)
            } else {
                p.fatigue.saturating_add(1)
            };
        }
        self.hours += 1;
        if hour == 5 {
            self.dawn(city, day);
        }
        self.record_duties();
    }
    pub(super) fn record_duties(&mut self) {
        for (&id, p) in &self.people {
            let recent = self.history.entry(id).or_default();
            if recent.last().is_none_or(|&(_, d)| d != p.duty) {
                if recent.len() == 3 {
                    recent.remove(0);
                }
                recent.push((self.hours - 1, p.duty));
            }
        }
    }
}
#[test]
fn unloading_and_watch_recovery() {
    let (city, mut c) = tests::camp(Scenario::Homesteaders);
    let total = c.cargo;
    while c.cargo != Stores::default() {
        let before = c.cargo.kg();
        assert!(c.unload());
        assert!(before - c.cargo.kg() <= 22);
        assert_eq!(c.cargo.kg() + c.stores.kg(), total.kg());
    }
    assert_eq!(c.water_need(), 72);
    c.hours = 13;
    for p in c.people.values_mut() {
        p.injured_until = 20;
    }
    c.advance_hour(&city);
    assert!(c.people.values().all(|p| p.duty == Duty::Sleep));
    let mut restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    restored.people.get_mut(&1).unwrap().injured_until = 14;
    restored.advance_hour(&city);
    assert_eq!(restored.people[&1].duty, Duty::Watch);
}
#[test]
fn journal_keeps_three_duty_changes_across_reload() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    for _ in 0..36 {
        c.advance_hour(&city);
    }
    let reloaded: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    let recent = &reloaded.history[&1];
    assert_eq!(recent.len(), 3);
    assert_eq!(recent[2].1, c.people[&1].duty);
    assert!(reloaded.valid());
    assert!(recent.windows(2).all(|w| w[0].1 != w[1].1));
}
#[test]
fn first_night() {
    let (city, mut c) = tests::camp(Scenario::Wilderness);
    for _ in 0..22 {
        c.advance_hour(&city);
    }
    assert_eq!(
        c.people.values().filter(|p| p.duty == Duty::Watch).count(),
        1
    );
    assert_eq!(
        c.people.values().filter(|p| p.duty == Duty::Sleep).count(),
        5
    );
    assert_eq!((c.exposed(), c.hungry, c.dry, c.stores.food), (0, 0, 0, 24));
    let (city, mut refugees) = tests::camp(Scenario::Refugees);
    for _ in 0..22 {
        refugees.advance_hour(&city);
    }
    assert_eq!(refugees.exposed(), 3);
}

#[test]
fn water_trip_avoids_occupied_ground() {
    let (mut city, mut c) = tests::camp(Scenario::Wilderness);
    for site in crate::meadow::adjacent(c.site) {
        city.world.lots.insert(
            site,
            crate::meadow::Lot {
                kind: crate::meadow::Use::Homes,
                progress: 6,
            },
        );
    }
    c.stores.fuel = 2;
    assert!(c.fetch_water(&city, 1, 1));
    assert!(c.field.routes.is_empty());
    let mut restored: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    city.world.lots.clear();
    assert!(restored.fetch_water(&city, 1, 1));
    assert_eq!(restored.stores.water, 20);
}
