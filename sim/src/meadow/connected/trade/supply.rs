//! Daily reviews run after the existing agreements, on the shared clock.
use super::*;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Supply {
    #[default]
    Manual,
    Guard,
    Delegate,
}

const GOODS: [Cargo; 7] = [
    Cargo::Grain,
    Cargo::Tools,
    Cargo::Coats,
    Cargo::Stone,
    Cargo::Ore,
    Cargo::Resin,
    Cargo::Wares,
];

pub(super) fn floor(c: &City, shop: Id, g: Cargo) -> u32 {
    match g {
        Cargo::Grain => grain_target(c, shop, true),
        Cargo::Tools => tool_target(c, 3),
        Cargo::Coats => g.target(c, shop, 7),
        _ => g.target(c, shop, 1),
    }
}
pub(super) fn coverage(c: &City, shop: Id, g: Cargo) -> (u32, u32) {
    match g {
        Cargo::Grain => (Realm::available(c), grain_target(c, shop, true)),
        Cargo::Tools => (c.world.economy.spares as u32, tool_target(c, 10)),
        Cargo::Coats => (g.stored(c, shop), g.target(c, shop, 14)),
        _ => (g.stored(c, shop), g.target(c, shop, 2)),
    }
}
impl Book {
    // Delayed loads still occupy warehouse and carrier capacity, but cannot
    // cover immediate demand until movement actually resumes.
    pub(super) fn moving(&self, key: Key) -> u32 {
        self.lines
            .iter()
            .filter(|l| l.key.to == key.to && l.key.cargo == key.cargo && l.status == "In transit")
            .filter_map(|l| l.load.as_ref().map(|x| x.qty))
            .sum()
    }
}
impl Realm {
    fn shortage(&self, live: &City, i: usize, g: Cargo) -> u32 {
        let b = self.town(live, i);
        let Some(shop) = market(b) else { return 0 };
        let (stock, target) = coverage(b, shop, g);
        let key = Key {
            from: 0,
            to: self.book.members[i].id,
            cargo: g,
        };
        target.saturating_sub(stock + self.book.moving(key))
    }
    pub(super) fn review_supplies(&mut self, live: &mut City) {
        let n = self.book.members.len();
        for offset in 0..n {
            // Rotate first choice between buyers with each shared day.
            let i = (offset + (self.book.tick / DAY) as usize) % n;
            let policy = self.book.members[i].supply;
            if policy == Supply::Manual {
                continue;
            }
            let c = self.town(live, i);
            let f = &c.world.finance;
            let reserve = 500.max(7 * f.spending) + f.debt + f.arrears;
            let mut budget = (f.cash - reserve).clamp(0, 200) as u32;
            let council = &self.book.members[i].government;
            let recovering = council.enabled
                && council.elected.is_some()
                && (budget < 100 || self.book.members[i].frontier.plan.retrenching())
                && (c.world.economy.relief.missed > 0 || f.hardship > 0 || f.arrears > 0);
            let mut note = if market(c).is_none() {
                "Connect a cart market"
            } else if c.world.trade.closed {
                "Customs closed"
            } else if f.unlimited {
                "Unlimited funds"
            } else {
                ""
            }
            .to_string();
            let open = note.is_empty();
            for g in GOODS {
                let gap = self.shortage(live, i, g);
                if gap == 0 {
                    continue;
                }
                let mut status = format!("{} short by {gap}", g.name());
                if open && policy == Supply::Delegate {
                    if recovering && !matches!(g, Cargo::Grain | Cargo::Tools) {
                        status.push_str(" / saving for grain and tools");
                    } else if budget < 2 {
                        status.push_str(" / protecting treasury");
                    } else if let Some((supplier, qty, cost)) = self.source(live, i, g, gap, budget)
                    {
                        budget -= cost;
                        status = format!("{} +{qty} from Map {supplier} / {cost} crowns", g.name());
                    } else {
                        status.push_str(" / no eligible offer");
                    }
                }
                if note.is_empty() {
                    note = status;
                }
            }
            self.book.members[i].bulletin = if note.is_empty() {
                "Reserves covered".into()
            } else {
                note
            };
        }
    }

    fn source(
        &mut self,
        live: &mut City,
        j: usize,
        g: Cargo,
        gap: u32,
        budget: u32,
    ) -> Option<(u64, u32, u32)> {
        let to = self.book.members[j].id;
        let b = self.town(live, j);
        let dst = market(b)?;
        let (stock, target) = coverage(b, dst, g);
        // Buyers raise their bid as coverage falls. Suppliers discount a
        // full shipment from abundant stock and protect their own target.
        let ceiling = if stock == 0 {
            7
        } else if gap * 2 >= target {
            5
        } else {
            4
        };
        let mut offers = Vec::new();
        for (i, m) in self.book.members.iter().enumerate() {
            if i == j
                || m.supply != Supply::Delegate
                || m.government.sanctions(to)
                || self.book.members[j].government.sanctions(m.id)
            {
                continue;
            }
            let key = Key {
                from: m.id,
                to,
                cargo: g,
            };
            let mut l = self.book.line(key);
            if l.load.is_some() || (!l.negotiated && self.book.lines.iter().any(|r| r.key == key)) {
                continue;
            }
            if self.book.lines.iter().any(|r| {
                r.key.cargo == g
                    && r.key.from == to
                    && r.key.to == m.id
                    && (r.load.is_some() || (!r.negotiated && r.check_terms().is_ok()))
            }) {
                continue;
            }
            let a = self.town(live, i);
            if a.world.trade.closed || a.world.finance.unlimited {
                continue;
            }
            let Some(src) = market(a) else { continue };
            let keep = coverage(a, src, g).1.max(floor(a, src, g));
            let available = match g {
                Cargo::Grain => Realm::available(a),
                Cargo::Tools => a.world.economy.spares as u32,
                _ => g.supply(a, src),
            }
            .saturating_sub(keep);
            let carrying = self
                .book
                .lines
                .iter()
                .filter(|r| r.key.from == m.id)
                .filter_map(|r| r.load.as_ref().map(|x| x.qty))
                .sum::<u32>();
            let qty = available
                .min(gap)
                .min(40)
                .min(100_u32.saturating_sub(carrying));
            if qty == 0 || roads(a, b, src, dst).is_err() {
                continue;
            }
            let ask = if available >= qty * 3 {
                2
            } else if available >= qty * 2 {
                3
            } else {
                5
            };
            // Alliance concessions apply only to new autonomous offers.
            let relation = m.government.relation(to);
            let ask = if relation.alliance || relation.regional.active() {
                ask - 1
            } else {
                ask
            };
            l.negotiated = true;
            l.revision += 1;
            l.offer = [qty, ask, keep.min(10000), 0];
            l.order = [qty, ceiling, budget, 1];
            let price = quote(&l, a, b, self.book.incoming(key)).unwrap_or(ask);
            if price > ceiling || price > budget {
                continue;
            }
            // Prefer a struggling producer only at equal price and quantity.
            let f = &a.world.finance;
            let relief = self.book.members[j].government.enabled
                && self.book.members[j].government.elected.is_some()
                && f.cash - f.debt - f.arrears < (7 * f.spending).max(500) + 100;
            offers.push((
                price,
                std::cmp::Reverse(qty),
                (!relief, m.id),
                i,
                l,
                carrying,
            ));
        }
        offers.sort_by_key(|o| (o.0, o.1, o.2));
        for (_, _, (_, from), i, mut line, carrying) in offers {
            let incoming = self.book.incoming(line.key);
            let (lo, hi) = self.towns.split_at_mut(i.max(j));
            let (a, b) = match (lo[i.min(j)].as_mut(), hi[0].as_mut()) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) => (a, &mut *live),
                (None, Some(b)) => (&mut *live, b),
                _ => unreachable!(),
            };
            let (a, b) = if i < j { (a, b) } else { (b, a) };
            let book = &mut self.book;
            if settle(
                &mut line,
                a,
                b,
                book.tick,
                [carrying, incoming],
                Supply::Delegate,
            )
            .is_err()
            {
                continue;
            }
            book.security
                .dispatch(&mut book.members, &mut line, a, b, book.tick);
            let x = line.load.as_ref().unwrap();
            let (qty, cost) = (x.qty, x.cost);
            if j != book.active {
                book.members[j].away.spent += u64::from(cost + x.premium);
            }
            record(
                &mut book.events,
                book.tick,
                line.key,
                format!(
                    "One trip / bid {} ask {} / {qty} units for {cost} crowns / premium {} crowns",
                    line.order[1], line.offer[1], x.premium
                ),
            );
            if let Some(old) = book.lines.iter_mut().find(|l| l.key == line.key) {
                *old = line;
            } else {
                book.lines.push(line);
            }
            return Some((from, qty, cost));
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::super::tests::village;
    use super::*;
    #[test]
    fn alliance_prices_and_sanctions() -> Result<(), String> {
        let mut realm = Realm::create(88);
        for spare in [100, 0] {
            let mut c = village();
            c.world.economy.spares = spare;
            c.world.economy.tool_use = [1; 7];
            realm.add(c, None)?;
            let m = realm.book.members.last_mut().unwrap();
            m.supply = Supply::Delegate;
            m.government.enabled = true;
        }
        let (mut w, mut c) = realm.activate(1)?;
        w.book.members[1]
            .government
            .ties
            .entry(1)
            .or_default()
            .grievance = 5;
        assert!(w.source(&mut c, 1, Cargo::Tools, 10, 100).is_none());
        w.book.members[1].government.ties.clear();
        w.book.members[0]
            .government
            .ties
            .entry(2)
            .or_default()
            .alliance = true;
        assert_eq!(
            w.source(&mut c, 1, Cargo::Tools, 10, 100),
            Some((1, 10, 10))
        );
        w.book.members[1]
            .government
            .ties
            .entry(1)
            .or_default()
            .grievance = 5;
        for _ in 0..DAY {
            w.match_orders(&mut c);
        }
        assert_eq!(c.world.economy.spares, 10);
        assert_eq!(w.book.members[0].government.relation(2).deliveries, 1);
        Ok(())
    }
    #[test]
    fn supply_recovery_breaks_equal_offer_ties() -> Result<(), String> {
        let mut realm = Realm::create(800);
        for (tools, cash) in [(100, 5000), (100, 510), (0, 5000)] {
            let mut c = village();
            c.world.economy.spares = tools;
            c.world.economy.tool_use = [1; 7];
            c.world.finance.cash = cash;
            realm.add(c, None)?;
            realm.book.members.last_mut().unwrap().supply = Supply::Delegate;
        }
        let (mut w, mut c) = realm.activate(2)?;
        let g = &mut w.book.members[2].government;
        g.enabled = true;
        g.elected = Some(7);
        assert_eq!(
            w.source(&mut c, 2, Cargo::Tools, 10, 100),
            Some((2, 10, 20))
        );
        Ok(())
    }
    #[test]
    fn supply_fallback() -> Result<(), String> {
        let mut w = Realm::create(122);
        for tools in [100, 50, 0] {
            let mut c = village();
            c.world.economy.spares = tools;
            c.world.economy.tool_use = [1; 7];
            w.add(c, None)?;
            w.book.members.last_mut().unwrap().supply = Supply::Delegate;
        }
        let k = Key {
            from: 1,
            to: 3,
            cargo: Cargo::Tools,
        };
        let other = Key { from: 2, ..k };
        let (mut w, mut live) = w.activate(0)?;
        let before = w.town(&live, 2).world.finance.cash;
        w.review_supplies(&mut live);
        let original = w.book.line(k).load.unwrap();
        assert_eq!(original.qty, 10);
        assert!(w.book.line(other).load.is_none());
        live.world.trade.closed = true;
        w.match_orders(&mut live);
        w.review_supplies(&mut live);
        let backup = w.book.line(other).load.unwrap();
        assert_eq!(backup.qty, 10);
        assert_eq!(w.book.line(k).load.unwrap().elapsed, 0);
        (w, live) = w.stage(&live)?.activate(2)?;
        let cash = live.world.finance.cash;
        assert!(cash <= before - i64::from(original.cost + backup.cost));
        for _ in 0..DAY {
            w.match_orders(&mut live);
        }
        assert_eq!(live.world.economy.spares, 10);
        w.towns[0].as_mut().unwrap().world.trade.closed = false;
        for _ in 0..DAY {
            w.match_orders(&mut live);
        }
        assert_eq!(live.world.economy.spares, 20);
        assert_eq!(cash, live.world.finance.cash);
        assert!(w.book.line(k).load.is_none());
        w.book.adjust(k, 4, 0)?;
        assert!(!w.book.line(k).negotiated);
        assert_eq!(w.book.line(k).offer[0], 0);
        Ok(())
    }
    #[test]
    fn supply_terms() -> Result<(), String> {
        let mut w = Realm::create(211);
        for n in [21, 100, 0] {
            let mut c = village();
            c.world.economy.spares = n;
            c.world.economy.tool_use = [1; 7];
            w.add(c, None)?;
            w.book.members.last_mut().unwrap().supply = Supply::Delegate;
        }
        let (mut w, mut live) = w.activate(2)?;
        // Map 2 can supply the same quantity for a lower price.
        let best = Key {
            from: 2,
            to: 3,
            cargo: Cargo::Tools,
        };
        let dear = Key { from: 1, ..best };
        let before = live.world.finance.cash;
        w.review_supplies(&mut live);
        let x = w.book.line(best).load.unwrap();
        assert_eq!((x.qty, x.cost), (10, 20));
        assert!(w.book.line(dear).load.is_none());
        assert_eq!(live.world.finance.cash, before - 20);
        // A standing pause cannot be replaced by a negotiated dispatch.
        w.book.adjust(dear, 4, 0)?;
        w.book.adjust(best, 4, 0)?;
        for _ in 0..DAY {
            w.match_orders(&mut live);
        }
        live.world.economy.spares = 0;
        w.review_supplies(&mut live);
        assert!(w
            .book
            .lines
            .iter()
            .all(|l| l.load.is_none() && !l.negotiated));
        Ok(())
    }
    #[test]
    fn supply_permissions() -> Result<(), String> {
        let mut w = Realm::create(117);
        let mut a = village();
        a.world.economy.spares = 100;
        w.add(a, None)?;
        w.add(village(), None)?;
        let (mut w, mut live) = w.activate(1)?;
        live.world.economy.tool_use = [1; 7];
        w.book.members[1].supply = Supply::Delegate;
        w.review_supplies(&mut live);
        assert!(w.book.lines.is_empty());
        w.book.members[0].supply = Supply::Delegate;
        let f = &mut live.world.finance;
        let floor = 500.max(7 * f.spending) + f.debt + f.arrears;
        f.outside += f.cash - floor;
        f.cash = floor;
        w.review_supplies(&mut live);
        assert!(w.book.lines.is_empty());
        assert_eq!(live.world.finance.cash, floor);
        Ok(())
    }
    #[test]
    #[ignore = "Three delegates, monthly handoffs and a sixty-day supplier closure"]
    fn supply_year() -> Result<(), String> {
        let mut w = Realm::create(95);
        for i in 0..3 {
            let mut c = village();
            c.finance_action(finance::Action::Markets)?;
            c.finance_action(finance::Action::Hiring)?;
            c.world.economy.spares = if i < 2 { 50 } else { 0 };
            w.add(c, None)?;
            let m = &mut w.book.members[i];
            m.supply = Supply::Delegate;
            m.frontier.plan.specialty = if i == 2 {
                Specialty::Grain
            } else {
                Specialty::Tools
            };
        }
        let (mut w, mut live) = w.activate(0)?;
        let mut lots = [0u32; 3];
        for day in 0..360 {
            if day == 30 || day == 90 {
                let a = w.towns[0].as_mut().unwrap_or(&mut live);
                a.world.trade.closed = day == 30;
            }
            for _ in 0..DAY {
                w.step(&mut live);
            }
            let phase = usize::from(day >= 30) + usize::from(day >= 90);
            let mut spend = [0u32; 3];
            for l in &w.book.lines {
                assert!(l.negotiated);
                if let Some(x) = l
                    .load
                    .as_ref()
                    .filter(|x| x.elapsed == 0 && l.due == w.book.tick + DAY)
                {
                    spend[l.key.to as usize - 1] += x.cost;
                    if phase == 1 {
                        assert!(!l.key.includes(1));
                    }
                    if l.key.kits() && l.key.to == 3 {
                        lots[phase] += x.qty;
                    }
                }
            }
            assert!(spend.iter().all(|&v| v <= 200));
            if day % 30 == 29 {
                (w, live) = w.stage(&live)?.activate((day / 30 + 1) % 3)?;
                for i in 0..3 {
                    let c = w.town(&live, i);
                    assert!(c.valid_finance() && c.world.economy.conserved() && c.valid_textiles());
                }
            }
        }
        println!("Tool dispatches before, during and after closure {lots:?}");
        assert!(lots.iter().all(|&n| n > 0));
        Ok(())
    }
    #[test]
    fn supply_guard() -> Result<(), String> {
        let mut a = village();
        let mut b = village();
        a.world.economy.spares = 25;
        a.world.economy.tool_use = [1; 7];
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo: Cargo::Tools,
        });
        l.offer[0] = 50;
        l.order[0] = 50;
        settle(&mut l, &mut a, &mut b, 0, [0, 0], Supply::Guard)?;
        assert_eq!(a.world.economy.spares, 3);
        assert_eq!(l.load.as_ref().unwrap().qty, 22);
        let mut w = Realm::create(88);
        w.add(a, None)?;
        w.add(b, None)?;
        w.book.members[1].supply = Supply::Guard;
        w.book.lines.push(l);
        let (mut w, mut live) = w.activate(0)?;
        assert_eq!(w.shortage(&live, 1, Cargo::Tools), 0);
        w.book.lines[0].status = "Repair seller road".into();
        assert!(w.shortage(&live, 1, Cargo::Tools) > 0);
        w.review_supplies(&mut live);
        let (again, _) = w.stage(&live)?.activate(1)?;
        assert_eq!(again.book.members[1].supply, Supply::Guard);
        Ok(())
    }
}
