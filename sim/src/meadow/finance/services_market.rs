//! Discretionary household spending clears after essentials and before firm taxes.
use super::*;

fn spending_limit(home: &Account, price: i64) -> i64 {
    let surplus = (home.cash - 30 * price.max(home.sales)).max(0);
    (home.wages / 3 + surplus / 90).min(24).min(surplus)
}

impl Finance {
    pub(super) fn local_services(
        &mut self,
        plan: &Projection,
        lots: &BTreeMap<Id, Lot>,
        plots: &BTreeMap<Id, Plot>,
        network: &[Id],
        day: u64,
    ) {
        // Only staffed, reachable shops and workshops can take repairs and
        // service orders. Each worker can cover up to two small orders.
        let mut desks = BTreeMap::<Id, Vec<Id>>::new();
        for &(site, _, _) in &plan.jobs {
            if !self.firms.contains_key(&site) || !matches!(lots[&site].kind, Commerce | Industry) {
                continue;
            }
            let district = network[plots[&site].front as usize];
            if district != SIZE {
                desks.entry(district).or_default().extend([site; 2]);
            }
        }
        for list in desks.values_mut() {
            let offset = day as usize % list.len();
            list.rotate_left(offset);
        }
        // Rotate household priority as well when local capacity is scarce.
        let offset = day as usize % self.households.len().max(1);
        let (first, rest) = plan.districts.split_at(offset);
        let mut homes = self.households.values_mut();
        let early: Vec<_> = homes.by_ref().take(offset).collect();
        for (home, district) in homes.zip(rest).chain(early.into_iter().zip(first)) {
            let cost = spending_limit(home, self.price);
            if cost == 0 {
                continue;
            }
            let Some(site) = desks.get_mut(district).and_then(Vec::pop) else {
                continue;
            };
            let firm = self.firms.get_mut(&site).unwrap();
            home.cash -= cost;
            home.sales += cost;
            firm.cash += cost;
            firm.sales += cost;
            firm.receipts += cost;
        }
    }
}
#[test]
fn service_orders_protect_food_reserves() {
    let mut home = Account {
        cash: 120,
        wages: 60,
        sales: 4,
        ..Default::default()
    };
    assert_eq!(spending_limit(&home, 3), 0);
    home.cash += 7;
    assert_eq!(spending_limit(&home, 3), 7);
    home.cash += 900;
    assert_eq!(spending_limit(&home, 3), 24);
}

#[test]
fn service_orders_use_only_local_staff_and_existing_money() {
    let mut f = Finance::default();
    let plan = Projection {
        jobs: vec![(1, 2, 0)],
        districts: vec![3, 3, 3, 4],
        ..Default::default()
    };
    for h in 2..6 {
        f.households.insert(
            h,
            Account {
                cash: 1000,
                wages: 60,
                ..Default::default()
            },
        );
    }
    f.firms.insert(1, Account::default());
    let lots = BTreeMap::from([(
        1,
        Lot {
            kind: Industry,
            progress: 6,
        },
    )]);
    let plots = BTreeMap::from([(
        1,
        Plot {
            front: 0,
            width: 1,
            depth: 1,
            reverse: false,
        },
    )]);
    f.local_services(&plan, &lots, &plots, &[3], 1);
    assert_eq!(f.firms[&1].sales, 48);
    assert_eq!(f.households[&5].cash, 1000);
    assert_eq!(
        f.households.values().map(|a| a.cash).sum::<i64>() + f.firms[&1].cash,
        4000
    );
}
