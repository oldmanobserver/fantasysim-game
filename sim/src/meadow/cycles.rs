//! Demand follows earned income and trade on the street clock. The last
//! outlook still prices cottage contracts in the historical projection.
use super::*;

const COST: i64 = 200;
const PEAK: i8 = 35;
const SLUMP: i8 = -8;
const FLOOR: i8 = -14;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cycles {
    tick: u64,
    demand: i8,
    // Indicators at the last live settlement.
    pressure: u32,
    idle: u32,
    trade_cut: bool,
    leverage: bool,
    // Live reviews before the city may make another bridge purchase.
    cooldown: u8,
    spent: i64,
}
impl Cycles {
    pub(super) fn confidence(&self) -> i64 {
        i64::from(self.demand.clamp(-14, 14))
            - i64::from(self.idle / 10)
            - i64::from(self.frozen()) * 6
    }
    fn phase(&self) -> &'static str {
        if self.crisis() {
            "Credit crisis"
        } else if self.demand <= SLUMP {
            "Recession"
        } else if self.demand < 0 {
            "Slow demand"
        } else if self.demand == PEAK {
            "Prosperity"
        } else {
            "Steady"
        }
    }
    fn crisis(&self) -> bool {
        self.leverage && self.demand <= -12
    }
    fn support(&self) -> u8 {
        self.cooldown.saturating_sub(20)
    }
    pub(super) fn frozen(&self) -> bool {
        self.crisis() && self.support() == 0
    }
    pub(super) fn cottage_delta(&self) -> i64 {
        if self.crisis() {
            -2
        } else if self.demand <= SLUMP {
            -1
        } else {
            i64::from(self.demand == PEAK)
        }
    }
}
impl City {
    pub(super) fn cycles_day(&mut self) {
        let supervised = self.world.banking.receivership(self.day());
        let w = &mut self.world;
        let c = &mut w.cycles;
        if w.ticks % 720 != 480 || c.tick >= w.ticks {
            return;
        }
        c.tick = w.ticks;
        let f = &w.finance;
        c.trade_cut = !f.exports || w.society.embargo();
        c.leverage = f.debt >= 4000 || f.arrears > 0 || supervised;
        let homes = f.households.len() as u64;
        let firms = f.firms.len() as u64;
        c.pressure = (100 * u64::from(f.hardship) / homes.max(1)).min(100) as u32;
        let idle = f.firms.values().filter(|a| a.wages == 0).count() as u64;
        c.idle = (100 * idle / firms.max(1)) as u32;
        let weak = c.trade_cut || c.pressure >= 25 || c.idle >= 50 || f.arrears > 0;
        let strong = f.net >= 0 && c.pressure < 10 && c.idle < 25 && !c.leverage;
        // Export shocks cancel a boom immediately. Rebuilding the order
        // book takes several settlements even after the disruption ends.
        c.demand = if homes == 0 || firms == 0 {
            0
        } else if c.support() > 0 {
            (c.demand + 4).min(0)
        } else if weak {
            (c.demand.min(0) - 2).max(FLOOR)
        } else if strong {
            (c.demand + 1).min(PEAK)
        } else {
            c.demand - c.demand.signum()
        };
        c.cooldown = c.cooldown.saturating_sub(1);
    }
    pub fn cycle_action(&mut self) -> Result<&'static str, String> {
        let w = &self.world;
        if w.cycles.cooldown != 0 || w.cycles.demand > SLUMP {
            return Err("Bridge fund needs a recession and no cooldown.".into());
        }
        if w.finance.cash < COST || w.finance.arrears > 0 {
            return Err("Settle unpaid bills and retain 200 crowns first.".into());
        }
        let mut bids: Vec<_> = w
            .finance
            .firms
            .iter()
            .filter(|(id, _)| {
                w.lots
                    .get(id)
                    .is_some_and(|l| l.built() && matches!(l.kind, Farms | Commerce | Industry))
            })
            .map(|(&id, a)| (a.cash, id))
            .collect();
        if bids.is_empty() {
            return Err("No established firms for a bridge purchase.".into());
        }
        bids.sort_unstable();
        bids.truncate(10);
        self.checkpoint();
        let n = bids.len() as i64;
        let w = &mut self.world;
        let f = &mut w.finance;
        // One-off advances to local firms, outside recurring net income.
        f.cash -= COST;
        for (i, (_, id)) in bids.into_iter().enumerate() {
            f.firms.get_mut(&id).unwrap().cash += COST / n + i64::from((i as i64) < COST % n);
        }
        w.cycles.spent += COST;
        w.cycles.cooldown = 30;
        Ok("200 crowns advanced. Ten live days of bridge support.")
    }
    pub(super) fn valid_cycles(&self) -> bool {
        let c = &self.world.cycles;
        if c.tick == 0 {
            return *c == Cycles::default();
        }
        c.tick <= self.world.ticks
            && c.tick % 720 == 480
            && (FLOOR..=PEAK).contains(&c.demand)
            && c.pressure <= 100
            && c.idle <= 100
            && c.cooldown <= 30
            && (c.cooldown == 0 || c.spent > 0)
            && c.spent >= 0
            && c.spent % COST == 0
            && c.spent / COST <= (c.tick / 720 / 30 + 1) as i64
    }
    pub fn cycle_lines(&self) -> Vec<String> {
        let c = &self.world.cycles;
        let state = |b: bool| if b { "Yes" } else { "No" };
        vec![
            format!("{}   Demand {:+}", c.phase(), c.demand),
            format!("Investor confidence {:+}", c.confidence()),
            format!("Households at risk   {}%", c.pressure),
            format!("Firms without payroll   {}%", c.idle),
            format!("Exports blocked   {}", state(c.trade_cut)),
            format!("Debt stress   {}", state(c.leverage)),
            format!("Private loans frozen   {}", state(c.frozen())),
            format!("Cottage pay change {:+} crowns", c.cottage_delta()),
            "Prosperity +35   Recession -8".into(),
            "Debt 4000+ and -12 risks crisis".into(),
            "Restore trade or cut debt".into(),
            format!("Bridge aid   {} days left", c.support()),
            format!("Next aid in {} live days", c.cooldown),
            format!("Total aid {} crowns", c.spent),
            "200 crowns to low-cash firms".into(),
            "Ten days of demand support".into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use finance::Action::{Bond, Repay, Trade};

    fn advance(c: &mut City, days: u64) {
        let end = c.day() + days;
        while c.day() < end {
            c.step();
        }
        assert!(c.valid_cycles() && c.valid_finance() && !c.world.finance.unlimited);
    }
    #[test]
    fn profitable_village_builds_an_order_book() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        advance(&mut c, 36);
        assert_eq!(c.world.cycles.cottage_delta(), 1);
        let peak = c.world.cycles.confidence();
        let before = c.world.cycles.clone();
        c.project(5, None);
        assert_eq!(c.world.cycles, before);
        c.finance_action(Trade)?;
        advance(&mut c, 1);
        assert_eq!(c.world.cycles.cottage_delta(), 0);
        assert!(c.world.cycles.confidence() < peak);
        let trough = c.world.cycles.confidence();
        c.finance_action(Trade)?;
        advance(&mut c, 12);
        assert!(c.world.cycles.confidence() > trough);
        Ok(())
    }
    #[test]
    fn recession_credit_and_a_paid_bridge() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        advance(&mut c, 4);
        assert!(c.cycle_action().is_err());
        c.finance_action(Trade)?;
        advance(&mut c, 4);
        assert_eq!(c.world.cycles.phase(), "Recession");
        c.finance_action(Bond)?;
        c.finance_action(Bond)?;
        advance(&mut c, 2);
        assert!(c.world.cycles.frozen());
        let home = *c.world.finance.households.keys().next().unwrap();
        assert!(c
            .banking_action(banking::Action::Credit, Some(home))
            .is_err());
        let mut untreated = c.clone();
        let firms = |c: &City| c.world.finance.firms.values().map(|a| a.cash).sum::<i64>();
        let before = (c.world.finance.cash, firms(&c));
        c.cycle_action()?;
        assert_eq!(
            (c.world.finance.cash, firms(&c)),
            (before.0 - COST, before.1 + COST)
        );
        assert!(c.cycle_action().is_err());
        c.banking_action(banking::Action::Credit, Some(home))?;
        let mut replay = City::new(46, c.capacity);
        replay.restore(&c.encode()?)?;
        for city in [&mut replay, &mut c, &mut untreated] {
            advance(city, 4);
        }
        assert_eq!(c.world, replay.world);
        assert!(untreated.world.cycles.frozen());
        assert_eq!(c.world.cycles.cottage_delta(), 0);
        assert_eq!(untreated.world.cycles.cottage_delta(), -2);
        c.finance_action(Trade)?;
        c.finance_action(Repay)?;
        advance(&mut c, 10);
        assert!(!c.world.cycles.frozen() && !c.world.cycles.trade_cut && !c.world.cycles.leverage);
        Ok(())
    }
}
