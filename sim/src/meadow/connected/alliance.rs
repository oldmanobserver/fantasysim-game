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
impl City {
    pub fn customs_closed(&self) -> bool {
        self.world.trade.closed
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
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regional {
    pub pending: bool,
    pub since: u64,
}
impl Regional {
    pub fn commitment_days(self, tick: u64) -> u64 {
        if self.active() {
            self.since
                .saturating_add(84 * DAY)
                .saturating_sub(tick)
                .div_ceil(DAY)
        } else {
            0
        }
    }
    pub fn active(self) -> bool {
        self.since != 0
    }
    pub(super) fn valid(self, tick: u64) -> bool {
        if self.active() {
            !self.pending
                && self.since >= 14 * DAY
                && self.since <= tick
                && self.since.is_multiple_of(7 * DAY)
        } else {
            !self.pending || tick >= 7 * DAY
        }
    }
}
pub fn shared_watch(members: &[Member], ids: [u64; 2]) -> bool {
    members.iter().any(|m| {
        !ids.contains(&m.id)
            && ids
                .iter()
                .all(|&id| m.government.relation(id).regional.active())
    })
}
impl Realm {
    // Rank a single pre-vote snapshot so earlier pairs cannot influence later votes.
    pub fn alliance_choices(&self, live: &City) -> Vec<Vec<u64>> {
        let tick = self.book.tick;
        let members = &self.book.members;
        let mut ranks = vec![Vec::new(); members.len()];
        for i in 0..members.len() {
            for j in i + 1..members.len() {
                let ids = [members[i].id, members[j].id];
                let camp = self.book.security.camps.iter().find(|c| c.towns == ids);
                if camp.is_some_and(|c| {
                    c.border.contesting
                        || c.border.truce_until > tick && c.border.peace.until <= tick
                }) {
                    continue;
                }
                let risk = if [i, j].iter().all(|&n| self.town(live, n).threats_enabled()) {
                    camp.map_or(0, |c| c.risk(tick))
                } else {
                    0
                };
                let mut scores = [0; 2];
                let eligible = [(i, j), (j, i)].iter().enumerate().all(|(s, &(a, b))| {
                    let g = &members[a].government;
                    let peer = members[b].id;
                    let r = g.relation(peer);
                    let vote = g.outlook(peer, tick, risk, self.town(live, a).customs_closed());
                    let mutual = r.memory.mutual(tick);
                    let interest = match g.mandate {
                        Mandate::Care => 2 * risk,
                        Mandate::Trade => 16 * u8::from(mutual),
                        Mandate::Work => {
                            16 * u8::from(
                                members[a].frontier.plan.specialty
                                    != members[b].frontier.plan.specialty,
                            )
                        }
                    };
                    scores[s] = u16::from(vote.score)
                        + u16::from(interest)
                        + 12 * u16::from(r.alliance)
                        + 14 * u16::from(r.regional.active())
                        + 200 * u16::from(r.regional.commitment_days(tick) > 0)
                        + 4 * u16::from(r.regional.pending);
                    vote.blocker.is_none()
                        && if r.regional.active() {
                            vote.score >= 25
                        } else {
                            vote.consents() && (mutual || risk >= 3 || r.alliance)
                        }
                });
                if eligible {
                    ranks[i].push((std::cmp::Reverse(scores[0]), ids[1]));
                    ranks[j].push((std::cmp::Reverse(scores[1]), ids[0]));
                }
            }
        }
        ranks
            .into_iter()
            .zip(members)
            .map(|(mut peers, m)| {
                peers.sort_unstable();
                let slots = if m
                    .government
                    .leader
                    .is_some_and(|g| g.temper() == Temper::Envoy)
                {
                    3
                } else {
                    2
                };
                // An outgoing Envoy cannot cancel a signed commitment by
                // taking the extra slot away. All eligibility checks still apply.
                let retained = peers
                    .iter()
                    .filter(|(_, id)| m.government.relation(*id).regional.commitment_days(tick) > 0)
                    .count();
                peers
                    .into_iter()
                    .take(slots.max(retained))
                    .map(|(_, id)| id)
                    .collect()
            })
            .collect()
    }
    pub(super) fn regional_review(&mut self, live: &City) {
        let choices = self.alliance_choices(live);
        let tick = self.book.tick;
        let members = &mut self.book.members;
        for i in 0..members.len() {
            for j in i + 1..members.len() {
                let ids = [members[i].id, members[j].id];
                let prev = members[i].government.relation(ids[1]).regional;
                let support = choices[i].contains(&ids[1]) && choices[j].contains(&ids[0]);
                let next = if !support {
                    Regional::default()
                } else if prev.active() {
                    prev
                } else if prev.pending {
                    Regional {
                        pending: false,
                        since: tick,
                    }
                } else {
                    Regional {
                        pending: true,
                        since: 0,
                    }
                };
                if next == prev {
                    continue;
                }
                for (a, b) in [(i, j), (j, i)] {
                    let peer = members[b].id;
                    let g = &mut members[a].government;
                    g.ties.entry(peer).or_default().regional = next;
                    if next.active() != prev.active() {
                        let action = if next.active() { "joined" } else { "ended" };
                        g.record(
                            tick / DAY,
                            format!("Regional alliance {action} / Map {peer}"),
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn alliance_priorities_reward_trade_and_respect_sanctions() -> Result<(), String> {
    let mut realm = Realm::create(121);
    for _ in 0..4 {
        realm.add(trade::tests::village(), None)?;
    }
    let (mut w, c) = realm.activate(0)?;
    w.book.tick = 7 * DAY;
    for m in &mut w.book.members {
        let g = &mut m.government;
        g.enabled = true;
        g.elected = Some(7);
        for id in 1..=4 {
            if id == m.id {
                continue;
            }
            let r = g.ties.entry(id).or_default();
            r.trust = 50;
            r.memory.import = DAY;
            r.memory.export = DAY;
        }
    }
    assert_eq!(w.alliance_choices(&c)[0], vec![2, 3]);
    w.book.tick = 14 * DAY;
    for (a, b) in [(0, 4), (3, 1)] {
        let r = w.book.members[a].government.ties.get_mut(&b).unwrap();
        r.regional.since = 14 * DAY;
        r.trust = 10;
    }
    assert_eq!(w.alliance_choices(&c)[0], vec![4, 2]);
    w.book.tick = 98 * DAY;
    for m in &mut w.book.members {
        for r in m.government.ties.values_mut() {
            r.memory.import = w.book.tick;
            r.memory.export = w.book.tick;
        }
    }
    assert_eq!(w.alliance_choices(&c)[0], vec![2, 3]);
    for (a, b) in [(0, 4), (3, 1)] {
        let r = w.book.members[a].government.ties.get_mut(&b).unwrap();
        r.regional = Regional::default();
        r.trust = 50;
    }
    w.book.members[0]
        .government
        .ties
        .get_mut(&4)
        .unwrap()
        .alliance = true;
    assert_eq!(w.alliance_choices(&c)[0], vec![4, 2]);
    w.book.members[3]
        .government
        .ties
        .get_mut(&1)
        .unwrap()
        .grievance = 3;
    w.regional_review(&c);
    assert!(w.book.members[0].government.relation(2).regional.pending);
    assert!(!w.book.members[0].government.relation(4).regional.pending);
    Ok(())
}
#[test]
fn alliance_three_towns_share_watch_and_withdraw() -> Result<(), String> {
    let (mut w, mut c, _) = trade::tests::security_fixture()?;
    w.add(c.clone(), None)?;
    for m in &mut w.book.members {
        m.government.enabled = true;
    }
    w.step(&mut c);
    let mut shipment = w.book.lines[0].clone();
    shipment.load.as_mut().unwrap().elapsed = 360;
    for (i, j) in [(0, 3), (1, 3), (2, 1), (2, 2)] {
        let r = w.book.members[i].government.ties.entry(j).or_default();
        r.trust = 45;
        r.memory.import = 1;
        r.memory.export = 1;
    }
    for _ in 1..7 * DAY {
        w.step(&mut c);
    }
    assert!(w.book.members[0].government.relation(3).regional.pending);
    let (mut w, mut c) = w.stage(&c)?.activate(2)?;
    for _ in 0..7 * DAY {
        w.step(&mut c);
    }
    assert!(shared_watch(&w.book.members, [1, 2]));
    assert!(w.book.valid_relations());
    let mut broken = w.stage(&c)?;
    broken.book.members[0]
        .government
        .ties
        .get_mut(&3)
        .unwrap()
        .regional = Regional::default();
    assert!(!broken.book.valid_relations());
    // Replay one crossing with identical cargo, exposure and camp strength.
    let losses = |w: &Realm| {
        let mut security = w.book.security.clone();
        security.camps[0].strength = 5;
        security.camps[0].last = w.book.tick;
        let mut buyer = w.town(&c, 1).clone();
        let mut line = shipment.clone();
        security.crossing(
            &mut line,
            w.town(&c, 0),
            &mut buyer,
            w.book.tick,
            &w.book.members,
        );
        line.load.unwrap().stolen
    };
    let guarded = losses(&w);
    w.toggle_government();
    let alone = losses(&w);
    eprintln!("Common watch lost {guarded} grain vs {alone} after withdrawal");
    assert!(guarded < alone);
    assert!(!shared_watch(&w.book.members, [1, 2]));
    w.stage(&c)?;
    Ok(())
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
fn alliance_threat_and_grievance_change_vote() {
    let mut g = Government {
        enabled: true,
        elected: Some(7),
        ..Default::default()
    };
    g.ties.entry(2).or_default().trust = 22;
    assert!(!g.outlook(2, 7 * DAY, 0, false).consents());
    assert!(g.outlook(2, 7 * DAY, 3, false).consents());
    g.ties.get_mut(&2).unwrap().memory.resent(7 * DAY, 10);
    assert!(!g.outlook(2, 7 * DAY, 3, false).consents());
    assert!(g.outlook(2, 42 * DAY, 3, false).consents());
    g.ties.get_mut(&2).unwrap().grievance = 3;
    assert_eq!(g.outlook(2, 42 * DAY, 3, false).blocker, Some("Sanctions"));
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
