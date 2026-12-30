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
impl Cycle {
    pub fn new(town: u64) -> Self {
        let delay = 10 + 12 * (town.saturating_sub(1) % 6) as u16;
        Self {
            aid: false,
            sent: 0,
            received: 0,
            transfer: 0,
            low: None,
            phase: 180 - delay,
            seams: BTreeMap::new(),
        }
    }
    pub(super) fn valid(&self) -> bool {
        (-60..=60).contains(&self.transfer)
            && self.low.is_none_or(|n| n <= 100)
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
        let score = self.prosperity().iter().sum::<u32>() / 4;
        let w = &mut self.world;
        let Some(c) = w.finance.market.as_mut().and_then(|m| m.cycle.as_mut()) else {
            return;
        };
        if self.total.people > 0 && !w.finance.households.is_empty() {
            c.low = Some(c.low.unwrap_or(100).min(score));
        }
        c.phase = (c.phase + 1) % 180;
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
    fn crisis_deposit() {
        let mut c = Cycle::new(1);
        for _ in 0..300 {
            assert!(c.extract(4));
        }
        assert!(!c.extract(4) && c.extract(5) && c.valid());
        assert_eq!(c.resting(), 1);
    }
}
