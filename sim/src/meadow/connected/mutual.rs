//! Emergency grants settle once per shared day before new purchases.
use super::*;

fn grant(c: &mut City, amount: i64) {
    let dynamic = c.cycle().is_some_and(crisis::Cycle::dynamic);
    let wealth = &c.world.wealth;
    let f = &mut c.world.finance;
    f.outside -= amount;
    let mut cash = amount;
    if amount > 0 {
        // Half reaches the lowest-income households, up to six crowns each.
        let mut poor = f.households.iter_mut().collect::<Vec<_>>();
        poor.sort_by_key(|(id, h)| {
            (
                std::cmp::Reverse(if dynamic {
                    wealth.hardship_days(**id)
                } else {
                    0
                }),
                h.wages,
                h.cash,
                **id,
            )
        });
        let mut left = amount / 2;
        for (_, home) in poor {
            if left == 0 {
                break;
            }
            let help = left.min(6);
            home.cash += help;
            cash -= help;
            left -= help;
        }
    }
    f.cash += cash;
    let cycle = c.cycle_mut().unwrap();
    cycle.transfer = amount;
    if amount > 0 {
        cycle.received = cycle.received.saturating_add(amount as u64);
    } else {
        cycle.sent = cycle.sent.saturating_add(amount.unsigned_abs());
    }
}
impl Realm {
    pub(super) fn mutual_aid(&mut self, live: &mut City) {
        let mut donors = Vec::new();
        let mut requests = Vec::new();
        for (i, slot) in self.towns.iter_mut().enumerate() {
            let c = slot.as_mut().unwrap_or(&mut *live);
            let Some(state) = c.cycle_mut() else { continue };
            state.transfer = 0;
            if !state.aid {
                continue;
            }
            let shock = state.crop() < 100 || state.demand() < 100 || state.resting() > 0;
            let repairs = c
                .world
                .crises
                .recovery
                .sites
                .values()
                .map(|&n| i64::from(n) * 4)
                .sum::<i64>();
            let famine = c.world.crises.famine();
            let f = &c.world.finance;
            let disaster = repairs > 0 || famine;
            let distressed = shock || disaster;
            if f.unlimited || c.world.trade.closed || (f.households.is_empty() && repairs == 0) {
                continue;
            }
            let (_, paused, failed) = c.world.enterprises.health();
            let dynamic = c.cycle().is_some_and(crisis::Cycle::dynamic);
            let chronic = if dynamic {
                f.households
                    .keys()
                    .filter(|&&id| c.world.wealth.hardship_days(id) >= 3)
                    .count() as u32
            } else {
                0
            };
            let need = u32::from(famine) * 3
                + u32::from(repairs > 0) * 2
                + f.hardship.max(chronic)
                + c.world.economy.relief.missed
                + (paused + failed) as u32;
            // Once a week, cover gaps that persist outside a named shock.
            let recovery = self.book.tick.is_multiple_of(7 * DAY)
                && f.cash - f.debt - f.arrears < (7 * f.spending).max(500) + 100;
            // A dynamic shock can affect affluent towns too. Reserve external
            // funds for towns unable to cover a month and projected losses.
            let gap = (30 * f.spending).max(500)
                + f.debt
                + f.arrears
                + (-f.monthly_net()).max(0)
                + 100
                + repairs
                - f.cash;
            if (distressed || recovery) && need > 0 && (!(dynamic || disaster) || gap > 0) {
                requests.push((need, i));
            } else if !distressed && need == 0 && f.arrears == 0 {
                let reserve = (f.spending * 30).max(500);
                let mut free = f.cash - f.debt - reserve;
                if dynamic {
                    // Retain another month for local shocks and spread any
                    // remaining surplus over a season, including projected losses.
                    free = (free - reserve - (-f.monthly_net()).max(0)) / 90;
                    let m = &self.book.members[i];
                    if m.government.enabled
                        && m.government.elected.is_some()
                        && m.frontier.plan.retrenching()
                    {
                        free = 0;
                    }
                }
                if free > 0 {
                    donors.push((free, i));
                }
            }
        }
        // Largest shortfall first, one pairing per town per day.
        requests.sort_unstable();
        donors.sort_unstable();
        for (need, to) in requests.into_iter().rev() {
            let members = &self.book.members;
            let Some(index) = donors.iter().rposition(|&(_, from)| {
                !members[from].government.sanctions(members[to].id)
                    && !members[to].government.sanctions(members[from].id)
            }) else {
                continue;
            };
            let (free, from) = donors.remove(index);
            let amount = (12 * i64::from(need)).min(60).min(free);
            grant(self.towns[from].as_mut().unwrap_or(&mut *live), -amount);
            grant(self.towns[to].as_mut().unwrap_or(&mut *live), amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::trade::tests::village;
    use super::*;
    fn pair() -> Result<(Realm, City), String> {
        let mut w = Realm::create(721);
        for i in 1..=2 {
            let mut c = village();
            c.finance_action(finance::Action::Markets)?;
            for _ in 0..DAY {
                c.step();
            }
            let mut state = crisis::Cycle::new(i);
            state.aid = true;
            c.world.finance.market.as_mut().unwrap().cycle = Some(state);
            w.add(c, None)?;
        }
        w.activate(0)
    }
    #[test]
    #[ignore = "Three towns across two crisis cycles, run in release"]
    fn crisis_year() -> Result<(), String> {
        let mut realm = Realm::create(721);
        for i in 1..=3 {
            let mut c = village();
            c.finance_action(finance::Action::Markets)?;
            c.finance_action(finance::Action::Hiring)?;
            let mut state = crisis::Cycle::new(i);
            state.aid = true;
            c.world.finance.market.as_mut().unwrap().cycle = Some(state);
            realm.add(c, None)?;
            realm.book.members.last_mut().unwrap().supply = Supply::Delegate;
        }
        let (mut w, mut live) = realm.activate(0)?;
        let (mut low, mut high, mut grants, mut failures, mut crashes) = (100, 0, 0, 0, 0);
        for day in 1..=360 {
            for _ in 0..DAY {
                w.step(&mut live);
            }
            let mut net = 0;
            for i in 0..3 {
                let c = w.town(&live, i);
                assert!(c.valid_finance() && c.valid_textiles() && c.world.economy.conserved());
                let score = c.prosperity().iter().sum::<u32>() / 4;
                low = low.min(score);
                high = high.max(score);
                let state = c.cycle().unwrap();
                failures += usize::from(state.crop() == 0);
                crashes += usize::from(state.demand() == 20);
                net += state.transfer;
                grants += state.transfer.max(0);
            }
            assert_eq!(net, 0);
            if day % 30 == 0 {
                (w, live) = w.stage(&live)?.activate((day / 30) % 3)?;
            }
        }
        println!("Score {low} to {high}, grants {grants}, harvest failures {failures} town-days, demand crashes {crashes} town-days");
        assert_eq!((failures, crashes), (42, 84));
        Ok(())
    }
    #[test]
    fn crisis_aid_dynamic_requests_require_a_financing_gap() -> Result<(), String> {
        let (mut w, mut c) = pair()?;
        c.cycle_mut().unwrap().toggle_events(1);
        for _ in 0..300 {
            assert!(c.cycle_mut().unwrap().extract(1));
        }
        assert_eq!(c.cycle().unwrap().resting(), 1);
        c.world.finance.hardship = 2;
        c.world.finance.cash = 20000;
        let donor = w.towns[1].as_mut().unwrap();
        donor.world.finance.hardship = 0;
        donor.world.economy.relief.missed = 0;
        w.book.tick = 7 * DAY;
        w.mutual_aid(&mut c);
        assert_eq!(c.cycle().unwrap().received, 0);
        c.world.finance.cash = 500;
        w.book.tick += 7 * DAY;
        w.mutual_aid(&mut c);
        assert!(c.cycle().unwrap().received > 0);
        Ok(())
    }
    #[test]
    fn crisis_aid_dynamic_donors_keep_a_second_reserve() -> Result<(), String> {
        let (mut w, mut c) = pair()?;
        c.world.finance.hardship = 2;
        c.world.finance.cash = 500;
        w.book.tick = 7 * DAY;
        let donor = w.towns[1].as_mut().unwrap();
        donor.cycle_mut().unwrap().toggle_events(2);
        donor.world.finance.hardship = 0;
        donor.world.economy.relief.missed = 0;
        let f = &mut donor.world.finance;
        let cushion = f.debt + 2 * (30 * f.spending).max(500) + (-f.monthly_net()).max(0);
        f.cash = cushion;
        w.mutual_aid(&mut c);
        assert_eq!(c.cycle().unwrap().received, 0);
        w.towns[1].as_mut().unwrap().world.finance.cash += 270;
        w.book.tick += 7 * DAY;
        w.mutual_aid(&mut c);
        assert_eq!(c.cycle().unwrap().received, 3);
        Ok(())
    }
    #[test]
    fn crisis_aid_between_shocks_respects_reserves() -> Result<(), String> {
        let (mut w, mut c) = pair()?;
        c.world.finance.cash = 500;
        c.world.finance.hardship = 2;
        let donor = w.towns[1].as_mut().unwrap();
        donor.world.finance.hardship = 0;
        donor.world.economy.relief.missed = 0;
        let f = &mut donor.world.finance;
        let reserve = f.debt + (30 * f.spending).max(500);
        f.cash = reserve + 9;
        w.book.tick = 6 * DAY;
        w.mutual_aid(&mut c);
        assert_eq!(c.cycle().unwrap().received, 0);
        w.book.tick += DAY;
        w.mutual_aid(&mut c);
        assert_eq!(c.cycle().unwrap().received, 9);
        assert_eq!(w.town(&c, 1).world.finance.cash, reserve);
        Ok(())
    }
    #[test]
    fn disaster_reconstruction_grant() -> Result<(), String> {
        let (mut w, mut c) = pair()?;
        let home = *c.world.finance.households.keys().next().unwrap();
        c.flood_damage(home);
        c.world.finance.cash = 0;
        let donor = w.towns[1].as_mut().unwrap();
        donor.world.finance.hardship = 0;
        donor.world.economy.relief.missed = 0;
        donor.world.finance.cash = 50000;
        let sites = c.world.crises.recovery.sites.clone();
        c.repair_day();
        assert_eq!(sites, c.world.crises.recovery.sites);
        w.mutual_aid(&mut c);
        let aid = c.cycle().unwrap().received;
        assert!(aid > 0 && aid <= 60);
        assert_eq!(aid, w.town(&c, 1).cycle().unwrap().sent);
        c.repair_day();
        assert_ne!(sites, c.world.crises.recovery.sites);
        Ok(())
    }
    #[test]
    fn crisis_aid() -> Result<(), String> {
        let (mut w, mut c) = pair()?;
        for _ in 0..10 {
            c.advance_crisis();
        }
        c.world.finance.hardship = 2;
        let donor = w.towns[1].as_mut().unwrap();
        donor.world.finance.hardship = 0;
        donor.world.economy.relief.missed = 0;
        let before = donor.world.finance.cash;
        let wealth = |c: &City| {
            c.world.finance.cash
                + c.world
                    .finance
                    .households
                    .values()
                    .map(|h| h.cash)
                    .sum::<i64>()
        };
        let initial = wealth(&c);
        c.cycle_mut().unwrap().aid = false;
        w.mutual_aid(&mut c);
        assert_eq!(wealth(&c), initial);
        c.cycle_mut().unwrap().aid = true;
        w.mutual_aid(&mut c);
        let paid = before - w.town(&c, 1).world.finance.cash;
        assert!((24..=60).contains(&paid));
        assert_eq!(wealth(&c) - initial, paid);
        assert!(c.valid_finance() && w.town(&c, 1).valid_finance());
        let (w, live) = w.stage(&c)?.activate(1)?;
        assert_eq!(
            live.cycle().unwrap().sent,
            w.town(&live, 0).cycle().unwrap().received
        );
        Ok(())
    }
}
