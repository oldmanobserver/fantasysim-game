//! The two convoys leave together. A closed border freezes both cargoes.
//! The camera uses this same itinerary and never advances the delivery.
use super::*;

pub const CAPITAL_X: f32 = 208.;
pub const NORTH_Z: f32 = -130.;
pub const JUNCTION_X: f32 = 152.;
pub const TRAVEL_TICKS: u16 = 1440;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Freight {
    pub lots: u32,
    pub elapsed: u16,
    departed: u64,
}
impl Freight {
    pub fn moving(self) -> bool {
        self.lots != 0
    }
    pub(super) fn valid(self, now: u64, review: u64) -> bool {
        if !self.moving() {
            return self == Self::default();
        }
        self.lots <= 300
            && self.elapsed < TRAVEL_TICKS
            && self.departed <= review
            && self.departed % 5040 == 4800
            && self.departed <= now.saturating_sub(u64::from(self.elapsed))
    }
}
impl City {
    pub fn north_road(&self) -> [[f32; 2]; 6] {
        let [west, east] = self.reaches();
        let a = west.capital();
        let b = east.capital();
        [
            a,
            [-JUNCTION_X, a[1]],
            [-JUNCTION_X, NORTH_Z],
            [JUNCTION_X, NORTH_Z],
            [JUNCTION_X, b[1]],
            b,
        ]
    }
    pub fn freight_closed(&self) -> bool {
        let w = &self.world;
        w.trade.closed
            || !w.finance.exports
            || w.frontier.blocked()
            || w.society.embargo()
            || w.alliances.excluded(0)
            || w.alliances.excluded(1)
    }
    pub(in crate::meadow) fn freight_step(&mut self) {
        if self.world.independent {
            return;
        }
        if self.world.neighbors.freight.moving() && !self.freight_closed() {
            self.world.neighbors.advance_freight();
        }
    }
}
impl Neighbors {
    pub(super) fn load(&mut self, lots: u32) {
        if lots == 0 {
            return;
        }
        self.states[0].local.grain -= 4 * lots;
        self.states[1].local.tools -= lots;
        self.freight = Freight {
            lots,
            elapsed: 0,
            departed: self.tick,
        };
    }
    pub(super) fn advance_freight(&mut self) {
        if !self.freight.moving() {
            return;
        }
        self.freight.elapsed += 1;
        if self.freight.elapsed < TRAVEL_TICKS {
            return;
        }
        let lots = std::mem::take(&mut self.freight).lots;
        self.states[0].local.tools += lots;
        self.states[1].local.grain += 4 * lots;
        for s in &mut self.states {
            s.local.exchange = lots;
            s.local.traded = s.local.traded.saturating_add(lots);
        }
    }
}

#[test]
fn saved_convoys_hold_then_arrive_once() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while !c.world.neighbors.freight.moving() && c.day() < 60 {
        c.step();
    }
    assert!(c.world.neighbors.freight.moving());
    for _ in 0..500 {
        c.step();
    }
    c.trade_action(a, TradeAction::Border)?;
    let held = c.world.neighbors.freight;
    assert_eq!(held.elapsed, 500);
    for _ in 0..5100 {
        c.step();
    }
    assert_eq!(held, c.world.neighbors.freight);
    let mut copy = City::new(46, c.capacity);
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut copy] {
        town.trade_action(a, TradeAction::Border)?;
        let before = (town.settlement(false).tools, town.settlement(true).grain);
        for _ in held.elapsed..TRAVEL_TICKS - 1 {
            town.step();
        }
        assert_eq!(
            before,
            (town.settlement(false).tools, town.settlement(true).grain)
        );
        town.step();
        town.step();
        assert_eq!(town.settlement(false).tools, before.0 + held.lots);
        assert_eq!(town.settlement(true).grain, before.1 + 4 * held.lots);
        assert_eq!(town.world.neighbors.freight, Freight::default());
    }
    assert!(copy.world == c.world);
    Ok(())
}
