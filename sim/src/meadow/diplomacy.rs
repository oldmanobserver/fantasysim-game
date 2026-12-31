//! Independent regional agreements. These cover chartered exchange only.
//! Ordinary freight continues under the customs rules at departure.
use super::*;
const REALMS: [&str; 3] = ["Amber Coast", "Green Court", "Iron League"];
const TERM: u64 = 84;
const CLAUSES: [&str; 4] = ["Trade", "Research", "Culture", "Mutual aid"];
const TERMS: [&str; 4] = [
    "+3 per selling firm, max 36",
    "Study +2 each day",
    "Culture +15 while active",
    "Up to 300 against arrears",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Next,
    Clause,
    Propose,
    Accept,
    Withdraw,
    Resolve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Deed {
    revision: u64,
    clause: usize,
    offered: u64,
    signed: Option<u64>,
    weekly: i64,
    grant: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Embassy {
    trust: u8,
    agreement: Option<Deed>,
    dispute: Option<u64>,
    net: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Event {
    Offer,
    Counter,
    Refused,
    Signed,
    Expired,
    Withdrew,
    Default,
    Award,
    Aid,
    Lapsed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diplomacy {
    realm: usize,
    clause: usize,
    revisions: u64,
    ties: [Embassy; 3],
    log: VecDeque<(u64, usize, u64, Event)>,
}
impl Default for Diplomacy {
    fn default() -> Self {
        Self {
            realm: 0,
            clause: 0,
            revisions: 0,
            ties: [70, 45, 39].map(|trust| Embassy {
                trust,
                agreement: None,
                dispute: None,
                net: 0,
            }),
            log: VecDeque::new(),
        }
    }
}
impl Diplomacy {
    fn record(&mut self, d: u64, i: usize, rev: u64, e: Event) {
        self.log.push_front((d, i, rev, e));
        self.log.truncate(32)
    }
    fn inactive(&self) -> bool {
        self.ties.iter().all(|a| a.agreement.is_none())
    }
    fn rate(&self) -> i64 {
        let favored = [0, 2, 1][self.realm] == self.clause;
        4 + if favored { 0 } else { 2 }
            + if self.ties[self.realm].trust < 50 {
                3
            } else {
                0
            }
    }
    fn trouble(&mut self, d: u64, i: usize, rev: u64, e: Event) {
        let a = &mut self.ties[i];
        a.trust = a.trust.saturating_sub(25);
        a.dispute = Some(rev);
        a.agreement = None;
        self.record(d, i, rev, e)
    }
}

impl City {
    pub fn diplomacy_action(&mut self, a: Action) -> Result<&'static str, String> {
        use self::Action::*;
        let d = self.day();
        let dip = &self.world.diplomacy;
        let i = dip.realm;
        let path = dip.clause;
        let ally = &dip.ties[i];
        let treaty = ally.agreement;
        let rate = dip.rate();
        match a {
            Propose if self.world.finance.households.is_empty() => {
                return Err("Settle residents and wait until midnight.".into())
            }
            Propose if ally.dispute.is_some() => {
                return Err("Settle the disputed deed first.".into())
            }
            Propose if treaty.is_some() => {
                return Err("Withdraw the current offer or let the treaty expire.".into())
            }
            Accept if treaty.is_none_or(|t| t.signed.is_some()) => {
                return Err("Request terms from this embassy first.".into())
            }
            Withdraw if treaty.is_none() => return Err("No terms to withdraw.".into()),
            Resolve if ally.dispute.is_none() => return Err("No disputed deed here.".into()),
            Resolve if self.world.finance.cash < 60 => {
                return Err("Restitution costs 60 crowns.".into())
            }
            _ => {}
        }
        self.checkpoint();
        let dip = &mut self.world.diplomacy;
        let f = &mut self.world.finance;
        Ok(match a {
            Next => {
                dip.realm = (i + 1) % 3;
                "Viewing a different embassy."
            }
            Clause => {
                dip.clause = (path + 1) % 4;
                "The new clause applies to your next proposal."
            }
            Propose => {
                dip.revisions += 1;
                let revision = dip.revisions;
                let trust = dip.ties[i].trust;
                if trust < 30 || (path == 3 && trust < 55) {
                    dip.record(d, i, revision, Event::Refused);
                    "Refused. Mutual aid needs 55 trust. Build trust with exchanges."
                } else {
                    let rival = (i + 1) % 3;
                    let competition = dip.ties[rival]
                        .agreement
                        .is_some_and(|t| t.signed.is_some() && t.clause == path);
                    let weekly = rate + if competition { 2 } else { 0 };
                    dip.ties[i].agreement = Some(Deed {
                        revision,
                        clause: path,
                        offered: d,
                        signed: None,
                        weekly,
                        grant: 0,
                    });
                    let counter = weekly > 6;
                    dip.record(
                        d,
                        i,
                        revision,
                        if counter {
                            Event::Counter
                        } else {
                            Event::Offer
                        },
                    );
                    if counter {
                        "Counteroffer with a higher fee. Ratify or withdraw within seven days."
                    } else {
                        "Terms offered for seven days. Ratify to begin."
                    }
                }
            }
            Accept => {
                let mut t = treaty.unwrap();
                t.signed = Some(d);
                dip.ties[i].agreement = Some(t);
                dip.record(d, i, t.revision, Event::Signed);
                if t.clause == 3 {
                    // Each neighbor distrusts an alliance with its trading rival.
                    let rival = &mut dip.ties[(i + 2) % 3];
                    rival.trust = rival.trust.saturating_sub(8).max(30);
                }
                "Signed for 84 days. Fees settle every seven days."
            }
            Withdraw => {
                let t = treaty.unwrap();
                if t.signed.is_some() {
                    dip.trouble(d, i, t.revision, Event::Withdrew);
                    "Early exit. Trust damaged and restitution due."
                } else {
                    dip.ties[i].agreement = None;
                    dip.record(d, i, t.revision, Event::Lapsed);
                    "Offer declined. No penalty."
                }
            }
            Resolve => {
                let rev = dip.ties[i].dispute.take().unwrap();
                f.cash -= 60;
                f.outside += 60;
                dip.ties[i].net -= 60;
                dip.ties[i].trust = (dip.ties[i].trust + 15).clamp(30, 100);
                dip.record(d, i, rev, Event::Award);
                "Arbitration accepted. New proposals permitted."
            }
        })
    }

    pub fn diplomacy_day(&mut self) {
        let d = self.day();
        let w = &mut self.world;
        let dip = &mut w.diplomacy;
        if dip.inactive() {
            return;
        }
        for i in 0..3 {
            let Some(mut t) = dip.ties[i].agreement else {
                continue;
            };
            let Some(start) = t.signed else {
                if d >= t.offered + 7 {
                    dip.ties[i].agreement = None;
                    dip.record(d, i, t.revision, Event::Lapsed)
                }
                continue;
            };
            let elapsed = d - start;
            if elapsed == 0 {
                continue;
            }
            let f = &mut w.finance;
            if elapsed.is_multiple_of(7) {
                let relief = if t.clause == 3 && f.arrears > 0 {
                    (300 - t.grant).min(f.arrears + t.weekly)
                } else {
                    0
                };
                if f.cash + relief < t.weekly && !f.unlimited {
                    dip.trouble(d, i, t.revision, Event::Default);
                    continue;
                }
                let fee = if f.unlimited { 0 } else { t.weekly };
                let reward = match t.clause {
                    0 if f.exports && !w.society.embargo() => {
                        3 * (f.firms.values().filter(|a| a.sales > 0).take(12).count() as i64)
                    }
                    3 if f.arrears > 0 && t.grant < 300 => {
                        let sum = relief;
                        t.grant += sum;
                        dip.ties[i].agreement = Some(t);
                        dip.record(d, i, t.revision, Event::Aid);
                        sum
                    }
                    _ => 0,
                };
                let flow = reward - fee;
                f.cash += flow;
                f.outside -= flow;
                f.clear();
                dip.ties[i].net += flow;
                dip.ties[i].trust = (dip.ties[i].trust + 1).min(100);
            }
            if t.clause == 1 {
                w.services.research = w.services.research.saturating_add(2)
            }
            if t.clause == 2 {
                w.services.culture = (w.services.culture + 15).min(100)
            }
            if elapsed >= TERM {
                dip.ties[i].agreement = None;
                dip.record(d, i, t.revision, Event::Expired)
            }
        }
    }

    pub fn trade_preview(&self) -> (&'static str, u8, usize, i64, bool) {
        let dip = &self.world.diplomacy;
        let partner = &dip.ties[dip.realm];
        let f = &self.world.finance;
        let firms = f.firms.values().filter(|a| a.sales > 0).take(12).count();
        (
            REALMS[dip.realm],
            partner.trust,
            firms,
            partner
                .agreement
                .as_ref()
                .map_or_else(|| dip.rate(), |t| t.weekly),
            f.exports && !self.world.society.embargo(),
        )
    }
    pub fn diplomacy_lines(&self) -> Vec<String> {
        let dip = &self.world.diplomacy;
        let i = dip.realm;
        let partner = &dip.ties[i];
        let mut lines = vec![format!("Alder Vale / {}", REALMS[i])];
        for (name, tie) in REALMS.iter().zip(&dip.ties) {
            let status = match tie.agreement {
                Some(t) if t.signed.is_some() => CLAUSES[t.clause],
                Some(_) => "Offer",
                None if tie.dispute.is_some() => "Dispute",
                None => "Open",
            };
            lines.push(format!("{name}  Trust {}  {status}", tie.trust))
        }
        let f = &self.world.finance;
        lines.push(format!("Cash {}  Net here {:+}", f.cash, partner.net));
        lines.push(format!(
            "{} firms   {} homes",
            f.firms.len(),
            f.households.len()
        ));
        if let Some(rev) = partner.dispute {
            lines.push(format!("Resolve #{rev} for 60 crowns"))
        } else if let Some(t) = partner.agreement {
            lines.push(format!(
                "#{} {}  {}/week",
                t.revision, CLAUSES[t.clause], t.weekly
            ));
            lines.push(TERMS[t.clause].into());
            if let Some(start) = t.signed {
                lines.push(format!("Day {start} to Day {}", start + TERM));
                lines.push("Early exit costs 25 trust.".into())
            } else {
                lines.push(format!("Ratify by Day {} for 84 days", t.offered + 6));
                lines.push(format!("Total fees {} crowns", 12 * t.weekly))
            }
        } else {
            lines.push(format!("Propose {} / 84 days", CLAUSES[dip.clause]));
            lines.push(TERMS[dip.clause].into());
            lines.push(format!("{} per week before counters", dip.rate()));
            if dip.clause == 3 {
                lines.push(format!("Rival {} loses 8 trust", REALMS[(i + 2) % 3]))
            }
        }
        lines.push("Diplomatic record".into());
        for (d, j, r, e) in dip.log.iter().take(6) {
            lines.push(format!("Day {d} {} #{r} {e:?}", REALMS[*j]))
        }
        lines
    }
    pub fn valid_diplomacy(&self) -> bool {
        let dip = &self.world.diplomacy;
        let d = self.day();
        let rev = |r: u64| r > 0 && r <= dip.revisions;
        dip.clause < 4
            && dip.realm < 3
            && dip.revisions < u64::MAX
            && dip.log.len() <= 32
            && dip
                .log
                .iter()
                .all(|&(day, i, r, _)| day > 0 && day <= d && i < 3 && rev(r))
            && dip.ties.iter().all(|a| {
                a.trust <= 100
                    && a.net.unsigned_abs() < 1_000_000_000_000
                    && a.dispute.is_none_or(|r| rev(r) && a.agreement.is_none())
                    && a.agreement.is_none_or(|t| {
                        rev(t.revision)
                            && t.clause < 4
                            && (4..=11).contains(&t.weekly)
                            && (0..=300).contains(&t.grant)
                            && (1..=d).contains(&t.offered)
                            && match t.signed {
                                Some(s) => {
                                    (t.offered..t.offered + 7).contains(&s)
                                        && s <= d
                                        && d - s < TERM
                                }
                                None => d - t.offered < 7,
                            }
                    })
            })
    }
}
pub fn diplomacy_check() -> Result<serde_json::Value, String> {
    use self::Action::*;
    let mut city = layered_town(46, [36, 12, 16, 30, 24])?;
    city.project(1, None);
    for a in [
        Propose, Accept, Next, Clause, Propose, Accept, Next, Clause, Propose, Accept,
    ] {
        city.diplomacy_action(a)?;
    }
    let before = city.world.services.research;
    city.project(7, None);
    if city.world.services.research < before + 14
        || city
            .world
            .diplomacy
            .ties
            .iter()
            .any(|a| a.agreement.is_none())
    {
        return Err("Three-realm exchange failed".into());
    }
    let checkpoint = city.encode()?;
    let mut replay = city.clone();
    replay.restore(&checkpoint)?;
    for c in [&mut city, &mut replay] {
        c.diplomacy_action(Withdraw)?;
        if c.world.diplomacy.ties[2].dispute != Some(3) {
            return Err("Wrong deed disputed".into());
        }
        c.diplomacy_action(Resolve)?;
        c.project(77, None);
        if !c.world.diplomacy.inactive() || !c.valid_finance() || !c.valid_diplomacy() {
            return Err("Settlement after expiry failed".into());
        }
    }
    if city.world != replay.world {
        return Err("Regional replay drift".into());
    }
    Ok(
        serde_json::json!({"replay":true,"realms":3,"arbitrated":3,"signed":city.world.diplomacy.revisions}),
    )
}
#[test]
fn political_memory() {
    diplomacy_check().unwrap();
}
#[test]
fn aid_and_payment_default() {
    use self::Action::*;
    let mut c = layered_town(46, [36, 12, 16, 30, 24]).unwrap();
    c.project(1, None);
    for a in [
        Clause, Clause, Clause, Propose, Accept, Next, Clause, Propose, Accept,
    ] {
        c.diplomacy_action(a).unwrap();
    }
    c.finance_charge(c.world.finance.cash);
    c.world.finance.arrears = 1000;
    c.project(7, None);
    let dip = &c.world.diplomacy;
    assert_eq!(dip.ties[0].agreement.unwrap().grant, 300);
    assert_eq!(dip.ties[1].dispute, Some(2));
    assert!(c.valid_finance() && c.valid_diplomacy())
}
