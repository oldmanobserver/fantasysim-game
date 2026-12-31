//! Cash settlement for provisions. Physical meals and freight stay in Economy.
use super::*;
use std::collections::BTreeSet;

// Growers and shops compete separately within each connected road district.
type Pool = (Id, usize);
#[derive(Default)]
pub(super) struct Auction {
    pub(super) staff: BTreeMap<Id, i64>,
    pub(super) counters: BTreeMap<Id, i64>,
    pub(super) expanded: BTreeSet<Id>,
    entrants: BTreeMap<Pool, Vec<(Id, i64)>>,
    queues: BTreeMap<Pool, BTreeSet<(i64, Id)>>,
}
fn revise(price: i64, target: i64) -> i64 {
    let cap = price / 10;
    price + ((target - price) / 4).clamp(-cap, cap)
}
impl Auction {
    pub(super) fn register(&mut self, district: Id, kind: Use, id: Id, prior: i64) {
        self.entrants
            .entry((district, usize::from(kind == Commerce)))
            .or_default()
            .push((id, prior));
    }
    pub(super) fn publish(&mut self, f: &mut Finance, stock: &BTreeMap<Id, u32>) -> bool {
        let mut changed = false;
        for sellers in self.entrants.values_mut() {
            let pressure = match sellers.len() {
                1 => 65,
                2 => 0,
                _ => -35,
            };
            for (id, previous) in sellers {
                let id = *id;
                let prior = *previous;
                let scarcity = match stock.get(&id).copied().unwrap_or_default() {
                    0 => 70,
                    1..=12 => 15,
                    _ => -40,
                };
                let base = f.price * 50;
                let target = (base + pressure + scarcity).clamp(100, 500);
                let a = f.firms.get_mut(&id).unwrap();
                a.quote = if f.fixed {
                    200
                } else {
                    revise(if prior == 0 { base } else { prior }, target)
                };
                changed |= prior != a.quote;
                *previous = a.quote;
            }
        }
        if changed || self.queues.len() != self.entrants.len() {
            for (&pool, sellers) in &self.entrants {
                let queue = self.queues.entry(pool).or_default();
                queue.clear();
                queue.extend(sellers.iter().map(|&(id, price)| (price, id)));
            }
            return true;
        }
        false
    }
    pub(super) fn choose(
        &mut self,
        district: Id,
        firms: &mut BTreeMap<Id, Account>,
    ) -> ([Option<Id>; 2], [i64; 2]) {
        let mut suppliers = [None; 2];
        // Outside supplier charges four crowns per missing half of the basket.
        let mut prices = [400; 2];
        for slot in 0..2 {
            if let Some(queue) = self.queues.get_mut(&(district, slot)) {
                let (score, id) = queue.pop_first().unwrap();
                let a = firms.get_mut(&id).unwrap();
                suppliers[slot] = Some(id);
                prices[slot] = a.quote;
                a.orders += 1;
                // Customers accept dearer offers as queues grow.
                let delay = if self.expanded.contains(&id) { 4 } else { 8 };
                let extra = self.staff.get(&id).copied().unwrap_or(1) - 1;
                queue.insert((
                    score + (delay - extra - self.counters.get(&id).copied().unwrap_or(0)).max(1),
                    id,
                ));
            }
        }
        (suppliers, prices)
    }
}
impl Finance {
    pub(super) fn valid_competition(&self) -> bool {
        let mut counts = BTreeMap::<Id, u32>::new();
        for home in self.households.values() {
            if home.quote != 0
                || home.orders != 0
                || home.receipts != 0
                || !(0..100).contains(&home.fraction)
            {
                return false;
            }
            for seller in home.suppliers.iter().flatten() {
                if !self.firms.contains_key(seller) {
                    return false;
                }
                *counts.entry(*seller).or_default() += 1;
            }
        }
        let paid = self
            .households
            .values()
            .map(|a| i128::from(a.sales))
            .sum::<i128>();
        let local = self
            .firms
            .values()
            .map(|a| i128::from(a.receipts))
            .sum::<i128>();
        local <= paid
            && self.firms.iter().all(|(id, a)| {
                a.fraction == 0
                    && a.suppliers == [None; 2]
                    && (0..=LIMIT).contains(&a.receipts)
                    && a.orders == counts.get(id).copied().unwrap_or_default()
                    && (if a.quote == 0 {
                        a.orders == 0
                    } else if self.last_fixed {
                        a.quote == 200
                    } else {
                        (100..=500).contains(&a.quote)
                    })
            })
    }
}
impl City {
    pub fn competition_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let mode = |fixed| if fixed { "Fixed" } else { "Open" };
        let mut sellers: Vec<_> = f.firms.iter().filter(|(_, a)| a.quote > 0).collect();
        sellers.sort_by_key(|(_, a)| std::cmp::Reverse(a.orders));
        let imports = f
            .households
            .values()
            .filter(|h| h.suppliers.contains(&None))
            .count();
        let mut lines = vec![
            format!("Next review   {}", mode(f.fixed)),
            format!(
                "Day {}   {}   {} sellers",
                f.through,
                mode(f.last_fixed),
                sellers.len()
            ),
            format!("Homes buying outside   {imports}"),
            "Cheaper, shorter queues win.".into(),
            "Fixed rate   2 crowns per seller".into(),
            "Outside rate   4 crowns per gap".into(),
            "Need staffed farms and shops.".into(),
            "Seller    Price  Orders  Local crowns".into(),
        ];
        for (&id, a) in sellers.iter().take(4).copied() {
            let sector = if self.world.lots.get(&id).is_some_and(|l| l.kind == Farms) {
                "Farm"
            } else {
                "Shop"
            };
            lines.push(format!(
                "{sector} {id}  {}.{:02}   {}   {}",
                a.quote / 100,
                a.quote % 100,
                a.orders,
                a.receipts
            ));
        }
        if let Some(id) = selected.filter(|&s| s < SIZE).map(|s| self.root(s)) {
            if let Some(h) = f.households.get(&id) {
                let label = |s: Option<Id>| s.map_or("outside".to_string(), |n| n.to_string());
                lines.push(format!("Home {id}   Paid {}", h.sales));
                lines.push(format!(
                    "Farm {}   Shop {}",
                    label(h.suppliers[0]),
                    label(h.suppliers[1])
                ));
                return lines;
            }
            if let Some(a) = f.firms.get(&id) {
                lines.push(format!("Firm {id}   Cash {}", a.cash));
                if a.quote > 0 {
                    lines.push(format!(
                        "Bid {}.{:02}   Orders {}",
                        a.quote / 100,
                        a.quote % 100,
                        a.orders
                    ));
                } else {
                    lines.push("No local offer last review".into());
                }
                lines.push(format!("Sales {}   Payroll {}", a.sales, a.wages));
                lines.push(format!(
                    "Costs {}   Net {:+} crowns",
                    a.overhead,
                    a.profit()
                ));
                return lines;
            }
        }
        lines.push("Select a home or business.".into());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prices_respond_gradually_and_sellers_compete() {
        assert_eq!(revise(1000, 1600), 1100);
        assert_eq!(revise(1000, 1200), 1050);
        let mut f = Finance::default();
        let mut auction = Auction::default();
        for id in [1, 2] {
            f.firms.insert(id, Account::default());
            auction.register(17, Commerce, id, 200);
        }
        auction.publish(&mut f, &BTreeMap::from([(2, 80)]));
        assert!(f.firms[&2].quote < f.firms[&1].quote);
        assert_eq!(auction.choose(9, &mut f.firms).0, [None, None]);
        for _ in 0..8 {
            auction.choose(17, &mut f.firms);
        }
        assert!(f.firms[&2].orders > f.firms[&1].orders);
        assert!(f.firms[&1].orders > 0);
    }
    #[test]
    fn public_tariff_changes_bills_and_restores() {
        let mut city = neighborhood(46, [36, 12, 16, 30, 24]);
        for _ in 0..80 {
            city.step();
        }
        city.project(1, None);
        let mut open = city.clone();
        city.finance_action(Action::FairPrice).unwrap();
        open.project(1, None);
        city.project(1, None);
        let f = &city.world.finance;
        assert!(f.firms.values().any(|a| a.quote == 200 && a.receipts > 0));
        assert!(f
            .households
            .iter()
            .any(|(id, h)| h.sales != open.world.finance.households[id].sales));
        assert!(city.valid_finance() && open.valid_finance());
        let archive = city.encode().unwrap();
        let mut copy = city.clone();
        copy.restore(&archive).unwrap();
        for c in [&mut city, &mut copy] {
            c.project(5, None);
        }
        assert_eq!(city.world, copy.world);
        copy.world.finance.firms.values_mut().next().unwrap().quote = 501;
        assert!(!copy.valid_finance());
    }
}
