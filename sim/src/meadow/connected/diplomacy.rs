//! Reciprocal weekly offers. No agreement changes player-authored trade terms.
use super::*;

impl Book {
    pub(super) fn valid_pacts(&self) -> bool {
        self.members.iter().all(|m| {
            let g = &m.government;
            match g.partner {
                None => g.weeks == 0,
                Some(id) => {
                    id != m.id
                        && g.enabled
                        && g.elected.is_some()
                        && g.weeks > 0
                        && u64::from(g.weeks) <= self.tick / (DAY * 7)
                        && self.members.iter().any(|p| {
                            p.id == id
                                && p.government.partner == Some(m.id)
                                && p.government.weeks == g.weeks
                        })
                }
            }
        })
    }
    pub(super) fn withdraw(&mut self, id: u64) {
        for m in &mut self.members {
            let g = &mut m.government;
            if m.id == id {
                for r in g.ties.values_mut() {
                    r.regional = Regional::default();
                }
            } else if let Some(r) = g.ties.get_mut(&id) {
                let left = r.regional.active();
                r.regional = Regional::default();
                if left {
                    g.record(self.tick / DAY, format!("Map {id} left regional alliance"));
                }
            }
            if (m.id == id || g.partner == Some(id)) && g.partner.is_some() {
                g.cancel_alliance();
                g.partner = None;
                g.weeks = 0;
                g.record(self.tick / DAY, format!("Pact ended / Map {id} withdrew"));
            }
        }
    }
}

impl Realm {
    pub fn pact_blocker(&self, live: &City, i: usize) -> Option<&'static str> {
        let c = self.town(live, i);
        let g = &self.book.members[i].government;
        if !g.enabled {
            Some("Manual")
        } else if g.elected.is_none() {
            Some("No vote")
        } else if c.world.trade.closed {
            Some("Customs shut")
        } else if c.world.finance.unlimited {
            Some("Unlimited")
        } else {
            None
        }
    }

    pub(super) fn diplomacy(&mut self, live: &mut City, day: u64) {
        self.grievances(live, day);
        let members = &self.book.members;
        if !members.iter().any(|m| m.government.enabled) {
            return;
        }
        let eligible = |i: usize| self.pact_blocker(live, i).is_none();
        let bids: Vec<_> = (0..members.len())
            .map(|i| {
                if !eligible(i) {
                    return None;
                }
                let m = &members[i];
                (0..members.len())
                    .filter(|&j| {
                        j != i
                            && eligible(j)
                            && !m.government.sanctions(members[j].id)
                            && !members[j].government.sanctions(m.id)
                    })
                    .max_by_key(|&j| {
                        let p = &members[j];
                        let route = self.book.lines.iter().any(|l| {
                            l.key.includes(m.id)
                                && l.key.includes(p.id)
                                && (l.load.is_some()
                                    || (l.offer[0] > 0
                                        && l.order[0] > 0
                                        && !l.paused.contains(&true)))
                        });
                        let complementary = matches!(
                            (m.government.mandate, p.government.mandate),
                            (Mandate::Care, Mandate::Trade)
                                | (Mandate::Trade, Mandate::Care)
                                | (Mandate::Work, Mandate::Work)
                        );
                        (
                            m.government.relation(p.id).affinity(self.book.tick) / 10,
                            route,
                            complementary,
                            m.government.survey.affinity(&p.government.survey),
                            m.government.partner == Some(p.id),
                            std::cmp::Reverse(p.id),
                        )
                    })
            })
            .collect();
        for (i, &bid) in bids.iter().enumerate() {
            let agreed = bid.filter(|&j| bids[j] == Some(i));
            let offer = bid.map(|j| self.book.members[j].id);
            let partner = agreed.map(|j| self.book.members[j].id);
            let g = &mut self.book.members[i].government;
            if !g.enabled {
                continue;
            }
            if partner != g.partner {
                if let Some(old) = g.partner {
                    g.record(day, format!("Pact with Map {old} ended"));
                }
                g.cancel_alliance();
                g.partner = partner;
                g.weeks = 0;
                if let Some(id) = partner {
                    g.record(day, format!("Signed relief pact with Map {id}"));
                }
            }
            if partner.is_some() {
                g.weeks = g.weeks.saturating_add(1);
            } else if let Some(id) = offer {
                g.record(day, format!("Map {id} chose another partner"));
            } else {
                g.record(
                    day,
                    "No eligible partner / check councils, funds and customs".into(),
                );
            }
        }
        for i in 0..self.book.members.len() {
            let Some(cap) = self.book.pact_limit(i) else {
                continue;
            };
            let g = &mut self.book.members[i].government;
            if g.weeks == 1 {
                g.record(
                    day,
                    format!(
                        "Proposed {} crowns / agreed {cap} crowns weekly",
                        g.proposal()
                    ),
                );
            }
        }
        self.review_alliances(day);
        for (i, &bid) in bids.iter().enumerate() {
            let Some(j) = bid.filter(|&j| i < j && bids[j] == Some(i)) else {
                continue;
            };
            let balance = |n| {
                let f = &self.town(live, n).world.finance;
                f.cash - f.debt - f.arrears - (30 * f.spending).max(500)
            };
            let (from, to) = if balance(i) > balance(j) {
                (i, j)
            } else {
                (j, i)
            };
            let amount = balance(from)
                .min(-balance(to))
                .min(self.book.pact_limit(i).unwrap());
            if amount <= 0 || self.town(live, from).world.finance.arrears > 0 {
                continue;
            }
            for (n, other, delta) in [(from, to, -amount), (to, from, amount)] {
                let f = &mut self.towns[n].as_mut().unwrap_or(&mut *live).world.finance;
                f.cash += delta;
                f.outside -= delta;
                let id = self.book.members[other].id;
                self.book.members[n]
                    .government
                    .record(day, format!("Treaty aid {delta:+} crowns / Map {id}"));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::trade::tests::village;
    use super::*;
    #[test]
    fn reciprocal_treaties() -> Result<(), String> {
        let mut w = Realm::create(91);
        for _ in 0..3 {
            w.add(village(), None)?;
        }
        let (mut w, mut c) = w.activate(0)?;
        for m in &mut w.book.members {
            m.government.enabled = true;
        }
        for _ in 0..DAY * 7 {
            w.step(&mut c);
        }
        assert_eq!(
            w.book
                .members
                .iter()
                .filter(|m| m.government.partner.is_some())
                .count(),
            2
        );
        assert!(w.book.valid_pacts());
        let mut corrupt = w.stage(&c)?;
        let index = corrupt
            .book
            .members
            .iter()
            .position(|m| m.government.partner.is_some())
            .unwrap();
        corrupt.book.members[index].government.partner = None;
        corrupt.book.members[index].government.weeks = 0;
        assert!(!corrupt.book.valid_pacts());
        let (mut copy, mut live) = w.stage(&c)?.activate(1)?;
        for _ in 0..DAY * 7 {
            w.step(&mut c);
            copy.step(&mut live);
        }
        for i in 0..3 {
            assert_eq!(
                w.book.members[i].government.history,
                copy.book.members[i].government.history
            );
            assert_eq!(
                w.town(&c, i).world.finance.cash,
                copy.town(&live, i).world.finance.cash
            );
            assert!(w.town(&c, i).valid_finance());
        }
        let i = w
            .book
            .members
            .iter()
            .position(|m| m.government.partner.is_some())
            .unwrap();
        w.book.active = i;
        w.toggle_government();
        assert!(w
            .book
            .members
            .iter()
            .all(|m| m.government.partner.is_none()));
        assert!(w.book.valid_pacts());
        Ok(())
    }
    #[test]
    fn treaty_cash_and_customs() -> Result<(), String> {
        let mut w = Realm::create(91);
        for _ in 0..2 {
            w.add(village(), None)?;
        }
        let (mut w, mut c) = w.activate(0)?;
        for m in &mut w.book.members {
            m.government.enabled = true;
            m.government.elected = Some(7);
        }
        c.world.finance.cash = 510;
        w.towns[1].as_mut().unwrap().world.finance.cash = 470;
        w.diplomacy(&mut c, 7);
        assert_eq!(
            (c.world.finance.cash, w.town(&c, 1).world.finance.cash),
            (500, 480)
        );
        c.world.trade.closed = true;
        w.diplomacy(&mut c, 14);
        assert!(w
            .book
            .members
            .iter()
            .all(|m| m.government.partner.is_none()));
        Ok(())
    }
}
