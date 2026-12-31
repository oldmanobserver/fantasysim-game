//! Demand is a planning estimate. Investors can bid beyond it.
use super::*;

fn draw(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capital {
    pub(super) projects: BTreeMap<Id, Project>,
    day: u64,
    committed: [u32; 3],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Project {
    investor: usize,
    cost: i64,
    equity: i64,
    loan: bool,
    settled: bool,
}
impl Capital {
    pub(super) fn settle(
        &mut self,
        id: Id,
        day: u64,
        bank: &mut banking::Banking,
        frozen: bool,
    ) -> i64 {
        let Some(p) = self.projects.get_mut(&id) else {
            return 300;
        };
        if p.loan && !p.settled && !frozen && bank.can_borrow(id) {
            bank.startup_note(id, day);
        } else {
            p.loan = false;
        }
        p.settled = true;
        p.equity + 100 * i64::from(p.loan)
    }
}
const BUDGET: [u32; 3] = [1200, 1800, 2400];
impl City {
    pub(super) fn valid_capital(&self) -> bool {
        let c = &self.world.capital;
        c.day <= self.day()
            && (0..3).all(|i| c.committed[i] <= BUDGET[i])
            && c.projects.iter().all(|(id, p)| {
                p.investor < 3
                    && matches!(p.equity, 200 | 300)
                    && (!p.loan || p.equity == 200)
                    && self.world.lots.get(id).is_some_and(|l| {
                        matches!(l.kind, Farms | Industry | Commerce) && l.progress > 0
                    })
                    && self
                        .world
                        .plots
                        .get(id)
                        .is_some_and(|s| p.cost == 4 * i64::from(s.width) * i64::from(s.depth))
            })
    }
    fn investor(&self, id: Id) -> usize {
        (draw(self.investment_seed(id) ^ self.day()) % 3) as usize
    }
    pub(super) fn underwrite(&mut self, id: Id, k: Use, net: Id, p: Plot) -> bool {
        let d = &self.districts[&net];
        let i = k.service().unwrap();
        let speculative = if self.extraction(id) {
            d.extractors >= d.people.div_ceil(self.effective_capacity(2).max(1))
        } else {
            d.needs[i] == 0
        };
        let investor = self.investor(id);
        let loan = speculative
            && investor == 2
            && !self.world.cycles.frozen()
            && self.world.banking.can_borrow(id);
        let equity = if loan { 200 } else { 300 };
        let day = self.day();
        let capital = &mut self.world.capital;
        if capital.day != day {
            capital.day = day;
            capital.committed = [0; 3];
        }
        // Ordinary demand attracts individual incoming operators. Speculative
        // projects compete for each syndicate's daily subscriptions.
        if speculative {
            if capital.committed[investor] + equity > BUDGET[investor] {
                return false;
            }
            capital.committed[investor] += equity;
        }
        capital.projects.insert(
            id,
            Project {
                investor,
                cost: 4 * i64::from(p.width) * i64::from(p.depth),
                equity: i64::from(equity),
                loan,
                settled: false,
            },
        );
        true
    }

    fn investment_seed(&self, id: Id) -> u64 {
        draw((u64::from(self.world.seed) << 16) | u64::from(id))
    }
    fn market_signal(&self, i: usize, d: &District) -> i64 {
        let local = d.returns[i] / i64::from(d.open[i].max(1));
        let f = &self.world.finance;
        let orders = f.market.as_ref().map_or(0, |m| {
            let unsold = m.supply[i].saturating_sub(m.sold[i]);
            m.price[i] - 14 - i64::from(unsold.min(12))
        });
        (local + orders).clamp(-24, 24)
    }
    fn interest(&self, id: Id, i: usize, d: &District) -> i64 {
        let supply = d.open[i] + d.pending[i];
        let excess = (supply * self.effective_capacity(i)).saturating_sub(d.people);
        let risk = [0, 10, 20][self.investor(id)];
        let food = if i < 2 && d.food_gap { 52 } else { 0 };
        let labour = if d.people == 0 {
            -12
        } else if d.staffed[i] < d.open[i] {
            -9
        } else {
            5
        };
        (12 + risk + food + labour + self.market_signal(i, d)
            - i64::from(excess.min(80)) / 3
            - i64::from(self.world.finance.tax) / 2)
            .clamp(2, 95)
    }

    pub(super) fn investment_review(&self, id: Id, k: Use, d: &District) -> bool {
        if k == Homes {
            return self.world.society.awaiting()
                || d.people < 18
                || d.needs[..2] == [0, 0]
                || self.world.ticks.is_multiple_of(5);
        }
        let Some(i) = k.service() else { return false };
        let needed = if self.extraction(id) {
            d.people.div_ceil(self.effective_capacity(2).max(1)) > d.extractors
        } else {
            d.needs[i] > 0
        };
        if needed || i >= 3 {
            return needed;
        }
        // One review per frontage per day, accelerated while households miss meals.
        let period = if i < 2 && d.food_gap { 24 } else { 720 };
        let seed = self.investment_seed(id);
        let tick = self.world.ticks;
        let slot = (seed % period) / 12 * 12;
        tick % period == slot
            && (draw(seed ^ (tick / period)) % 100) < self.interest(id, i, d) as u64
    }
}

#[test]
fn private_development_competition() {
    let c = City::new(46, [36, 12, 16, 250, 100]);
    let mut d = District {
        people: 12,
        open: [0, 1, 0, 0, 0],
        staffed: [0, 1, 0, 0, 0],
        returns: [0, 10, 0],
        ..Default::default()
    };
    let healthy = c.interest(1, 1, &d);
    d.open[1] = 6;
    d.returns[1] = -60;
    assert!(c.interest(1, 1, &d) < healthy);
    assert!(c.interest(1, 1, &d) > 0);
}
#[test]
fn private_development_borrowing() {
    let mut pool = Capital::default();
    let mut bank = banking::Banking::default();
    for id in [1, 2] {
        pool.projects.insert(
            id,
            Project {
                investor: 2,
                cost: 12,
                equity: 200,
                loan: true,
                settled: false,
            },
        );
    }
    assert_eq!(pool.settle(1, 1, &mut bank, false), 300);
    assert!(!bank.can_borrow(1));
    assert_eq!(pool.settle(2, 1, &mut bank, true), 200);
    assert!(bank.can_borrow(2));
}
#[test]
fn private_development_without_residents() {
    let mut c = City::new(46, [36, 12, 16, 250, 100]);
    c.edit(124, 163, Road);
    c.edit(248, 287, Commerce);
    for _ in 0..1440 {
        c.step();
    }
    assert_eq!(c.total.people, 0);
    assert!(c.total.open[1] > 0);
    assert_eq!(c.total.needs[1], 0);
    assert!(c.valid_finance() && c.valid_banking() && c.valid_capital());
    let mut other = City::new(46, c.capacity);
    other.restore(&c.encode().unwrap()).unwrap();
    for _ in 0..24 {
        c.step();
        other.step();
    }
    assert_eq!(c.encode().unwrap(), other.encode().unwrap());
}
