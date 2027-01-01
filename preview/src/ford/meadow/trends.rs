//! Read-only midnight samples. No changes to the world or save format.
use super::*;
#[derive(Default)]
pub(super) struct Trends {
    pub rows: std::collections::VecDeque<Sample>,
    pub metric: usize,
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
}
