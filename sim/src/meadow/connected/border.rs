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
    #[serde(default)]
    pub campaign: Campaign,
    #[serde(default)]
    pub shortage: [Shortage; 2],
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub days: u8,
    pub side: Option<u64>,
    pub wins: u64,
    pub defeats: u64,
    pub secured_until: u64,
    pub regroup_until: u64,
}
impl Campaign {
    pub(super) fn valid(&self, tick: u64, ids: [u64; 2]) -> bool {
        self.days < 3
            && self.side.is_some() == (self.days > 0)
            && self.side.is_none_or(|id| ids.contains(&id))
            && self.secured_until <= tick.saturating_add(14 * DAY)
            && self.regroup_until <= tick.saturating_add(7 * DAY)
            && (self.secured_until == 0 || self.wins > 0)
            && (self.regroup_until == 0 || self.defeats > 0)
            && (self.secured_until <= tick || self.regroup_until <= tick)
            && (self.days == 0 || self.secured_until.max(self.regroup_until) <= tick)
    }
    fn march(
        &mut self,
        tick: u64,
        risk: u8,
        leader: Option<u64>,
        force: u8,
    ) -> Option<&'static str> {
        if self.side != leader {
            self.side = leader;
            self.days = 0;
        }
        leader?;
        self.days += 1;
        if self.days < 3 {
            return None;
        }
        self.side = None;
        self.days = 0;
        if force * 2 >= risk {
            self.wins = self.wins.saturating_add(1);
            self.secured_until = tick.saturating_add(14 * DAY);
            Some("Stronghold cleared")
        } else {
            self.defeats = self.defeats.saturating_add(1);
            self.regroup_until = tick.saturating_add(7 * DAY);
            Some("Militia repulsed")
        }
    }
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
    pub(super) fn review_borders(&mut self, live: &mut City) {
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
            let risk = camp.risk(tick);
            let b = &mut camp.border;
            let target =
                risk >= 3 && tick >= b.campaign.regroup_until.max(b.campaign.secured_until);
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
                let n = if open
                    && (policies[i].1.claims || agree || (target && policies[i].1.campaign))
                {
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
            let forces = [0, 1].map(|s| {
                if target && policies[ix[s]].1.campaign {
                    b.troops[s]
                } else {
                    0
                }
            });
            let mut forces = forces;
            b.shortage = [Shortage::None; 2];
            let preferred = usize::from(forces[1] > forces[0]);
            for s in [preferred, 1 - preferred] {
                if forces[s] == 0 {
                    continue;
                }
                if !agree && s != preferred && forces[preferred] > 0 {
                    forces[s] = 0;
                    continue;
                }
                let town = self.towns[ix[s]].as_mut().unwrap_or(live);
                if let Err(reason) = town.provision(forces[s], b.campaign.days == 0) {
                    b.shortage[s] = reason;
                    forces[s] = 0;
                }
            }
            let lead = usize::from(forces[1] > forces[0]);
            let force = if agree {
                forces.iter().sum()
            } else {
                forces[lead]
            };
            let leader = (force > 0).then_some(ids[lead]);
            if let Some(result) = b.campaign.march(tick, risk, leader, force) {
                if b.campaign.secured_until > tick {
                    camp.strength = 0;
                    camp.last = tick;
                }
                for s in [0, 1] {
                    let peer = ids[1 - s];
                    book.members[ix[s]].government.record(
                        tick / DAY,
                        format!("Map {peer} / {result} / {force} troops"),
                    );
                }
            }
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
    fn muster_prioritizes_danger_without_double_counting() -> Result<(), String> {
        let (mut w, mut live, _) = trade::tests::security_fixture()?;
        w.add(live.clone(), None)?;
        w.step(&mut live);
        for c in w
            .towns
            .iter_mut()
            .flatten()
            .chain(std::iter::once(&mut live))
        {
            c.muster_policy(Muster::Budget);
            c.muster_policy(Muster::Pact);
            c.muster_policy(Muster::Claims);
            c.world.economy.spares = 40;
            c.muster_week();
        }
        let mut next = w.book.security.camps[0].clone();
        next.towns = [2, 3];
        next.strength = 9;
        w.book.security.camps.push(next);
        w.review_borders(&mut live);
        assert_eq!(w.book.security.camps[0].border.troops[1], 0);
        assert_eq!(w.book.security.camps[1].border.troops, [2, 2]);
        assert!(w.book.security.camps[1].border.pact);
        let gov = &mut w.book.members[2].government;
        gov.enabled = true;
        gov.ties.entry(2).or_default().grievance = 3;
        w.review_borders(&mut live);
        assert!(!w.book.security.camps[1].border.pact);
        assert_eq!(w.book.security.camps[1].border.control, Control::Disputed);
        Ok(())
    }
    #[test]
    fn muster_replay_across_maps() -> Result<(), String> {
        let (mut realm, mut buyer, _) = trade::tests::security_fixture()?;
        for city in [&mut buyer, realm.towns[0].as_mut().unwrap()] {
            for order in [Muster::Budget, Muster::Pact, Muster::Campaign] {
                city.muster_policy(order);
            }
            city.world.economy.spares = 40;
            city.muster_week();
        }
        for _ in 1..DAY {
            realm.step(&mut buyer);
        }
        realm.book.security.camps[0].strength = 4;
        realm.step(&mut buyer);
        assert_eq!(realm.book.security.camps[0].border.campaign.days, 1);
        let (mut switched, mut seller) = realm.stage(&buyer)?.activate(0)?;
        for _ in 0..2 * DAY {
            realm.step(&mut buyer);
            switched.step(&mut seller);
        }
        let camp = &realm.book.security.camps[0];
        assert_eq!(camp.border.campaign.wins, 1);
        assert_eq!(camp.border.campaign.secured_until, 17 * DAY);
        assert_eq!(
            serde_json::to_vec(camp).unwrap(),
            serde_json::to_vec(&switched.book.security.camps[0]).unwrap()
        );
        switched.stage(&seller)?;
        switched.book.security.camps[0]
            .border
            .campaign
            .secured_until += 1;
        assert!(switched.stage(&seller).is_err());
        Ok(())
    }
    #[test]
    fn muster_campaign_defeat_recovery_and_joint_victory() -> Result<(), String> {
        let (mut w, mut live, _) = trade::tests::security_fixture()?;
        w.step(&mut live);
        for c in [&mut live, w.towns[0].as_mut().unwrap()] {
            c.muster_policy(Muster::Budget);
            c.muster_policy(Muster::Campaign);
            c.world.economy.spares = 40;
            c.muster_week();
        }
        w.book.security.camps[0].strength = 7;
        for _ in 0..3 {
            w.review_borders(&mut live);
        }
        let camp = &w.book.security.camps[0];
        assert_eq!(camp.border.campaign.defeats, 1);
        w.book.tick = camp.border.campaign.regroup_until;
        live.muster_policy(Muster::Pact);
        w.towns[0].as_mut().unwrap().muster_policy(Muster::Pact);
        for _ in 0..3 {
            w.review_borders(&mut live);
        }
        let camp = &w.book.security.camps[0];
        assert_eq!(camp.strength, 0);
        assert_eq!(camp.border.campaign.wins, 1);
        assert!(camp.border.campaign.secured_until > w.book.tick);
        assert!(w.book.valid_security());
        Ok(())
    }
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
            c.world.economy.spares = 40;
            c.muster_week();
        }
        w.review_borders(&mut live);
        assert_eq!(w.book.security.camps[0].border.control, Control::Disputed);
        let (mut w, mut live) = w.stage(&live)?.activate(0)?;
        live.muster_policy(Muster::Pact);
        w.towns[1].as_mut().unwrap().muster_policy(Muster::Pact);
        w.review_borders(&mut live);
        let b = &w.book.security.camps[0].border;
        assert!(b.pact && b.control == Control::Shared && b.valid());
        live.defense_action(0, DefenseAction::Threats)?;
        w.review_borders(&mut live);
        assert_eq!(w.book.security.camps[0].border.troops, [0, 0]);
        Ok(())
    }
}
