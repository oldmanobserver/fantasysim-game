//! Conflict pressure belongs to a corridor and its two endpoint populations.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peace {
    #[serde(default)]
    pub renewals: u64,
    #[serde(default)]
    pub lapses: u64,
    #[serde(default)]
    pub recipient: Option<u64>,
    #[serde(default)]
    pub paid: u8,
    #[serde(default)]
    pub relief: [u8; 2],
    #[serde(default)]
    pub rounds: u8,
    #[serde(default)]
    pub proposer: Option<u64>,
    #[serde(default)]
    pub offered: u64,
    #[serde(default)]
    pub until: u64,
    #[serde(default)]
    pub signed: u64,
    #[serde(default)]
    pub reviewed: u64,
    #[serde(default)]
    pub rejected: u64,
    pub weariness: [u8; 2],
    #[serde(default)]
    pub victor: Option<u64>,
    #[serde(default)]
    pub damaged: [Option<Id>; 2],
}
impl Peace {
    pub(super) fn valid(&self, tick: u64, ids: [u64; 2], battles: u64) -> bool {
        self.lapses <= self.signed
            && self.renewals <= tick / (28 * DAY)
            && (self.renewals == 0 || self.signed > 0)
            && self.rounds <= 4
            && (self.signed > 0 || self.rounds == 0 && self.recipient.is_none())
            && self.paid <= 8 * self.rounds
            && (self.paid == 0 || self.recipient.is_some())
            && self.recipient.is_none_or(|id| ids.contains(&id))
            && self.relief.iter().all(|&n| n <= 6 * self.rounds)
            && self
                .victor
                .is_none_or(|id| ids.contains(&id) && battles > 0)
            && self.damaged.iter().flatten().all(|&a| a < PLANE)
            && self.reviewed <= battles
            && self
                .signed
                .checked_add(self.rejected)
                .and_then(|n| n.checked_add(u64::from(self.proposer.is_some())))
                .is_some_and(|n| n <= self.reviewed)
            && self.until <= tick.saturating_add(28 * DAY)
            && (self.until == 0) == (self.signed == 0)
            && self
                .proposer
                .is_none_or(|id| ids.contains(&id) && self.until <= tick && self.reviewed > 0)
            && self.offered <= tick
    }
    pub(super) fn talks(
        &mut self,
        tick: u64,
        battles: u64,
        ix: [usize; 2],
        members: &mut [Member],
    ) {
        if self.until > tick {
            return;
        }
        let ids = ix.map(|i| members[i].id);
        let event = if let Some(id) = self.proposer {
            if tick < self.offered + DAY {
                return;
            }
            let s = usize::from(ids[0] == id);
            let g = &members[ix[s]].government;
            let tie = g.relation(id);
            let diplomacy = if g.leader.is_some_and(|p| p.temper() == Temper::Envoy) {
                10
            } else {
                0
            };
            let consent = self.weariness[s] + tie.trust / 5 + diplomacy >= 24 + tie.grievance * 4;
            self.proposer = None;
            if consent {
                self.signed += 1;
                self.recipient = self.victor;
                self.paid = 0;
                self.rounds = 0;
                self.relief = [0; 2];
                self.until = tick + 28 * DAY;
                for s in [0, 1] {
                    let tie = members[ix[s]]
                        .government
                        .ties
                        .entry(ids[1 - s])
                        .or_default();
                    tie.trust = (tie.trust + 8).min(100);
                    tie.grievance = tie.grievance.saturating_sub(1);
                }
                "28-day peace signed".to_string()
            } else {
                self.rejected += 1;
                format!("Map {} declined peace", ids[s])
            }
        } else {
            if self.reviewed == battles {
                return;
            }
            let s = usize::from(self.weariness[1] > self.weariness[0]);
            if self.weariness[s] < 45 {
                return;
            }
            self.reviewed = battles;
            self.proposer = Some(ids[s]);
            self.offered = tick;
            format!("Map {} offered peace", ids[s])
        };
        for s in [0, 1] {
            members[ix[s]]
                .government
                .record(tick / DAY, format!("Pass {} / {event}", ids[1 - s]));
        }
    }

    pub(super) fn review_mood(&mut self, mobilized: bool, shortage: [Shortage; 2]) {
        for (w, lack) in self.weariness.iter_mut().zip(shortage) {
            *w = if mobilized {
                (*w + 2).min(100)
            } else if *w > 0 && lack != Shortage::None {
                (*w + 1).min(100)
            } else {
                w.saturating_sub(1)
            };
        }
    }
    pub(super) fn battle(&mut self, s: usize, loss: bool, town: &City) {
        let strain = town.world.finance.arrears > 0 || town.world.finance.cash < 750;
        self.weariness[s] =
            (self.weariness[s] + 22 + 10 * u8::from(loss) + 6 * u8::from(strain)).min(100);
    }
}
impl Peace {
    pub(super) fn rebuild(
        &mut self,
        tick: u64,
        ids: [u64; 2],
        ix: [usize; 2],
        slots: &mut [Option<City>],
        live: &mut City,
    ) {
        if tick >= self.until || self.rounds >= 4 {
            return;
        }
        let due = self
            .until
            .saturating_sub((28 - 7 * u64::from(self.rounds)) * DAY);
        if tick < due {
            return;
        }
        self.rounds += 1;
        if let Some(id) = self.recipient {
            let to = usize::from(ids[1] == id);
            let from = 1 - to;
            let receiver = &slots[ix[to]].as_ref().unwrap_or(live).world.finance;
            let room = if receiver.unlimited {
                0
            } else {
                finance::LIMIT - receiver.cash
            };
            let payer = slots[ix[from]].as_mut().unwrap_or(live);
            let n = spare(payer).min(8).min(room).max(0);
            trade::cash(payer, -n);
            trade::cash(slots[ix[to]].as_mut().unwrap_or(live), n);
            self.paid += n as u8;
        }
        for s in [0, 1] {
            let town = slots[ix[s]].as_mut().unwrap_or(live);
            let n = spare(town).min(6);
            let f = &mut town.world.finance;
            if let Some(home) = f.households.values_mut().min_by_key(|a| a.cash) {
                let aid = n.min(finance::LIMIT - home.cash);
                home.cash += aid;
                f.cash -= aid;
                self.relief[s] += aid as u8;
            }
        }
    }
}
fn spare(town: &City) -> i64 {
    let f = &town.world.finance;
    if f.unlimited || f.arrears > 0 {
        0
    } else {
        (f.cash - 500).max(0)
    }
}
impl Member {
    pub(super) fn disrupt(&mut self, tick: u64) -> Option<Id> {
        // A pass uses the nearest eligible undeveloped post to the eastern boundary.
        let site = self
            .frontier
            .sites
            .iter_mut()
            .filter(|p| {
                p.owner == Some(self.id)
                    && p.outpost.is_some()
                    && p.supplied
                    && p.zoned.is_none()
                    && p.founded.is_none()
            })
            .max_by_key(|p| (p.anchor % SIDE, std::cmp::Reverse(p.anchor)))?;
        site.disrupted_until = tick + 7 * DAY;
        site.supplied = false;
        Some(site.anchor)
    }
}
impl Survey {
    pub(super) fn seek_relief(&mut self, pressure: u8) {
        // Preserve the number of ballots as voters move from work and trade to care.
        for i in [1, 2] {
            let switch = self.support[i] * u32::from(pressure) / 100;
            self.support[i] -= switch;
            self.support[0] += switch;
        }
    }
}
#[test]
fn muster_rebuilding_respects_limits() {
    let mut town = trade::tests::village();
    let mut other = town.clone();
    town.finance_charge(town.world.finance.cash - 503);
    let mut p = Peace {
        until: 28 * DAY,
        recipient: Some(2),
        signed: 1,
        reviewed: 1,
        ..Default::default()
    };
    let before = other.world.finance.cash;
    other.world.finance.arrears = 1;
    let mut slots = [None, Some(other)];
    p.rebuild(0, [1, 2], [0, 1], &mut slots, &mut town);
    assert_eq!(p.paid, 3);
    assert_eq!(p.relief, [0, 0]);
    assert_eq!(town.world.finance.cash, 500);
    assert_eq!(slots[1].as_ref().unwrap().world.finance.cash, before + 3);
    p.rebuild(7 * DAY, [1, 2], [0, 1], &mut slots, &mut town);
    assert_eq!(p.paid, 3);
    p.proposer = Some(2);
    assert!(!p.valid(29 * DAY, [1, 2], 1));
}
#[test]
fn muster_weariness_and_ballots() {
    let c = trade::tests::village();
    let mut p = Peace::default();
    p.battle(0, true, &c);
    p.battle(1, false, &c);
    assert!(p.weariness[0] > p.weariness[1]);
    let mut votes = Survey {
        support: [1, 4, 5],
        ..Default::default()
    };
    votes.seek_relief(50);
    assert_eq!(votes.support, [5, 2, 3]);
    for _ in 0..100 {
        p.review_mood(false, [Shortage::None; 2]);
    }
    assert_eq!(p.weariness, [0, 0]);
}
