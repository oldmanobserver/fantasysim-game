use super::*;
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    #[serde(default)]
    pub regional: Regional,
    #[serde(default)]
    pub memory: Memory,
    pub trust: u8,
    pub grievance: u8,
    pub alliance: bool,
    #[serde(default)]
    pub deliveries: u32,
}
impl Government {
    pub fn relation(&self, id: u64) -> Relation {
        self.ties.get(&id).copied().unwrap_or_default()
    }
    pub fn sanctions(&self, id: u64) -> bool {
        self.enabled && self.relation(id).grievance >= 3
    }
    pub fn proposal(&self) -> i64 {
        match self.leader.map(Governor::temper) {
            Some(Temper::Steward) => 6,
            Some(Temper::Builder) => 9,
            _ => 12,
        }
    }
    pub(super) fn delivered(&mut self, peer: u64, tick: u64, export: bool) {
        let memory = &mut self.ties.entry(peer).or_default().memory;
        if export {
            memory.export = tick;
        } else {
            memory.import = tick;
        }
        if !self.enabled {
            return;
        }
        let r = self.ties.entry(peer).or_default();
        r.deliveries = r.deliveries.saturating_add(1);
        r.trust = (r.trust + 1).min(100);
    }
    pub(super) fn cancel_alliance(&mut self) {
        if let Some(peer) = self.partner {
            if let Some(r) = self.ties.get_mut(&peer) {
                r.alliance = false;
            }
        }
    }
}
impl Book {
    pub(super) fn valid_relations(&self) -> bool {
        self.members.iter().all(|m| {
            m.government.ties.iter().all(|(&id, r)| {
                id != m.id
                    && r.memory.valid(self.tick)
                    && r.trust <= 100
                    && r.grievance <= 6
                    && self.members.iter().any(|p| {
                        p.id == id
                            && r.regional.valid(self.tick)
                            && r.regional == p.government.relation(m.id).regional
                            && (r.regional == Regional::default()
                                || m.government.enabled && p.government.enabled)
                            && (!r.alliance
                                || (m.government.partner == Some(id)
                                    && p.government.relation(m.id).alliance
                                    && r.trust >= 30
                                    && r.grievance == 0))
                    })
            })
        })
    }
    // Both governments publish the maximum they will risk. The lower
    // counteroffer is binding until either government changes or withdraws.
    pub fn pact_limit(&self, i: usize) -> Option<i64> {
        let g = &self.members[i].government;
        let other = self.members.iter().find(|m| Some(m.id) == g.partner)?;
        Some(g.proposal().min(other.government.proposal()))
    }
}
impl Realm {
    pub(super) fn grievances(&mut self, live: &City, day: u64) {
        let closed: Vec<_> = (0..self.towns.len())
            .map(|i| self.town(live, i).world.trade.closed)
            .collect();
        let ids: Vec<_> = self.book.members.iter().map(|m| m.id).collect();
        for (i, m) in self.book.members.iter_mut().enumerate() {
            let g = &mut m.government;
            if !g.enabled {
                continue;
            }
            for (j, &id) in ids.iter().enumerate() {
                if i == j {
                    continue;
                }
                let before = g.sanctions(id);
                let envoy = g.leader.is_some_and(|p| p.temper() == Temper::Envoy);
                let r = g.ties.entry(id).or_default();
                if closed[j] && !closed[i] && g.partner == Some(id) {
                    r.trust = r.trust.saturating_sub(25);
                    if !before {
                        r.memory.resent(self.book.tick, 12);
                    }
                    r.grievance = 5;
                } else if !closed[j] && !closed[i] {
                    r.grievance = r.grievance.saturating_sub(if envoy { 2 } else { 1 });
                }
                if before != g.sanctions(id) {
                    g.record(
                        day,
                        if before {
                            format!("Restrictions lifted / Map {id}")
                        } else {
                            format!("Map {id} closed customs / supply sanctions")
                        },
                    );
                }
            }
        }
    }
    pub(super) fn review_alliances(&mut self, day: u64) {
        let members = &mut self.book.members;
        for i in 0..members.len() {
            let Some(id) = members[i].government.partner else {
                continue;
            };
            let Some(j) = members.iter().position(|m| m.id == id) else {
                continue;
            };
            if i >= j {
                continue;
            }
            let (left, right) = members.split_at_mut(j);
            let a = &mut left[i];
            let b = &mut right[0];
            let shared = a.government.survey.traditions & b.government.survey.traditions;
            for (g, peer) in [(&mut a.government, b.id), (&mut b.government, a.id)] {
                let envoy = g.leader.is_some_and(|p| p.temper() == Temper::Envoy);
                let r = g.ties.entry(peer).or_default();
                r.trust =
                    (r.trust + 2 * u8::from(shared != 0) + if envoy { 12 } else { 8 }).min(100);
            }
            let ready = |g: &Government, peer| {
                let r = g.relation(peer);
                g.weeks >= 2 && r.trust >= 30 && r.grievance == 0
            };
            if ready(&a.government, b.id)
                && ready(&b.government, a.id)
                && !a.government.relation(b.id).alliance
            {
                for (g, peer) in [(&mut a.government, b.id), (&mut b.government, a.id)] {
                    g.ties.entry(peer).or_default().alliance = true;
                    g.record(day, format!("Map {peer} / trade alliance ratified"));
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::trade::tests::village;
    use super::*;
    #[test]
    fn treaty_breach_and_reconciliation() -> Result<(), String> {
        let mut w = Realm::create(721);
        for _ in 0..2 {
            w.add(village(), None)?;
        }
        let (mut w, mut c) = w.activate(0)?;
        for m in &mut w.book.members {
            m.government.enabled = true;
        }
        for _ in 0..DAY * 28 {
            w.step(&mut c);
        }
        assert!(w.book.members[0].government.relation(2).alliance);
        assert_eq!(w.book.pact_limit(0), w.book.pact_limit(1));
        let (mut w, mut c) = w.stage(&c)?.activate(1)?;
        c.world.trade.closed = true;
        for _ in 0..DAY * 7 {
            w.step(&mut c);
        }
        assert!(w.book.members[0].government.sanctions(2));
        assert!(!w.book.members[1].government.relation(1).alliance);
        c.world.trade.closed = false;
        for _ in 0..DAY * 35 {
            w.step(&mut c);
        }
        assert!(!w.book.members[0].government.sanctions(2));
        assert_eq!(w.book.members[0].government.partner, Some(2));
        w.stage(&c)?;
        Ok(())
    }
}
