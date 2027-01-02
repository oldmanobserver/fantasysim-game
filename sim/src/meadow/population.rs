//! Live cohort clock. Historical projections intentionally leave street time alone.
use super::*;
#[path = "housing.rs"]
mod housing;
pub(in crate::meadow) use housing::Party;
pub use housing::Passport;
#[path = "kin.rs"]
mod kin;
use crate::meadow::lives::{span, YEAR};
#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Population {
    ages: BTreeMap<u64, u32>,
    sizes: BTreeMap<Id, u32>,
    housing: housing::Housing,
    births: u64,
    deaths: u64,
    memorials: BTreeMap<u64, Memorial>,
    settlers: u64,
    #[serde(default)]
    recruits: u64,
    families: BTreeMap<Id, kin::Family>,
    weddings: u64,
    successions: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Memorial {
    day: u64,
    home: Id,
    age: u32,
    ancestry: u8,
    post: Option<Id>,
}
// New residents get their deterministic age immediately, before the first live midnight.
fn arrival_age(id: u64, roots: u8, seed: u64) -> u32 {
    let life = span(roots);
    let mix = id.wrapping_mul(7919) ^ seed;
    if id.is_multiple_of(11) {
        life.end - 40 - (mix % YEAR as u64) as u32
    } else {
        life.grown.max(20 * YEAR) + (mix % (45 * YEAR) as u64) as u32
    }
}
impl Population {
    fn remember(&mut self, id: u64, day: u64, resident: &Resident) {
        let age = self
            .ages
            .remove(&id)
            .expect("all live residents aged before review");
        self.memorials.insert(
            id,
            Memorial {
                day,
                home: resident.home,
                age,
                ancestry: resident.ancestry,
                post: resident.job,
            },
        );
        self.deaths += 1;
    }
}
impl Society {
    pub(in crate::meadow) fn founder_age(&mut self, id: u64, age: u32) {
        self.population.ages.insert(id, age);
    }
    pub(in crate::meadow) fn has_births(&self) -> bool {
        self.population.births > 0
    }
    pub(in crate::meadow) fn grown_family(&mut self, home: Id, size: u32) {
        self.population.sizes.insert(home, size);
    }
    pub(in crate::meadow) fn base_size(&self, home: Id, original: u32) -> u32 {
        self.population
            .sizes
            .get(&home)
            .copied()
            .unwrap_or(original)
    }
    pub(in crate::meadow) fn retain_population(&mut self, e: &Economy, sites: &BTreeMap<Id, Use>) {
        self.population
            .families
            .retain(|h, _| sites.get(h) == Some(&Homes));
        self.population
            .ages
            .retain(|id, _| e.residents.contains_key(id));
        self.population
            .sizes
            .retain(|h, _| sites.get(h) == Some(&Homes));
    }
}
fn family_window(day: u64, home: Id, last: Option<u64>, retry: bool) -> bool {
    let year = u64::from(YEAR);
    let interval = if retry { year / 4 } else { year };
    match last {
        None => (day + u64::from(home) * 17).is_multiple_of(interval),
        Some(previous) => {
            day.saturating_sub(previous) >= 2 * year && (day - previous).is_multiple_of(interval)
        }
    }
}

#[test]
fn seasonal_retry_keeps_two_year_spacing() {
    let year = u64::from(YEAR);
    assert!(!family_window(year + 90, 1, Some(90), true));
    assert!(family_window(2 * year + 180, 1, Some(90), true));
    assert!(!family_window(2 * year + 180, 1, Some(90), false));
    assert!(family_window(3 * year + 90, 1, Some(90), false));
}

impl City {
    pub fn birth_count(&self) -> u64 {
        self.world.society.population.births
    }
    pub fn working_age(&self, id: u64) -> bool {
        self.world
            .economy
            .residents
            .get(&id)
            .is_some_and(|r| self.can_work(id, r.ancestry))
    }
    pub(in crate::meadow) fn resident_age(&self, id: u64, roots: u8) -> u32 {
        self.world
            .society
            .population
            .ages
            .get(&id)
            .copied()
            .unwrap_or_else(|| arrival_age(id, roots, u64::from(self.world.seed)))
    }
    pub(in crate::meadow) fn live_age(&self, id: u64) -> Option<u32> {
        self.world
            .society
            .population
            .ages
            .get(&id)
            .copied()
            .or_else(|| {
                let r = self.world.economy.residents.get(&id)?;
                Some(arrival_age(id, r.ancestry, u64::from(self.world.seed)))
            })
    }
    pub(in crate::meadow) fn can_work(&self, id: u64, roots: u8) -> bool {
        self.live_age(id).is_none_or(|a| a >= span(roots).grown)
    }
    pub(in crate::meadow) fn settle(&mut self, home: Id, age: u32) -> u64 {
        let ancestry = self.arriving_roots(
            home,
            self.world.economy.next_id + 1,
            self.world.economy.all_peoples,
        );
        let w = &mut self.world;
        let at = w.plots[&home].front;
        w.economy.next_id += 1;
        let id = w.economy.next_id;
        w.economy.residents.insert(
            id,
            Resident {
                ancestry,
                home,
                at,
                next: at,
                job: None,
                target: None,
                shopping: false,
                blocked: false,
                basket: 0,
                leisure: false,
                leisure_day: 0,
                leisure_visits: 0,
            },
        );
        w.society.population.ages.insert(id, age);
        id
    }
    pub(in crate::meadow) fn demographics(&self) -> [u64; 3] {
        let p = &self.world.society.population;
        [p.births, p.deaths, p.recruits]
    }
    fn recruit_slot(&self, home: Id, size: u32, jobs: &mut Option<BTreeMap<Id, u32>>) -> bool {
        let w = &self.world;
        if size >= self.room(home)
            || w.economy.stock.get(&home).copied().unwrap_or_default() <= size
            || !w.society.needs.get(&home).is_some_and(Needs::willing)
        {
            return false;
        }
        let Some(net) = self.district(home) else {
            return false;
        };
        if let Some(n) = jobs
            .get_or_insert_with(|| {
                let mut open = self.vacancies();
                for district in self.idle_districts() {
                    open.remove(&district);
                }
                open
            })
            .get_mut(&net)
        {
            if *n > 0 {
                *n -= 1;
                return true;
            }
        }
        false
    }
    pub(super) fn population_day(&mut self) {
        if self.world.ticks % 720 != 480 {
            return;
        }
        let day = (self.world.ticks + 240) / 720;
        let mut groups = BTreeMap::<Id, Vec<u64>>::new();
        let mut changed = false;
        let w = &mut self.world;
        for (&id, r) in &w.economy.residents {
            let life = span(r.ancestry);
            let age = w
                .society
                .population
                .ages
                .entry(id)
                .or_insert_with(|| arrival_age(id, r.ancestry, u64::from(w.seed)));
            *age = age.saturating_add(1);
            changed |= *age == life.grown;
            if w.society.arrivals.get(&r.home) != Some(&id) {
                groups.entry(r.home).or_default().push(id);
            }
        }
        let departed: Vec<_> = self
            .world
            .society
            .arrivals
            .iter()
            .filter(|(_, i)| {
                self.world.society.population.ages[i]
                    >= span(self.world.economy.residents[i].ancestry).end
                    && !self.on_duty(**i)
            })
            .map(|(&h, &i)| (h, i))
            .collect();
        for (h, id) in departed {
            let w = &mut self.world;
            let guest = w.economy.residents.remove(&id).unwrap();
            w.economy.lost += u64::from(guest.basket);
            w.society.arrivals.remove(&h);
            w.society.population.remember(id, day, &guest);
            changed = true;
        }
        let mut openings = None;
        for (home, mut members) in groups {
            let original = members.len();
            let deceased: Vec<_> = members
                .iter()
                .copied()
                .filter(|&id| {
                    self.world.society.population.ages[&id]
                        >= span(self.world.economy.residents[&id].ancestry).end
                        && !self.on_duty(id)
                })
                .collect();
            if !deceased.is_empty() && deceased.len() < members.len() {
                self.world.society.mourn(home, day);
            }
            // Children living independently still mourn a parent. Likewise,
            // surviving parents are affected by the loss of a grown child.
            if !deceased.is_empty() {
                let p = &self.world.society.population;
                let mut affected = std::collections::BTreeSet::new();
                for family in p.families.values() {
                    for (child, parents) in &family.parents {
                        if deceased.contains(child) {
                            for parent in parents {
                                if let Some(r) = self.world.economy.residents.get(parent) {
                                    affected.insert(r.home);
                                }
                            }
                        } else if parents.iter().any(|id| deceased.contains(id)) {
                            if let Some(r) = self.world.economy.residents.get(child) {
                                affected.insert(r.home);
                            }
                        }
                    }
                }
                for other in affected {
                    if other != home && self.world.plots.contains_key(&other) {
                        self.world.society.mourn(other, day);
                    }
                }
            }
            for id in deceased {
                let w = &mut self.world;
                let r = w.economy.residents.remove(&id).unwrap();
                w.economy.lost += u64::from(r.basket);
                w.society.population.remember(id, day, &r);
                members.retain(|&i| i != id);
                changed = true;
            }
            // A vacant deed gets a new adult settler. A minor cannot head a home alone.
            if !members.iter().any(|&id| self.working_age(id)) {
                if members.is_empty() {
                    self.admit(home);
                }
                members.push(self.settle(home, 28 * YEAR));
                self.world.society.population.settlers += 1;
            }
            let parents = self.family_review(home, &members, day);
            let s = &self.world.society;
            // A one-year window for the first child prevents a whole street
            // waiting until year two. Subsequent births are two years apart.
            let family = &s.population.families[&home];
            let hiring_market = self.world.enterprises.hiring
                && self.world.finance.market.is_some()
                && !self.world.finance.unlimited;
            let size = members.len() as u32 + s.arrival(home);
            let retry = hiring_market
                && day >= u64::from(YEAR)
                && size < self.room(home)
                && self
                    .world
                    .economy
                    .stock
                    .get(&home)
                    .is_some_and(|&food| food > size)
                && members
                    .iter()
                    .any(|id| self.world.economy.residents[id].job.is_some());
            let opportunity = family_window(day, home, family.last_birth, retry);
            if size < self.household_limit(home)
                && day >= 32
                && opportunity
                && s.needs.get(&home).is_some_and(Needs::willing)
                && parents.is_some()
            {
                let [a, b] = parents.unwrap_or_default();
                let residents = &self.world.economy.residents;
                let roots = residents[&a].ancestry | residents[&b].ancestry;
                let id = self.settle(home, 0);
                self.world.economy.residents.get_mut(&id).unwrap().ancestry = roots;
                members.push(id);
                self.world
                    .society
                    .population
                    .families
                    .get_mut(&home)
                    .unwrap()
                    .parents
                    .insert(id, parents.unwrap_or_default());
                self.world
                    .society
                    .population
                    .families
                    .get_mut(&home)
                    .unwrap()
                    .last_birth = Some(day);
                self.world.society.population.births += 1;
                changed = true;
            }
            // Review local vacancies each season. Births take priority.
            else if self.world.settlement_source.is_none()
                && day >= u64::from(YEAR)
                && (day + u64::from(home) * 17).is_multiple_of(u64::from(YEAR) / 4)
                && hiring_market
                && s.population.deaths > s.population.settlers
                && self.recruit_slot(home, members.len() as u32 + s.arrival(home), &mut openings)
            {
                members.push(self.settle(home, 28 * YEAR));
                self.world.society.population.settlers += 1;
                self.world.society.population.recruits += 1;
                changed = true;
            }
            if members.len() != original {
                self.world
                    .society
                    .population
                    .sizes
                    .insert(home, members.len() as u32);
            }
        }
        if changed {
            self.rebuild();
        }
    }
    pub(super) fn valid_population(&self) -> bool {
        let p = &self.world.society.population;
        self.world
            .economy
            .residents
            .values()
            .all(|r| r.ancestry != 0)
            && self.valid_housing()
            && self.valid_families()
            && p.sizes.iter().all(|(&h, &n)| {
                n > 0
                    && n.saturating_add(self.world.society.arrival(h)) <= self.household_limit(h)
                    && self
                        .world
                        .lots
                        .get(&h)
                        .is_some_and(|l| l.kind == Homes && l.built())
            })
            && p.ages.iter().all(|(id, &age)| {
                age < 10000 * YEAR && self.world.economy.residents.contains_key(id)
            })
            && p.births <= self.world.economy.next_id
            && p.deaths == p.memorials.len() as u64
            && p.memorials.iter().all(|(&id, m)| {
                id > 0
                    && id <= self.world.economy.next_id
                    && !self.world.economy.residents.contains_key(&id)
                    && m.ancestry != 0
                    && m.age >= span(m.ancestry).end
                    && m.home < SIZE
                    && m.post.is_none_or(|p| p < SIZE)
                    && m.day > 0
                    && m.day <= (self.world.ticks + 240) / 720
            })
            && p.recruits <= p.settlers.min(p.deaths)
            && p.settlers <= self.world.economy.next_id
    }
    pub fn population_lines(&self, selected: Option<Id>) -> Vec<String> {
        let p = &self.world.society.population;
        let kids = p.ages.keys().filter(|&&id| !self.working_age(id)).count();
        let elders = self
            .world
            .economy
            .residents
            .iter()
            .filter(|(id, r)| {
                self.live_age(**id)
                    .is_some_and(|a| a >= span(r.ancestry).elder)
            })
            .count();
        let mut lines = vec![
            format!("{} residents", self.total.people),
            format!("Children {kids}   Seniors {elders}"),
            format!("Births {}   Deaths {}", p.births, p.deaths),
            format!("New guardians / settlers {}", p.settlers),
            format!("Recruited for work {}", p.recruits),
            "Ages update at live midnight".into(),
            format!(
                "Mixed ancestry   {}",
                self.world
                    .economy
                    .residents
                    .values()
                    .filter(|r| r.ancestry.count_ones() > 1)
                    .count()
            ),
        ];
        lines.extend(self.staffing_audit());
        if let Some(h) = selected.map(|h| self.root(h)) {
            for (&id, resident) in self
                .world
                .economy
                .residents
                .iter()
                .filter(|(_, r)| r.home == h)
            {
                let age = self.live_age(id).unwrap_or_default() / YEAR;
                lines.push(format!(
                    "{}   {age}y   {}",
                    self.resident_name(id),
                    resident.heritage()
                ));
            }
        }
        lines
    }
}
#[test]
fn recruitment_reserves_a_single_opening_after_food_and_room_checks() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    for _ in 0..480 {
        c.step();
    }
    let home = c.world.economy.residents.values().next().unwrap().home;
    let net = c.district(home).unwrap();
    let mut jobs = Some(BTreeMap::from([(net, 1)]));
    let needs = c.world.society.needs.get_mut(&home).unwrap();
    needs.joy = 80;
    needs.strain = 0;
    c.world.economy.stock.insert(home, 1);
    assert!(!c.recruit_slot(home, 1, &mut jobs));
    c.world.economy.stock.insert(home, 8);
    assert!(!c.recruit_slot(home, c.room(home), &mut jobs));
    assert!(c.recruit_slot(home, 1, &mut jobs));
    assert!(!c.recruit_slot(home, 1, &mut jobs));
}

#[test]
fn discovery_distinguishes_births_from_arrivals() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.society.population.recruits = 7;
    assert_eq!(c.birth_count(), 0);
    c.world.society.population.births = 2;
    assert_eq!(c.birth_count(), 2);
}
#[test]
fn live_cohorts() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    for _ in 0..480 {
        c.step();
    }
    let id = *c.world.economy.residents.keys().next().unwrap();
    c.world.society.population.ages.insert(id, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    assert!(!c.world.economy.residents.contains_key(&id));
    assert_eq!(c.world.society.population.deaths, 1);
    let memorial = &c.world.society.population.memorials[&id];
    assert!(c.world.society.population.families.values().all(|f| f
        .parents
        .iter()
        .filter(|(_, p)| p.contains(&id))
        .all(
            |(child, _)| c.world.economy.residents.get(child).is_none_or(|r| c
                .world
                .society
                .needs
                .contains_key(&r.home))
        )));
    assert_eq!(memorial.age, 80 * YEAR);
    assert!(c
        .family_lines(Some(memorial.home))
        .iter()
        .any(|s| s.contains("Old age")));
    assert_eq!(c.total.people as usize, c.world.economy.residents.len());
    assert_eq!(c.demographics(), [0, 1, 0]);
    assert!(!c.world.finance.unlimited);
    c.restore(&c.encode().unwrap()).unwrap();
}

#[test]
fn life_stages_and_inherited_clocks() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.author(
        creator::Action::Village,
        tile(44, 46).unwrap(),
        tile(44, 46).unwrap(),
    )?;
    for _ in 0..480 {
        c.step();
    }
    let id = *c.world.economy.residents.keys().next().unwrap();
    for (years, eligible) in [(0, false), (4, false), (5, true), (17, true), (18, false)] {
        c.world.society.population.ages.insert(id, years * YEAR);
        assert_eq!(c.requires_school(id, 1), eligible);
    }
    assert_eq!(span(3).grown, 19 * YEAR);
    assert_eq!(span(6).end, 184 * YEAR);
    c.world.society.population.ages.insert(id, 19 * YEAR);
    for (roots, adult) in [(1, true), (2, false), (3, true), (4, false)] {
        c.world.economy.residents.get_mut(&id).unwrap().ancestry = roots;
        assert_eq!(c.working_age(id), adult);
        assert_eq!(c.life_scale(id) < 1., !adult);
    }
    c.world.society.population.ages.insert(id, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    assert!(c.world.economy.residents.contains_key(&id));
    assert_eq!(c.life_scale(id), 1.);
    assert!(c
        .journal_lines(None, 0)
        .iter()
        .any(|l| l.contains("Life 240")));
    c.restore(&c.encode()?)?;
    Ok(())
}
#[test]
fn pupils_walk_to_a_staffed_school_and_return() {
    let mut city = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        city.step();
    }
    let school = city
        .world
        .economy
        .residents
        .values()
        .filter_map(|r| r.job)
        .find(|j| city.world.lots[j].kind == School)
        .unwrap();
    let district = city.network[city.door(school).unwrap() as usize];
    let (&id, r) = city
        .world
        .economy
        .residents
        .iter()
        .rev()
        .find(|(&id, r)| {
            city.network[city.door(r.home).unwrap() as usize] == district
                && city
                    .world
                    .economy
                    .residents
                    .range(..id)
                    .any(|(_, a)| a.home == r.home)
                && !r.shopping
        })
        .unwrap();
    let home = r.home;
    city.world.society.population.ages.insert(id, 10 * YEAR);
    for _ in 0..65 {
        city.step();
    }
    assert_eq!(city.activity(id), "Studying");
    let bytes = city.encode().unwrap();
    let mut loaded = City::new(46, city.capacity);
    loaded.restore(&bytes).unwrap();
    assert_eq!(loaded.activity(id), "Studying");
    for _ in 0..120 {
        city.step();
        loaded.step();
    }
    assert_ne!(city.world.economy.residents[&id].target, Some(school));
    assert_eq!(city.world.economy.residents[&id].home, home);
    assert_eq!(city.encode().unwrap(), loaded.encode().unwrap());
}

impl City {
    /// Separate, opt-in observation scene. Retire the construction history so
    /// undo cannot reset the household to the adults-only founding roster.
    pub fn showcase_home(&self) -> Option<Id> {
        self.world
            .plots
            .iter()
            .filter(|(id, p)| {
                floor(**id) == 0
                    && self.world.lots[id].kind == Homes
                    && self.world.lots[id].built()
                    && p.width >= 2
                    && p.depth >= 2
            })
            .max_by_key(|(id, _)| self.family(**id).0)
            .map(|(&id, _)| id)
    }
    pub fn living_street(capacity: [u32; 5]) -> Result<Self, String> {
        let mut town = layered_town(46, capacity)?;
        town.welcome_all_peoples();
        for (index, r) in town.world.economy.residents.values_mut().enumerate() {
            r.ancestry = 1 << (index % 8);
        }
        let at = |x, z| tile(x, z).unwrap();
        town.edit_zone(
            at(53, 49),
            at(56, 51),
            Homes,
            ZoneRule {
                density: 3,
                vertical: 2,
                habitat: 1,
                ..Default::default()
            },
        );
        town.edit_zone(
            at(49, 47),
            at(49, 47),
            Commerce,
            ZoneRule {
                vertical: 2,
                ..Default::default()
            },
        );
        let mut homes = std::collections::BTreeSet::new();
        let mut pupils = 0;
        for (&id, r) in &town.world.economy.residents {
            if !homes.insert(r.home) && pupils < 3 && !r.shopping && !r.leisure {
                town.world
                    .society
                    .population
                    .ages
                    .insert(id, (8 + pupils * 2) * YEAR);
                pupils += 1;
            }
        }
        for _ in 0..50 {
            town.step();
        }
        // Seed the opening household only in this demonstration. Keep its
        // first two earners and preserve current errands and duty posts.
        if let Some(home) = town.showcase_home() {
            let family: Vec<_> = town
                .world
                .economy
                .residents
                .iter()
                .filter_map(|(&id, r)| (r.home == home).then_some(id))
                .collect();
            let ages = [2, 9, 13];
            for (&id, years) in family
                .iter()
                .skip(2)
                .filter(|&&id| {
                    let r = &town.world.economy.residents[&id];
                    !r.shopping && !r.leisure && !town.on_duty(id)
                })
                .zip(ages)
                .collect::<Vec<_>>()
            {
                town.world.society.population.ages.insert(id, years * YEAR);
            }
            town.opening_family(home, &family);
        }
        for _ in 0..5 {
            town.step();
        }
        let mut scene = Self::new(46, capacity);
        scene.restore(&town.encode()?)?;
        Ok(scene)
    }
}
#[test]
fn living_street_has_a_school_and_families() -> Result<(), String> {
    let town = City::living_street([36, 12, 16, 30, 24])?;
    let kids = town
        .world
        .economy
        .residents
        .keys()
        .filter(|&&i| town.activity(i) == "Studying")
        .count();
    let home = town.showcase_home().unwrap();
    let parents = town.home_partners(home).unwrap();
    assert!(parents.iter().all(|&id| town.working_age(id)));
    assert!(town
        .world
        .economy
        .residents
        .keys()
        .any(|&id| town.close_kin(home, id).1 == Some(parents)));
    assert!(town
        .world
        .economy
        .residents
        .iter()
        .any(|(&id, r)| r.home == home
            && town.live_age(id).unwrap() < 4 * YEAR
            && r.job.is_none()));
    assert!(town.world.plots.iter().any(|(&id, p)| floor(id) == 0
        && town.world.lots[&id].kind == Homes
        && p.width >= 2
        && p.depth >= 2
        && town.world.lots[&id].built()));
    assert!(kids > 0);
    let mut layers = [0; 4];
    for r in town.world.economy.residents.values() {
        layers[floor(r.home) as usize] += 1;
    }
    assert!(!layers.contains(&0));
    Ok(())
}
