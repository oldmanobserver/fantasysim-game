//! Passes belong to physical corridors. Never transfer a town's building plots.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control {
    #[default]
    Open,
    Disputed,
    First,
    Second,
    Shared,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Border {
    pub control: Control,
    pub troops: [u8; 2],
    pub disputed_days: u8,
    pub pact: bool,
    pub disputes: u64,
}
impl Border {
    pub(super) fn valid(&self) -> bool {
        self.troops.iter().all(|&n| n <= 5)
            && (self.control == Control::Disputed) == matches!(self.disputed_days, 1 | 2)
            && self.disputed_days <= 3
            && (self.disputed_days == 0
                || (!self.pact && !self.troops.contains(&0) && self.control != Control::Open))
            && (!self.pact || !self.troops.contains(&0))
            && match self.control {
                Control::First => self.troops[0] > 0,
                Control::Second => self.troops[1] > 0,
                Control::Disputed => !self.pact && self.disputes > 0 && !self.troops.contains(&0),
                Control::Shared => !self.troops.contains(&0),
                Control::Open => true,
            }
    }
    fn settle(&mut self, claims: [bool; 2], power: [u8; 2]) {
        self.disputed_days = if claims == [true, true] && !self.pact {
            (self.disputed_days + 1).min(3)
        } else {
            0
        };
        self.control = match claims {
            [false, false] => Control::Open,
            [true, false] => Control::First,
            [false, true] => Control::Second,
            _ if self.pact => Control::Shared,
            _ if self.disputed_days < 3 => Control::Disputed,
            _ => match power[0].cmp(&power[1]) {
                std::cmp::Ordering::Equal => Control::Shared,
                std::cmp::Ordering::Greater => Control::First,
                std::cmp::Ordering::Less => Control::Second,
            },
        };
    }
}
impl Realm {
    pub(super) fn review_borders(&mut self, live: &City) {
        let policies: Vec<_> = self
            .book
            .members
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let c = self.town(live, i);
                let outpost = m
                    .frontier
                    .sites
                    .iter()
                    .any(|s| s.owner == Some(m.id) && s.supplied);
                (
                    c.threats_enabled(),
                    c.world.wilds.militia.clone(),
                    u8::from(outpost),
                )
            })
            .collect();
        let mut pool: Vec<_> = policies
            .iter()
            .map(|(_, m, _)| m.ready.saturating_sub(1))
            .collect();
        let book = &mut self.book;
        let tick = book.tick;
        let mut passes: Vec<_> = book.security.camps.iter_mut().collect();
        passes.sort_by_key(|c| (std::cmp::Reverse(c.risk(tick)), c.towns));
        for camp in passes {
            let ids = camp.towns;
            let ix = ids.map(|id| book.members.iter().position(|m| m.id == id).unwrap());
            let b = &mut camp.border;
            let old = (b.control, b.pact);
            let open = ix.iter().all(|&i| policies[i].0);
            let agree = open
                && [0, 1].iter().all(|&s| {
                    let i = ix[s];
                    policies[i].1.pact
                        && pool[i] > 0
                        && !book.members[i].government.sanctions(ids[1 - s])
                });
            b.pact = agree;
            b.troops = ix.map(|i| {
                let n = if open && (policies[i].1.claims || agree) {
                    pool[i].min(3)
                } else {
                    0
                };
                pool[i] -= n;
                n
            });
            let claims = [0, 1].map(|s| b.troops[s] > 0 && policies[ix[s]].1.claims);
            let power = [0, 1].map(|s| b.troops[s] + policies[ix[s]].2);
            b.settle(claims, power);
            if old != (b.control, b.pact) {
                let dispute = b.control == Control::Disputed;
                if dispute {
                    b.disputes = b.disputes.saturating_add(1);
                }
                for s in [0, 1] {
                    let g = &mut book.members[ix[s]].government;
                    let peer = ids[1 - s];
                    if dispute && g.enabled {
                        let r = g.ties.entry(peer).or_default();
                        r.trust = r
                            .trust
                            .saturating_sub(5)
                            .max(if r.alliance { 30 } else { 0 });
                    }
                    g.record(
                        tick / DAY,
                        format!(
                            "Map {peer} / pass {:?} / defense pact {}",
                            b.control, b.pact
                        ),
                    );
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn muster_settlement_holds_until_withdrawal() {
        let mut b = Border::default();
        for _ in 0..10 {
            b.settle([true, true], [3, 2]);
        }
        assert_eq!(b.control, Control::First);
        b.settle([true, false], [2, 0]);
        b.settle([true, true], [2, 2]);
        assert_eq!(b.control, Control::Disputed);
    }
    #[test]
    fn muster_rival_claims_and_defense_pact() -> Result<(), String> {
        let (mut w, mut live, _) = trade::tests::security_fixture()?;
        w.step(&mut live);
        for c in [&mut live, w.towns[0].as_mut().unwrap()] {
            c.muster_policy(Muster::Budget);
            c.muster_policy(Muster::Claims);
            c.muster_week();
        }
        w.review_borders(&live);
        assert_eq!(w.book.security.camps[0].border.control, Control::Disputed);
        let (mut w, mut live) = w.stage(&live)?.activate(0)?;
        live.muster_policy(Muster::Pact);
        w.towns[1].as_mut().unwrap().muster_policy(Muster::Pact);
        w.review_borders(&live);
        let b = &w.book.security.camps[0].border;
        assert!(b.pact && b.control == Control::Shared && b.valid());
        live.defense_action(0, DefenseAction::Threats)?;
        w.review_borders(&live);
        assert_eq!(w.book.security.camps[0].border.troops, [0, 0]);
        Ok(())
    }
}
