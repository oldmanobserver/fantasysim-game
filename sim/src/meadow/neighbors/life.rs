//! The two capitals keep permanent addresses. Live councils settle accounts
//! once a week. A visit only reads the same ledger used off camera.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Job {
    #[default]
    Grower,
    Smith,
    Merchant,
    Miller,
}
impl Job {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grower => "Grower",
            Self::Smith => "Smith",
            Self::Merchant => "Merchant",
            Self::Miller => "Miller",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citizen {
    pub id: u64,
    pub born: i64,
    pub parent: Option<u64>,
}
impl Citizen {
    pub fn age(&self, day: u64) -> u64 {
        (day as i64 - self.born).max(0) as u64 / seasons::YEAR
    }
    pub fn name(&self, east: bool) -> String {
        let names = if east {
            ["Dori", "Bren", "Tor", "Bruni", "Orla", "Dag", "Una", "Keld"]
        } else {
            ["Linn", "Tess", "Ari", "Will", "Fern", "Bea", "Ash", "Reed"]
        };
        format!("{} {}", names[(self.id as usize - 1) % 8], self.id)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub members: Vec<Citizen>,
    pub job: Job,
    pub hungry: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settlement {
    pub families: Vec<Family>,
    serial: u64,
    pub grain: u32,
    pub tools: u32,
    pub farms: u32,
    pub smithies: u32,
    pub births: u32,
    pub shortage_weeks: u32,
    pub traded: u32,
    pub hungry: u32,
    pub harvest: u32,
    pub forged: u32,
    pub exchange: u32,
}
impl City {
    pub fn settlement(&self, east: bool) -> &Settlement {
        &self.world.neighbors.states[usize::from(east)].local
    }
    // Keep river migration, displaced miners and regional projections in
    // agreement with the census. Projecting never runs extra weekly markets.
    pub(in crate::meadow) fn sync_capitals(&mut self) {
        if self.world.independent {
            return;
        }
        let day = self.day();
        let w = &mut self.world;
        if w.realms.founded.is_none() {
            return;
        }
        for (i, count) in [w.realms.haven_population, w.neighbors.copper_population]
            .into_iter()
            .enumerate()
        {
            w.neighbors.states[i]
                .local
                .resize(count as usize, day, i == 1);
        }
    }
}

impl Settlement {
    fn count(&self) -> usize {
        self.families
            .last()
            .map_or(0, |f| (self.families.len() - 1) * 5 + f.members.len())
    }
    pub(super) fn add(&mut self, day: u64, baby: bool, east: bool) {
        if self.count().is_multiple_of(5) {
            self.families.push(Family::default());
        }
        let homes = self.families.len();
        let family = self.families.last_mut().unwrap();
        self.serial += 1;
        let slot = family.members.len();
        let child = slot >= 2 && (baby || slot >= 3);
        let age = if baby {
            0
        } else if child {
            self.serial % 14
        } else {
            24 + self.serial % 19
        };
        let parent = child.then(|| family.members[0].id);
        family.members.push(Citizen {
            id: self.serial,
            born: day as i64 - (age * seasons::YEAR) as i64,
            parent,
        });
        if baby {
            self.births = self.births.saturating_add(1);
        }
        if slot == 0 {
            family.job = if homes.is_multiple_of(5) {
                Job::Merchant
            } else if east {
                Job::Smith
            } else {
                Job::Grower
            };
        }
    }
    fn resize(&mut self, count: usize, day: u64, east: bool) {
        if self.serial == 0 {
            self.grain = count as u32;
            self.tools = 12;
            self.farms = if east { 1 } else { 2 };
            self.smithies = if east { 2 } else { 1 };
        }
        while self.count() > count {
            let f = self.families.last_mut().unwrap();
            f.members.pop();
            if f.members.is_empty() {
                self.families.pop();
            }
        }
        while self.count() < count {
            self.add(day, false, east);
        }
    }
    fn produce(&mut self, east: bool, works: bool, dry: bool, day: u64) {
        self.harvest = 0;
        self.forged = 0;
        self.exchange = 0;
        // Six plots per farm. Copperdeep has poorer soil and relies on grain imports.
        let mut farm_jobs = self.farms * 6;
        let mut smith_jobs = self.smithies * 4;
        let need = self.count() as u32;
        let focus_food = self.hungry > 0 || self.grain < need / 3;
        for (k, f) in self.families.iter_mut().enumerate() {
            let crew = f
                .members
                .iter()
                .filter(|r| r.age(day) >= if east { 20 } else { 18 })
                .count() as u32;
            f.job = if k == 0 && works {
                if east {
                    Job::Smith
                } else {
                    Job::Miller
                }
            } else if farm_jobs > 0 && (focus_food || !east && k % 5 != 4 || east && k % 3 == 0) {
                farm_jobs -= 1;
                Job::Grower
            } else if smith_jobs > 0 {
                smith_jobs -= 1;
                Job::Smith
            } else {
                Job::Merchant
            };
            match f.job {
                Job::Grower => {
                    self.harvest += crew
                        * if dry {
                            2
                        } else if east {
                            4
                        } else {
                            7
                        }
                }
                Job::Miller => self.harvest += crew * 8,
                Job::Smith => self.forged += crew * if east { 2 } else { 1 },
                Job::Merchant => (),
            }
        }
        self.grain = (self.grain + self.harvest).min(3600);
        self.tools = (self.tools + self.forged).min(1200);
    }
    fn meals(&mut self, week: u64) {
        let n = self.families.len();
        self.hungry = 0;
        for j in 0..n {
            let f = &mut self.families[(j + week as usize) % n];
            let need = f.members.len() as u32;
            f.hungry = self.grain < need;
            self.hungry += need.saturating_sub(self.grain);
            self.grain = self.grain.saturating_sub(need);
        }
        self.shortage_weeks = self
            .shortage_weeks
            .saturating_add(u32::from(self.hungry > 0));
        // Tools are durable. Keep a construction pair available before
        // replacing worn implements, so a hungry council can expand.
        // Each active field also consumes a set of blades per harvest.
        let wear = (n as u32).div_ceil(10) + self.field_tools();
        self.tools -= wear.min(self.tools.saturating_sub(2));
    }
    fn field_tools(&self) -> u32 {
        self.families
            .iter()
            .filter(|f| f.job == Job::Grower)
            .count() as u32
    }
    pub(super) fn valid(&self, count: usize, day: u64) -> bool {
        let mut last = 0;
        self.families.len() == count.div_ceil(5)
            && self.count() == count
            && (count == 0 || (self.farms > 0 && self.smithies > 0))
            && self.hungry <= 600
            && self.exchange <= 300
            && self.harvest <= 4800
            && self.forged <= 1200
            && self.farms <= 12
            && self.smithies <= 12
            && self.grain <= 3600
            && self.tools <= 1200
            && self.serial < i64::MAX as u64
            && self.families.iter().enumerate().all(|(k, f)| {
                f.members.len() == (count - k * 5).min(5)
                    && f.members.iter().all(|r| {
                        let ok = r.id > last
                            && r.id <= self.serial
                            && (-42 * 360..=day as i64).contains(&r.born)
                            && r.parent.is_none_or(|id| id == f.members[0].id && id < r.id);
                        last = r.id;
                        ok
                    })
            })
    }
}
impl Neighbors {
    pub(super) fn markets(&mut self, day: u64, dry: bool) {
        for (i, s) in self.states.iter_mut().enumerate() {
            s.local.produce(i == 1, s.works, i == 0 && dry, day);
        }
        let [west, east] = &mut self.states;
        // Keep receiving space for delayed goods across subsequent harvests.
        west.local.tools = west.local.tools.min(1200 - self.freight.lots);
        east.local.grain = east.local.grain.min(3600 - 4 * self.freight.lots);
        if !west.isolated && !east.isolated && !self.freight.moving() {
            // One tool buys four portions. Reserve Haven's own meals first.
            let a = &mut west.local;
            let b = &mut east.local;
            let lots = (a.grain.saturating_sub(a.count() as u32) / 4)
                .min(b.tools)
                .min((2 * b.count() as u32).saturating_sub(b.grain).div_ceil(4))
                .min(1200 - a.tools)
                .min(300);
            self.load(lots);
        }
        for s in &mut self.states {
            s.local.meals(self.tick / 5040);
        }
    }
}
impl Polity {
    pub(super) fn invest(&mut self, east: bool) -> bool {
        let t = &mut self.local;
        let farms = if east {
            t.count().div_ceil(88)
        } else {
            t.count().div_ceil(36)
        };
        let smithies = if east {
            t.count().div_ceil(44)
        } else {
            t.count().div_ceil(160)
        };
        let farm = t.farms < self.towns && (t.hungry > 0 || t.farms < farms as u32);
        let forge = t.smithies < self.towns && t.smithies < smithies as u32;
        if (!farm && !forge) || t.tools < 2 || self.reserves < 24 {
            return false;
        }
        t.tools -= 2;
        self.reserves -= 18;
        if farm {
            t.farms += 1;
            self.plan = Plan::Farm;
        } else {
            t.smithies += 1;
            self.plan = Plan::Forge;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barter_feeds_copperdeep_and_reopens_after_a_shortage() {
        let mut n = Neighbors::default();
        for (i, s) in n.states.iter_mut().enumerate() {
            s.local.resize(if i == 0 { 64 } else { 110 }, 1, i == 1);
            s.local.grain = 0;
        }
        n.states[1].isolated = true;
        n.markets(7, false);
        assert_eq!(n.states[0].local.exchange, 0);
        assert!(n.states[1].local.hungry > 0);
        n.states[1].isolated = false;
        // Fully fund wear before the shipment arrives. With low stocks
        // replacement pauses at two tools until delivery.
        n.states[0].local.tools = 40;
        let before = n.clone();
        n.markets(14, false);
        assert!(n.freight.moving() && n.states[1].local.hungry > 0);
        for _ in 0..TRAVEL_TICKS {
            n.advance_freight();
        }
        let a = &n.states[0].local;
        let b = &n.states[1].local;
        assert!(b.grain >= b.hungry);
        assert!(a.exchange > 0 && a.exchange == b.exchange);
        assert_eq!(
            a.grain + b.grain + 64 + 110 - b.hungry,
            before.states[0].local.grain + before.states[1].local.grain + a.harvest + b.harvest
        );
        assert_eq!(
            a.tools + b.tools + 5 + a.field_tools() + b.field_tools(),
            before.states[0].local.tools + before.states[1].local.tools + a.forged + b.forged
        );
        n.markets(21, false);
        assert_eq!(n.states[1].local.hungry, 0);
    }

    #[test]
    fn crowded_wards_can_rebuild_farm_capacity() {
        let mut n = Neighbors::default();
        for (i, s) in n.states.iter_mut().enumerate() {
            s.towns = 6;
            s.local.resize(288, 1, i == 1);
            s.local.farms = 2;
            s.local.tools = 0;
            s.local.grain = 0;
        }
        for week in 1..=15 {
            n.markets(week * 7, false);
            for _ in 0..TRAVEL_TICKS {
                n.advance_freight();
            }
            for (i, s) in n.states.iter_mut().enumerate() {
                s.reserves += 18;
                s.invest(i == 1);
            }
        }
        for s in &n.states {
            assert!(s.local.shortage_weeks > 0);
            assert_eq!(s.local.hungry, 0);
            assert!(s.local.farms > 2);
        }
    }

    #[test]
    fn families_grow_off_camera_and_restore_with_their_jobs() -> Result<(), String> {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        city.author(creator::Action::Village, a, a)?;
        while city.day() < 365 {
            city.step();
        }
        for east in [false, true] {
            let t = city.settlement(east);
            assert!(t.births > 0 && t.traded > 0);
            assert!(t.families.iter().any(|f| f
                .members
                .iter()
                .any(|m| m.parent.is_some() && m.age(city.day()) == 0)));
            assert_eq!(
                t.count() as u64,
                city.reaches()[usize::from(east)].population
            );
        }
        let mut copy = City::new(46, city.capacity);
        copy.restore(&city.encode()?)?;
        assert_eq!(copy.world.neighbors, city.world.neighbors);
        let members = &mut city.world.neighbors.states[0].local.families[0].members;
        members[1].id = members[0].id;
        let previous = copy.world.clone();
        assert!(copy.restore(&city.encode()?).is_err());
        assert!(copy.world == previous);
        Ok(())
    }
}
