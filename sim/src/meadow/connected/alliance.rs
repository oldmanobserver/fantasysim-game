//! Lasting diplomatic ties are independent of the weekly commercial partner.
use super::*;
#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Memory {
    pub export: u64,
    pub import: u64,
    pub incident: u64,
    pub resentment: u8,
}
impl Memory {
    pub(super) fn valid(self, tick: u64) -> bool {
        self.export.max(self.import).max(self.incident) <= tick && self.resentment <= 100
    }
    pub fn mutual(self, tick: u64) -> bool {
        let last = self.export.min(self.import);
        last > 0 && tick.saturating_sub(last) < 28 * DAY
    }
    pub fn grievance(self, tick: u64) -> u8 {
        let weeks = tick.saturating_sub(self.incident) / (7 * DAY);
        self.resentment.saturating_sub(weeks.min(50) as u8 * 2)
    }
    pub(super) fn resent(&mut self, tick: u64, cost: u8) {
        self.resentment = (self.grievance(tick) + cost).min(100);
        self.incident = tick;
    }
}
impl Relation {
    pub fn affinity(self, tick: u64) -> u8 {
        (self.trust + 20 * u8::from(self.memory.mutual(tick)))
            .saturating_sub(self.memory.grievance(tick))
            .min(100)
    }
}
#[test]
fn alliance_trade_memory_and_reconciliation() {
    let mut g = Government {
        enabled: true,
        ..Default::default()
    };
    g.delivered(2, DAY, true);
    assert!(!g.relation(2).memory.mutual(DAY));
    g.delivered(2, 2 * DAY, false);
    let r = g.ties.get_mut(&2).unwrap();
    assert!(r.memory.mutual(28 * DAY));
    assert!(!r.memory.mutual(29 * DAY));
    let before = r.affinity(2 * DAY);
    r.memory.resent(2 * DAY, 18);
    assert_eq!(r.affinity(2 * DAY), before - 18);
    r.memory.resent(9 * DAY, 10);
    assert_eq!(r.memory.grievance(9 * DAY), 26);
    assert_eq!(r.memory.grievance(100 * DAY), 0);
    assert!(!r.memory.valid(DAY));
}
