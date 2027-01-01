//! Read-only midnight samples. No changes to the world or save format.
use super::*;
#[derive(Default)]
pub(super) struct Trends {
    pub rows: std::collections::VecDeque<Sample>,
    pub metric: usize,
    seen: u16,
}
pub(super) struct Sample {
    pub day: u64,
    pub values: [i64; 12],
    pub statement: finance::Statement,
}
pub(super) const LABELS: [&str; 12] = [
    "Income",
    "Expenses",
    "Profit / loss",
    "Cash",
    "Home tax",
    "Shop tax",
    "Industry tax",
    "Farm tax",
    "Non-tax income",
    "Payroll",
    "Businesses",
    "Population",
];
impl Trends {
    /// Only controlled labels and aggregates. Never serialize the city or user text.
    pub fn report(&self, city: &City) -> serde_json::Value {
        use serde_json::json;
        let w = &city.world;
        let f = &w.finance;
        let mut sectors = [[0_i64; 5]; 3];
        for (id, a) in &f.firms {
            let i = match w.lots.get(id).map(|l| l.kind) {
                Some(Farms) => 0,
                Some(Commerce) => 1,
                Some(Industry) => 2,
                _ => continue,
            };
            let v = &mut sectors[i];
            v[0] += 1;
            v[1] += a.sales;
            v[2] += a.trading_margin();
            v[3] += i64::from(a.trading_margin() > 0);
            v[4] += a.wages;
        }
        let mut services = std::collections::BTreeMap::new();
        for s in w.services.sites.values().filter(|s| s.progress == 6) {
            let v = services.entry(s.kind.label()).or_insert([0_u64; 5]);
            v[0] += 1;
            v[1] += u64::from(s.staff);
            v[2] += 12 * u64::from(s.staff);
            v[3] += u64::from(s.daily_upkeep());
            v[4] += u64::from(s.served);
        }
        let recent: Vec<_> = f
            .daily_balances()
            .chain([f.net])
            .rev()
            .zip(f.receipts.iter().copied().chain([f.revenue]).rev())
            .take(if f.booked_day() > 0 { 30 } else { 0 })
            .map(|(net, income)| [income, income - net, net])
            .collect();
        let details: Vec<_> = self
            .rows
            .iter()
            .rev()
            .take(30)
            .filter(|s| s.day <= f.booked_day())
            .map(|s| json!([s.day, s.values[11], s.statement]))
            .collect();
        json!({
         "version":env!("CARGO_PKG_VERSION"),"day":f.booked_day(),"mode":city.difficulty_name(),"unlimited":f.unlimited,
         "cash":f.cash,"debt":f.debt,"arrears":f.arrears,"interest":f.interest,"construction":f.construction,
         "tax":f.tax,"sector_rates":f.sector_rates,"strike":city.tax_strike(),"exports":f.exports,
         "funding_requested_active":[f.funding,city.finance_budget()],"service_budgets":city.allocations(),
         "live_settled_homes":[city.total.households as usize,f.households.len()],"hardship":f.hardship,
         "statement":f.breakdown,"newest_income_expenses_net":recent,"session_day_people_statement":details,
         "trend_7_30":[f.weekly_net(),f.monthly_net()],
         "license_young_earnings_reserves_ready_off":city.license_readiness(),
         "farm_shop_industry_count_sales_margin_profitable_wages":sectors,
         "sites_staff_basePay_upkeep_served":services,"regional_supply_sold_mill":f.market.as_ref().map(|m|(m.supply,m.sold,m.mill))
        })
    }
    pub fn milestone(&mut self) -> Option<String> {
        let last = self.rows.back()?;
        let d = &last.statement;
        let net = last.values[2];
        let mut first = None;
        for (i, (hit, label)) in [
            (net >= 1000, "1,000 crown surplus"),
            (net >= 100, "100 crown surplus"),
            (
                self.rows.len() >= 7 && self.rows.iter().rev().take(7).all(|s| s.values[2] > 0),
                "Seven profitable days",
            ),
            (net > 0, "Operating surplus"),
            (d.licenses > 0, "License income"),
            (d.tourism > 0, "Visitor fees"),
            (d.events > 0, "Sports income"),
            (d.exchange + d.duties > 0, "Trade income"),
            (d.rent > 0, "Rental income"),
        ]
        .into_iter()
        .enumerate()
        {
            if hit && self.seen & (1 << i) == 0 {
                self.seen |= 1 << i;
                first.get_or_insert(label);
            }
        }
        first.map(|s| format!("Treasury / {s}. Open Income opportunities for details."))
    }
    pub fn record(&mut self, city: &City) {
        let f = &city.world.finance;
        let day = f.booked_day();
        if day == 0 {
            return;
        }
        if self.rows.back().is_some_and(|s| s.day + 1 != day) {
            self.rows.clear();
        }
        let d = &f.breakdown;
        let values = [
            f.revenue,
            f.spending,
            f.net,
            f.cash,
            d.homes,
            d.firms[1],
            d.firms[2],
            d.firms[0],
            d.licenses + d.rent + d.exchange + d.events + d.tourism,
            d.payroll,
            f.firms.len() as i64,
            city.total.people.into(),
        ];
        if self.rows.len() == 365 {
            self.rows.pop_front();
        }
        self.rows.push_back(Sample {
            day,
            values,
            statement: d.clone(),
        });
    }
}
#[test]
fn bounded_session() {
    let mut city = City::new(46, [36, 12, 16, 250, 100]);
    let mut t = Trends::default();
    for _ in 0..368 {
        city.project(1, None);
        t.record(&city);
    }
    assert_eq!(t.rows.len(), 365);
    let before = city.world.clone();
    let report = t.report(&city);
    assert!(before == city.world);
    for key in ["newest_income_expenses_net", "session_day_people_statement"] {
        assert_eq!(report[key].as_array().unwrap().len(), 30);
    }
    assert!(!report.to_string().contains("residents"));
    assert_eq!(
        t.rows.back().unwrap().statement,
        city.world.finance.breakdown
    );
    t.record(&city);
    assert_eq!(t.rows.len(), 1);
    t.rows.back_mut().unwrap().values[2] = 1000;
    assert!(t.milestone().is_some());
    assert!(t.milestone().is_none());
}
