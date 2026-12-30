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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outlook {
    pub score: u8,
    pub blocker: Option<&'static str>,
}
impl Outlook {
    pub fn consents(self) -> bool {
        self.blocker.is_none() && self.score >= 35
    }
    pub fn reason(self) -> &'static str {
        self.blocker.unwrap_or(if self.consents() {
            "Supports renewal"
        } else {
            "Low support"
        })
    }
}
impl Government {
    pub fn outlook(&self, peer: u64, tick: u64, risk: u8, closed: bool) -> Outlook {
        let r = self.relation(peer);
        let shared = if risk >= 3 { 15 } else { 0 };
        let envoy = if self.leader.is_some_and(|p| p.temper() == Temper::Envoy) {
            5
        } else {
            0
        };
        let score = (r.affinity(tick) + shared + envoy)
            .saturating_sub(5 * r.grievance)
            .min(100);
        let blocker = if !self.enabled {
            Some("Manual rule")
        } else if self.elected.is_none() {
            Some("No election")
        } else if closed {
            Some("Customs shut")
        } else if self.sanctions(peer) {
            Some("Sanctions")
        } else {
            None
        };
        Outlook { score, blocker }
    }
}
impl Peace {
    pub(super) fn renew(
        &mut self,
        tick: u64,
        votes: [Outlook; 2],
        ix: [usize; 2],
        members: &mut [Member],
    ) {
        let yes = votes.iter().all(|v| v.consents());
        if yes {
            self.until = tick + 28 * DAY;
            self.renewals = self.renewals.saturating_add(1);
            // The old settlement's four rounds stay closed on extension.
            self.rounds = 4;
        } else {
            self.lapses += 1;
        }
        for s in [0, 1] {
            let peer = members[ix[1 - s]].id;
            let g = &mut members[ix[s]].government;
            if yes {
                let r = g.ties.entry(peer).or_default();
                r.trust = (r.trust + 4).min(100);
            }
            let verdict = if yes {
                "Peace renewed"
            } else {
                "Peace expired"
            };
            g.record(
                tick / DAY,
                format!(
                    "Map {peer} / {verdict} / {} / peer {}",
                    votes[s].reason(),
                    votes[1 - s].reason()
                ),
            );
        }
    }
}
#[test]
fn alliance_renewal_needs_both_councils() -> Result<(), String> {
    let (mut w, mut c, _) = trade::tests::security_fixture()?;
    for m in &mut w.book.members {
        m.government.enabled = true;
    }
    for _ in 0..28 * DAY - 1 {
        w.step(&mut c);
    }
    for (i, id) in [(0, 2), (1, 1)] {
        let g = &mut w.book.members[i].government;
        let r = g.ties.entry(id).or_default();
        r.trust = 20;
        r.memory.export = w.book.tick;
        r.memory.import = w.book.tick;
        assert!(g.outlook(id, w.book.tick, 0, false).consents());
        assert!(!g.outlook(id, w.book.tick, 0, true).consents());
    }
    let b = &mut w.book.security.camps[0].border;
    b.battles = 1;
    b.peace = Peace {
        signed: 1,
        reviewed: 1,
        until: 28 * DAY,
        rounds: 4,
        paid: 32,
        recipient: Some(1),
        relief: [24, 24],
        ..Default::default()
    };
    let (mut w, mut c) = w.stage(&c)?.activate(0)?;
    w.step(&mut c);
    let p = &w.book.security.camps[0].border.peace;
    assert_eq!(
        (p.renewals, p.until, p.paid, p.relief),
        (1, 56 * DAY, 32, [24, 24])
    );
    let (mut w, mut c) = w.stage(&c)?.activate(1)?;
    w.toggle_government();
    for _ in 0..28 * DAY {
        w.step(&mut c);
    }
    let p = &w.book.security.camps[0].border.peace;
    assert_eq!((p.lapses, p.renewals, p.until), (1, 1, 56 * DAY));
    w.stage(&c)?;
    Ok(())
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
