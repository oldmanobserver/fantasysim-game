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
