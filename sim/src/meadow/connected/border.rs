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
    #[serde(default)]
    pub peace: Peace,
    pub control: Control,
    pub troops: [u8; 2],
    pub disputed_days: u8,
    pub pact: bool,
    pub disputes: u64,
    #[serde(default)]
    pub battles: u64,
    #[serde(default)]
    pub truce_until: u64,
    #[serde(default)]
    pub contesting: bool,
    #[serde(default)]
    pub campaign: Campaign,
    #[serde(default)]
    pub shortage: [Shortage; 2],
    #[serde(default)]
    pub columns: [Option<Column>; 2],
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
// Stable for a given pass and day, including after switching maps.
// Allies and veterans can cross-check reports before committing.
fn scout(ids: [u64; 2], tick: u64, risk: u8, informed: bool) -> u8 {
    let mut seed = (tick / DAY) ^ ids[0].rotate_left(19) ^ ids[1].rotate_left(41);
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d049bb133111eb);
    let error = match seed % 12 {
        0 if !informed => -2,
        1 if !informed => 2,
        2 | 3 => -1,
        4 | 5 => 1,
        _ => 0,
    };
    risk.saturating_add_signed(error).clamp(1, 10)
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
        self.peace.weariness.iter().all(|&n| n <= 100)
            && self.columns.iter().flatten().all(Column::valid)
            && self.troops.iter().all(|&n| n <= 3)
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
        let closed: Vec<_> = (0..self.book.members.len())
            .map(|i| self.town(live, i).world.trade.closed)
            .collect();
        let mut pool: Vec<_> = policies
            .iter()
            .map(|(_, m, _)| m.ready.saturating_sub(1))
            .collect();
        let book = &mut self.book;
        let tick = book.tick;
        for camp in &book.security.camps {
            for (s, unit) in camp.border.columns.iter().enumerate() {
                if let Some(unit) = unit {
                    let i = book
                        .members
                        .iter()
                        .position(|m| m.id == camp.towns[s])
                        .unwrap();
                    pool[i] = pool[i].saturating_sub(unit.count);
                }
            }
        }
        let mut passes: Vec<_> = book.security.camps.iter_mut().collect();
        passes.sort_by_key(|c| {
            let protected = c.until.max(c.border.campaign.secured_until) > tick;
            (
                protected,
                std::cmp::Reverse(c.risk(tick)),
                std::cmp::Reverse(c.raids),
                c.towns,
            )
        });
        for camp in passes {
            let ids = camp.towns;
            let ix = ids.map(|id| book.members.iter().position(|m| m.id == id).unwrap());
            let risk = camp.risk(tick);
            let b = &mut camp.border;
            let target =
                risk >= 3 && tick >= b.campaign.regroup_until.max(b.campaign.secured_until);
            let old = (b.control, b.pact);
            b.peace.review_mood(b.contesting, b.shortage);
            if b.peace.until != 0 && b.peace.until == tick && b.peace.lapses < b.peace.signed {
                let danger = if ix.iter().all(|&i| policies[i].0) {
                    risk
                } else {
                    0
                };
                let votes = [0, 1].map(|s| {
                    book.members[ix[s]]
                        .government
                        .outlook(ids[1 - s], tick, danger, closed[ix[s]])
                });
                b.peace.renew(tick, votes, ix, &mut book.members);
            }
            b.peace.talks(tick, b.battles, ix, &mut book.members);
            let peace = b.peace.until > tick;
            if peace {
                b.peace.rebuild(tick, ids, ix, &mut self.towns, live);
                b.peace.weariness = b.peace.weariness.map(|n| n.saturating_sub(2));
            }
            let open = ix.iter().all(|&i| policies[i].0);
            let available = [0, 1].map(|s| {
                b.columns[s].as_ref().map_or(pool[ix[s]], |u| {
                    if u.returning || u.count >= policies[ix[s]].1.ready {
                        0
                    } else {
                        u.count
                    }
                })
            });
            let agree = open
                && [0, 1].iter().all(|&s| {
                    let i = ix[s];
                    policies[i].1.pact
                        && available[s] > 0
                        && !book.members[i].government.sanctions(ids[1 - s])
                });
            b.pact = agree;
            b.troops = [0, 1].map(|s| {
                let i = ix[s];
                let n = if open
                    && (policies[i].1.claims || agree || (target && policies[i].1.campaign))
                {
                    available[s].min(3)
                } else {
                    0
                };
                if b.columns[s].is_none() {
                    pool[i] -= n;
                }
                n
            });
            let claims = [0, 1].map(|s| b.troops[s] > 0 && policies[ix[s]].1.claims);
            let power = [0, 1].map(|s| b.troops[s] + policies[ix[s]].2);
            let allied = book.members[ix[0]]
                .government
                .relation(ids[1])
                .regional
                .active();
            if (peace || allied) && claims == [true, true] {
                b.disputed_days = 0;
                b.control = Control::Shared;
            } else {
                b.settle(claims, power);
                if !agree && tick < b.truce_until && claims == [true, true] {
                    if let Some(id) = b.peace.victor {
                        b.control = if ids[0] == id {
                            Control::First
                        } else {
                            Control::Second
                        };
                        b.disputed_days = 3;
                    }
                }
            }

            let clash = claims == [true, true]
                && !agree
                && !peace
                && !allied
                && b.peace.proposer.is_none()
                && tick >= b.truce_until
                && ix.iter().all(|&i| policies[i].1.contest);
            if clash != b.contesting {
                for unit in b.columns.iter_mut().flatten() {
                    unit.returning = true;
                }
            }
            b.contesting = clash;
            let forces = [0, 1].map(|s| {
                let delegated = &book.members[ix[s]].government;
                if clash
                    || target
                        && policies[ix[s]].1.campaign
                        && (camp.until <= tick || !delegated.enabled || delegated.elected.is_none())
                {
                    b.troops[s]
                } else {
                    0
                }
            });
            let mut arrived = [0; 2];
            b.shortage = [Shortage::None; 2];
            let preferred = usize::from(forces[1] > forces[0]);
            for s in [preferred, 1 - preferred] {
                if forces[s] == 0
                    || (!clash
                        && !agree
                        && s != preferred
                        && b.columns[preferred].as_ref().is_some_and(|u| !u.returning))
                {
                    if let Some(u) = &mut b.columns[s] {
                        u.returning = true;
                    }
                    continue;
                }
                let town = self.towns[ix[s]].as_mut().unwrap_or(live);
                match b.deploy(s, town, forces[s]) {
                    Ok(n) => arrived[s] = n,
                    Err(reason) => {
                        b.shortage[s] = reason;
                        if let Some(u) = &mut b.columns[s] {
                            u.returning = true;
                        }
                    }
                }
            }
            if clash {
                let fight = !arrived.contains(&0);
                if fight || b.shortage != [Shortage::None; 2] {
                    for u in b.columns.iter_mut().flatten() {
                        u.returning = true;
                    }
                    b.contesting = false;
                }
                if fight {
                    b.battles = b.battles.saturating_add(1);
                    b.peace.victor =
                        (power[0] != power[1]).then_some(ids[usize::from(power[1] > power[0])]);
                    b.peace.damaged = [None; 2];
                    b.truce_until = tick.saturating_add(7 * DAY);
                    for s in [0, 1] {
                        let town = self.towns[ix[s]].as_mut().unwrap_or(live);
                        let peer = ids[1 - s];
                        b.peace.battle(s, power[s] <= power[1 - s], town);
                        book.members[ix[s]]
                            .government
                            .ties
                            .entry(peer)
                            .or_default()
                            .memory
                            .resent(tick, if power[s] <= power[1 - s] { 18 } else { 10 });
                        if power[s] < power[1 - s] {
                            let member = &mut book.members[ix[s]];
                            if let Some(anchor) = member.disrupt(tick) {
                                b.peace.damaged[s] = Some(anchor);
                                member.government.record(
                                    tick / DAY,
                                    format!("Pass {peer} / Outpost {anchor} cut off for 7 days"),
                                );
                            }
                        }
                        let outcome = if power[s] <= power[1 - s] {
                            town.battle_wound().map_or("Withdrew".to_string(), |id| {
                                format!("Resident {id} wounded")
                            })
                        } else {
                            "Held ground".into()
                        };
                        book.members[ix[s]]
                            .government
                            .record(tick / DAY, format!("Map {peer} / Border clash / {outcome}"));
                    }
                }
                arrived = [0; 2];
            }
            let forces = arrived;
            let lead = usize::from(forces[1] > forces[0]);
            let force = if agree {
                forces.iter().sum()
            } else {
                forces[lead]
            };
            let leader = (force > 0).then_some(ids[lead]);
            // Only provisioned troops physically at the pass can screen freight.
            // Joint operations need consent from every contributing council.
            let estimate = scout(ids, tick, risk, allied || b.campaign.defeats > 0);
            let deciding = force > 0
                && b.campaign.side != leader
                && [0, 1].iter().all(|&s| {
                    let g = &book.members[ix[s]].government;
                    forces[s] == 0 || g.enabled && g.elected.is_some()
                });
            if deciding && force * 2 >= estimate {
                for s in [0, 1] {
                    if forces[s] > 0 {
                        book.members[ix[s]].government.record(
                            tick / DAY,
                            format!(
                                "Map {} / Attack / {force} troops vs estimate {estimate}",
                                ids[1 - s]
                            ),
                        );
                    }
                }
            }
            if deciding && force * 2 < estimate {
                b.campaign.days = 0;
                b.campaign.side = None;
                let watch = allied
                    && ix.iter().all(|&i| !closed[i])
                    && ix.iter().all(|&i| book.members[i].government.enabled);
                let days = 2 + u64::from(watch) + u64::from(b.campaign.defeats > 0);
                camp.until = camp.until.max(tick + days * DAY);
                camp.patrols = camp.patrols.saturating_add(1);
                camp.strength = risk.saturating_sub(force);
                camp.last = tick;
                for unit in b.columns.iter_mut().flatten() {
                    unit.returning = true;
                }
                for s in [0, 1] {
                    book.members[ix[s]].government.record(
                        tick / DAY,
                        format!(
                            "Map {} / Patrol {days} days / {force} troops vs estimate {estimate}",
                            ids[1 - s]
                        ),
                    );
                }
            } else if let Some(result) = b.campaign.march(tick, risk, leader, force) {
                for u in b.columns.iter_mut().flatten() {
                    u.returning = true;
                }
                if b.campaign.secured_until > tick {
                    camp.strength = 0;
                    camp.last = tick;
                }
                for s in [0, 1] {
                    let peer = ids[1 - s];
                    if forces[s] > 0 && (b.campaign.regroup_until > tick || risk >= force * 2) {
                        let town = self.towns[ix[s]].as_mut().unwrap_or(live);
                        if let Some(id) = town.battle_wound() {
                            book.members[ix[s]]
                                .government
                                .record(tick / DAY, format!("Map {peer} / Resident {id} wounded"));
                        }
                    }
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
    fn muster_closed_gate_stalls_then_recall() -> Result<(), String> {
        let (mut realm, mut live, _) = trade::tests::security_fixture()?;
        realm.step(&mut live);
        live.world.economy.spares = 10;
        live.muster_policy(Muster::Budget);
        live.muster_policy(Muster::Campaign);
        live.muster_week();
        realm.book.security.camps[0].strength = 4;
        realm.review_borders(&mut live);
        for _ in 0..32 {
            realm.move_columns(&live);
        }
        live.world.trade.closed = true;
        realm.move_columns(&live);
        let unit = realm.book.security.camps[0].border.columns[1]
            .as_ref()
            .unwrap();
        assert!(unit.blocked && unit.progress == 32);
        realm.review_borders(&mut live);
        for _ in 0..32 {
            realm.move_columns(&live);
        }
        assert!(realm.book.security.camps[0].border.columns[1].is_none());
        assert_eq!(live.world.wilds.militia.equipment, 2);
        Ok(())
    }
    #[test]
    fn muster_reparations_and_reconstruction() -> Result<(), String> {
        let (mut w, mut c, _) = trade::tests::security_fixture()?;
        w.step(&mut c);
        let b = &mut w.book.security.camps[0].border;
        b.battles = 2;
        b.peace.victor = Some(1);
        b.peace.weariness = [50, 70];
        w.review_borders(&mut c);
        for _ in 0..DAY {
            w.step(&mut c);
        }
        let b = &w.book.security.camps[0].border;
        // The first regular review precedes the response by one tick in this fixture.
        assert_eq!(b.peace.paid, 0);
        for _ in 0..DAY {
            w.step(&mut c);
        }
        let p = &w.book.security.camps[0].border.peace;
        assert_eq!((p.paid, p.relief, p.recipient), (8, [6, 6], Some(1)));
        assert!(c.valid_finance() && w.town(&c, 0).valid_finance());
        let (mut w, mut c) = w.stage(&c)?.activate(0)?;
        w.review_borders(&mut c);
        assert_eq!(w.book.security.camps[0].border.peace.paid, 8);
        for _ in 0..22 * DAY {
            w.step(&mut c);
        }
        let p = &w.book.security.camps[0].border.peace;
        assert_eq!((p.paid, p.relief, p.rounds), (32, [24, 24], 4));
        w.stage(&c)?;
        Ok(())
    }
    #[test]
    fn muster_negotiation_rejection_then_acceptance() -> Result<(), String> {
        let (mut w, mut c, _) = trade::tests::security_fixture()?;
        w.step(&mut c);
        let b = &mut w.book.security.camps[0].border;
        b.battles = 2;
        b.peace.weariness = [60, 10];
        for _ in 1..DAY {
            w.step(&mut c);
        }
        assert_eq!(w.book.security.camps[0].border.peace.proposer, Some(1));
        let (mut w, mut c) = w.stage(&c)?.activate(0)?;
        for _ in 0..DAY {
            w.step(&mut c);
        }
        let b = &mut w.book.security.camps[0].border;
        assert_eq!(b.peace.rejected, 1);
        assert_eq!(b.peace.until, 0);
        b.battles += 1;
        b.peace.weariness = [70, 50];
        for _ in 0..2 * DAY {
            w.step(&mut c);
        }
        let b = &w.book.security.camps[0].border;
        assert_eq!(b.peace.signed, 1);
        assert_eq!(b.peace.until, w.book.tick + 28 * DAY);
        w.stage(&c)?;
        w.book.security.camps[0].border.peace.until += 1;
        assert!(w.stage(&c).is_err());
        Ok(())
    }
    fn contested_pair() -> Result<(Realm, City), String> {
        let (mut realm, mut live, _) = trade::tests::security_fixture()?;
        for c in [&mut live, realm.towns[0].as_mut().unwrap()] {
            let shop = trade::market(c).unwrap();
            let e = &mut c.world.economy;
            e.spares = 100;
            *e.stock.get_mut(&shop).unwrap() += 900;
            e.produced += 900;
            for order in [Muster::Budget, Muster::Claims, Muster::Contest] {
                c.muster_policy(order);
            }
        }
        Ok((realm, live))
    }
    #[test]
    fn muster_unequal_armies_honor_then_outlive_accord() -> Result<(), String> {
        let (mut realm, mut live) = contested_pair()?;
        live.muster_policy(Muster::Budget);
        for _ in 0..20 * DAY {
            realm.step(&mut live);
        }
        let b = &realm.book.security.camps[0].border;
        let expiry = b.peace.until;
        let clashes = b.battles;
        assert_eq!(b.peace.recipient, Some(2));
        assert!(expiry > realm.book.tick);
        let (mut realm, mut live) = realm.stage(&live)?.activate(0)?;
        while realm.book.tick + 1 < expiry {
            realm.step(&mut live);
        }
        let b = &realm.book.security.camps[0].border;
        assert_eq!(b.battles, clashes);
        assert_eq!(b.peace.paid, 32);
        assert_eq!(b.peace.relief, [24, 24]);
        for _ in 0..2 * DAY {
            realm.step(&mut live);
        }
        assert!(realm.book.security.camps[0].border.battles > clashes);
        realm.stage(&live)?;
        Ok(())
    }
    #[test]
    fn muster_month_of_contested_trade() -> Result<(), String> {
        let (mut realm, mut live) = contested_pair()?;
        let mut last = 0;
        let mut battles = 0;
        for day in 1..=30 {
            for _ in 0..DAY {
                realm.step(&mut live);
            }
            let b = &realm.book.security.camps[0].border;
            if b.battles != battles {
                assert!(day >= last + 7 && b.battles == battles + 1);
                battles = b.battles;
                last = day;
            }
            if day % 5 == 0 {
                let index = 1 - realm.book.active;
                (realm, live) = realm.stage(&live)?.activate(index)?;
            }
        }
        let m = &live.world.wilds.militia;
        assert_eq!(realm.book.security.camps[0].border.peace.signed, 1);
        assert_eq!(battles, 2);
        eprintln!(
            "30 days / {battles} clashes / {} local wounds / {} tools / {} grain",
            m.casualties, m.equipment, m.rations
        );
        assert!(
            battles >= 2 && m.casualties > 0 && m.rations >= m.equipment && m.equipment >= battles
        );
        Ok(())
    }
    #[test]
    fn muster_border_clash_recovery_and_truce() -> Result<(), String> {
        let (mut w, mut live, _) = trade::tests::security_fixture()?;
        w.step(&mut live);
        for c in [&mut live, w.towns[0].as_mut().unwrap()] {
            c.world.economy.spares = 20;
            c.muster_policy(Muster::Budget);
            c.muster_policy(Muster::Claims);
            c.muster_week();
        }
        live.muster_policy(Muster::Contest);
        w.review_borders(&mut live);
        assert!(!w.book.security.camps[0].border.contesting);
        w.towns[0].as_mut().unwrap().muster_policy(Muster::Contest);
        for _ in 1..2 * DAY {
            w.step(&mut live);
        }
        let b = &w.book.security.camps[0].border;
        assert_eq!(b.battles, 1);
        assert!(b.truce_until > w.book.tick);
        let id = *live.world.wilds.militia.wounded.keys().next().unwrap();
        assert!(live.on_duty(id));
        let (mut w, mut live) = w.stage(&live)?.activate(1)?;
        live.muster_policy(Muster::Contest);
        for _ in 0..8 * DAY {
            w.step(&mut live);
        }
        assert!(!live.recovering(id));
        assert_eq!(w.book.security.camps[0].border.battles, 1);
        w.stage(&live)?;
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
        for _ in 0..60 {
            realm.step(&mut buyer);
        }
        let b = &realm.book.security.camps[0].border;
        assert_eq!(b.campaign.days, 0);
        assert_eq!(b.columns[0].as_ref().unwrap().progress, 60);
        let (mut switched, mut seller) = realm.stage(&buyer)?.activate(0)?;
        for _ in 0..3 * DAY {
            realm.step(&mut buyer);
            switched.step(&mut seller);
        }
        let camp = &realm.book.security.camps[0];
        assert_eq!(camp.border.campaign.wins, 1);
        assert_eq!(camp.border.campaign.secured_until, 18 * DAY);
        assert_eq!(
            serde_json::to_vec(camp).unwrap(),
            serde_json::to_vec(&switched.book.security.camps[0]).unwrap()
        );
        switched.stage(&seller)?;
        switched.book.security.camps[0]
            .border
            .campaign
            .secured_until += DAY;
        assert!(switched.stage(&seller).is_err());
        Ok(())
    }
    #[test]
    fn muster_scout_reports_and_real_outcome() {
        let mut campaign = Campaign::default();
        let mut underestimated = false;
        for day in 1..=90 {
            let report = scout([1, 2], day * DAY, 6, false);
            assert_eq!(report, scout([1, 2], day * DAY, 6, false));
            assert!(scout([1, 2], day * DAY, 6, true).abs_diff(6) <= 1);
            underestimated |= report == 4;
        }
        assert!(underestimated);
        for day in 1..=3 {
            campaign.march(day * DAY, 6, Some(1), 2);
        }
        assert_eq!(campaign.defeats, 1);
    }
    #[test]
    fn muster_elected_patrol_requires_arrival() -> Result<(), String> {
        let (mut w, mut live, _) = trade::tests::security_fixture()?;
        w.step(&mut live);
        for m in &mut w.book.members {
            m.government.enabled = true;
            m.government.elected = Some(7);
        }
        live.muster_policy(Muster::Budget);
        live.muster_policy(Muster::Campaign);
        live.world.economy.spares = 40;
        live.muster_week();
        w.book.tick = 7 * DAY;
        w.book.security.camps[0].strength = 10;
        w.review_borders(&mut live);
        assert_eq!(w.book.security.camps[0].patrols, 0);
        for _ in 0..DAY {
            w.move_columns(&live);
        }
        w.book.tick += DAY;
        w.review_borders(&mut live);
        let camp = &w.book.security.camps[0];
        assert_eq!(camp.patrols, 1);
        assert_eq!(camp.until, 10 * DAY);
        assert_eq!(camp.border.campaign.defeats, 0);
        assert!(camp.border.columns.iter().flatten().any(|u| u.returning));
        assert!(w.book.valid_security());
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
        for _ in 0..4 {
            w.review_borders(&mut live);
            for _ in 0..DAY {
                w.move_columns(&live);
            }
        }
        let camp = &w.book.security.camps[0];
        assert_eq!(camp.border.campaign.defeats, 1);
        w.book.tick = camp.border.campaign.regroup_until;
        live.muster_policy(Muster::Pact);
        w.towns[0].as_mut().unwrap().muster_policy(Muster::Pact);
        for _ in 0..4 {
            w.review_borders(&mut live);
            for _ in 0..DAY {
                w.move_columns(&live);
            }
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
