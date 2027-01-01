//! Opt-in live-day economic shocks. All clocks and deposits belong to the town.
use super::*;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cycle {
    #[serde(default)]
    pub aid: bool,
    #[serde(default)]
    pub sent: u64,
    #[serde(default)]
    pub received: u64,
    #[serde(default)]
    pub transfer: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    events: Option<Events>,
    phase: u16,
    #[serde(default)]
    pub low: Option<u32>,
    seams: BTreeMap<Id, Deposit>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Deposit {
    left: u16,
    rest: u8,
}
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Events {
    town: u64,
    blocked: u8,
    short: u8,
    cooldown: u8,
    cause: Option<Cause>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Cause {
    Rain,
    Drought,
    Storm,
    Frost,
    Materials,
    Orders,
}

impl Cycle {
    pub fn dynamic(&self) -> bool {
        self.events.is_some()
    }
    pub fn toggle_events(&mut self, town: u64) {
        self.events = if self.dynamic() {
            None
        } else {
            Some(Events {
                town,
                ..Default::default()
            })
        };
        self.phase = if self.dynamic() {
            111
        } else {
            Self::new(town).phase
        };
    }
    pub fn cause(&self) -> &'static str {
        match self.events.as_ref().and_then(|e| e.cause) {
            Some(Cause::Rain) => "Heavy rain",
            Some(Cause::Storm) => "Storm",
            Some(Cause::Drought) => "Drought",
            Some(Cause::Frost) => "Hard frost",
            Some(Cause::Materials) => "Input shortage",
            Some(Cause::Orders) => "Weak orders",
            None if self.dynamic() => "Monitoring",
            None => "Scheduled",
        }
    }
    pub(super) fn blocked_shift(&mut self) {
        if let Some(e) = &mut self.events {
            e.blocked = (e.blocked + 1).min(30);
        }
    }
    fn advance(&mut self, day: u64, seed: u32, protected: bool, hardship: bool) {
        let Some(e) = &mut self.events else {
            self.phase = (self.phase + 1) % 180;
            return;
        };
        // At most one missed input per production shift. A single late cart
        // should not trigger a slump.
        e.short = if std::mem::take(&mut e.blocked) >= 15 {
            // Four marks a shortage already priced into orders. It must
            // clear before a fresh interruption can shock the town again.
            if e.short == 4 {
                4
            } else {
                (e.short + 1).min(3)
            }
        } else {
            0
        };
        if self.phase != 111 {
            self.phase += 1;
            if e.cause == Some(Cause::Materials) && e.short == 0 && self.phase < 104 {
                self.phase = 104;
            }
            if matches!(self.phase, 14 | 111) {
                self.phase = 111;
                e.cooldown = 21;
                e.cause = None;
            }
            return;
        }
        if e.cooldown > 0 {
            e.cooldown -= 1;
            return;
        }
        let weather = match seasons::climate(day, seed).1 {
            "Heavy rain" => Some(Cause::Rain),
            "Storm" => Some(Cause::Storm),
            "Drought" => Some(Cause::Drought),
            "Hard frost" => Some(Cause::Frost),
            _ => None,
        };
        // Stateless, reproducible weather exposure with different rolls per map.
        let mut x = day.wrapping_mul(0x9e3779b97f4a7c15)
            ^ e.town.wrapping_mul(0xbf58476d1ce4e5b9)
            ^ u64::from(seed);
        x = (x ^ (x >> 30)).wrapping_mul(0x94d049bb133111eb);
        let roll = (x ^ (x >> 31)) % 1000;
        if weather.is_some() && !protected && roll < 65 {
            self.phase = 0;
            e.cause = weather;
        } else if e.short == 3 || roll >= if hardship { 960 } else { 993 } {
            self.phase = 90;
            e.cause = Some(if e.short == 3 {
                e.short = 4;
                Cause::Materials
            } else {
                Cause::Orders
            });
        }
    }
    pub fn new(town: u64) -> Self {
        let delay = 10 + 12 * (town.saturating_sub(1) % 6) as u16;
        Self {
            aid: false,
            sent: 0,
            received: 0,
            transfer: 0,
            low: None,
            events: None,
            phase: 180 - delay,
            seams: BTreeMap::new(),
        }
    }
    pub(super) fn valid(&self) -> bool {
        (-60..=60).contains(&self.transfer)
            && self.low.is_none_or(|n| n <= 100)
            && self.events.as_ref().is_none_or(|e| {
                e.blocked <= 30
                    && e.short <= 4
                    && e.cooldown <= 21
                    && (self.phase < 14 || (90..=111).contains(&self.phase))
            })
            && self.phase < 180
            && self.seams.iter().all(|(&i, d)| {
                i < SIZE && d.left <= 300 && d.rest <= 8 && (d.left == 0) == (d.rest > 0)
            })
    }
    pub fn state(&self) -> &'static str {
        match self.phase {
            0..=6 => "Harvest failure",
            7..=13 => "Harvest recovery",
            90..=103 => "Demand crash",
            104..=110 => "Orders recovering",
            _ => "Stable",
        }
    }
    pub fn remaining(&self) -> u16 {
        if let Some(e) = &self.events {
            if self.phase == 111 {
                return e.cooldown.into();
            }
        }
        [7, 14, 90, 104, 111, 180]
            .into_iter()
            .find(|p| *p > self.phase)
            .unwrap()
            - self.phase
    }
    pub fn crop(&self) -> u32 {
        match self.phase {
            0..=6 => 0,
            7..=13 => 50,
            _ => 100,
        }
    }
    pub fn demand(&self) -> u32 {
        match self.phase {
            90..=103 => 20,
            104..=110 => 60,
            _ => 100,
        }
    }
    pub fn resting(&self) -> usize {
        self.seams.values().filter(|d| d.rest > 0).count()
    }
    pub(super) fn extract(&mut self, id: Id) -> bool {
        let d = self
            .seams
            .entry(id)
            .or_insert(Deposit { left: 300, rest: 0 });
        if d.rest > 0 {
            return false;
        }
        d.left -= 1;
        if d.left == 0 {
            d.rest = 8;
        }
        true
    }
}
impl City {
    /// Food, formal employment, active firms and household affordability.
    pub fn prosperity(&self) -> [u32; 4] {
        let (adults, idle) = self.labour();
        let (firms, paused, failed) = self.world.enterprises.health();
        let homes = self.world.finance.households.len() as u32;
        let ratio = |n: u32, bad: u32| 100 * n.saturating_sub(bad) / n.max(1);
        [
            ratio(self.total.people, self.world.economy.relief.missed),
            ratio(adults, idle),
            ratio(firms as u32, (paused + failed) as u32),
            ratio(homes, self.world.finance.hardship),
        ]
    }
    pub fn cycle_mut(&mut self) -> Option<&mut Cycle> {
        self.world.finance.market.as_mut()?.cycle.as_mut()
    }
    pub fn cycle(&self) -> Option<&Cycle> {
        self.world.finance.market.as_ref()?.cycle.as_ref()
    }
    pub(super) fn crop_percent(&self) -> u32 {
        self.cycle().map_or(100, Cycle::crop)
    }
    pub(super) fn advance_crisis(&mut self) {
        if self.cycle().is_none() {
            return;
        }
        let day = self.day();
        let score = self.prosperity().iter().sum::<u32>() / 4;
        let climate_seed = self.landscape_seed();
        let w = &mut self.world;
        let Some(c) = w.finance.market.as_mut().and_then(|m| m.cycle.as_mut()) else {
            return;
        };
        if self.total.people > 0 && !w.finance.households.is_empty() {
            c.low = Some(c.low.unwrap_or(100).min(score));
        }
        c.advance(day, climate_seed, w.seasons.funded, w.finance.hardship > 0);
        c.seams.retain(|id, d| {
            if d.rest > 0 {
                d.rest -= 1;
                if d.rest == 0 {
                    d.left = 300;
                }
            }
            w.lots
                .get(id)
                .is_some_and(|l| l.kind == Industry && l.built())
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Result<City, String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.finance_action(finance::Action::Markets)?;
        for _ in 0..1440 {
            c.step();
        }
        c.world.finance.market.as_mut().unwrap().cycle = Some(Cycle::new(1));
        Ok(c)
    }
    #[test]
    fn crisis_harvest() -> Result<(), String> {
        let mut c = town()?;
        for _ in 0..10 * 720 {
            c.step();
        }
        assert_eq!(c.crop_percent(), 0);
        let start = c.world.economy.produced;
        for _ in 0..720 * 3 {
            c.step();
        }
        assert_eq!(c.world.economy.produced, start);
        assert_eq!(c.world.finance.market.as_ref().unwrap().sold[0], 0);
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        for a in [&mut c, &mut copy] {
            for _ in 0..720 * 12 {
                a.step();
            }
            assert_eq!(a.crop_percent(), 100);
            assert!(
                a.world.economy.produced > start
                    && a.world.economy.conserved()
                    && a.valid_finance()
            );
        }
        assert!(copy.world == c.world);
        Ok(())
    }
    #[test]
    fn crisis_closures() -> Result<(), String> {
        // A diversified town has enough competing workshops to lose
        // customers even when food purchases still support its farms.
        let mut c = metro(1)?;
        c.finance_action(finance::Action::Markets)?;
        c.finance_action(finance::Action::Hiring)?;
        for _ in 0..1440 {
            c.step();
        }
        let mut cycle = Cycle::new(1);
        cycle.phase = 90;
        c.world.finance.market.as_mut().unwrap().cycle = Some(cycle);
        for _ in 0..720 * 5 {
            c.step();
        }
        let (_, paused, _) = c.world.enterprises.health();
        println!("Temporary closures {paused} / {:?}", c.prosperity());
        assert!(paused > 0);
        assert!(c.prosperity()[2] < 100);
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        for _ in 0..720 * 11 {
            copy.step();
        }
        assert_eq!(copy.world.enterprises.health().1, 0);
        assert!(copy.valid_finance() && copy.cycle().unwrap().low.is_some());
        Ok(())
    }
    #[test]
    fn dynamic_events() {
        let mut c = Cycle::new(1);
        c.toggle_events(1);
        for day in 1..=3 {
            for _ in 0..15 {
                c.blocked_shift();
            }
            c.advance(day, 46, false, false);
        }
        assert_eq!(c.cause(), "Input shortage");
        let mut sustained = c.clone();
        for day in 4..=80 {
            for _ in 0..15 {
                sustained.blocked_shift();
            }
            sustained.advance(day, 46, false, false);
            if day > 24 {
                assert_ne!(sustained.cause(), "Input shortage");
            }
        }
        c.advance(4, 46, false, false);
        assert_eq!(c.demand(), 60);
        let mut safe = c.clone();
        let mut days = 0;
        for d in 5..=720 {
            safe.advance(d, 46, true, false);
            c.advance(d, 46, false, false);
            assert_eq!(safe.crop(), 100);
            if c.crop() == 0 {
                days += 1;
            }
            assert!(c.valid());
        }
        assert!(days > 0);
    }
    #[test]
    fn crisis_deposit() {
        let mut c = Cycle::new(1);
        for _ in 0..300 {
            assert!(c.extract(4));
        }
        assert!(!c.extract(4) && c.extract(5) && c.valid());
        assert_eq!(c.resting(), 1);
    }
}
