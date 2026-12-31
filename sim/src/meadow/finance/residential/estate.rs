use super::*;
const NAMES: [&str; 8] = [
    "Cottage",
    "Improved cottage",
    "Family house",
    "Prosperous home",
    "Manor",
    "Mansion",
    "Grand estate",
    "Family compound",
];
impl HousingMarket {
    pub fn residence(&self, id: Id) -> &'static str {
        NAMES[self.grade(id) as usize]
    }
}
pub(super) fn review_due(id: Id, g: u8, day: u64) -> bool {
    let period = if g < 2 { 14 } else { 90 };
    day % period == u64::from(id) % period
        && day >= [0, 0, 120, 270, 540, 900, 1440, u64::MAX][g as usize]
}
pub(super) fn budget(id: Id, g: u8, cash: i64, wages: i64, n: u32) -> Option<i64> {
    let cost = *[60, 100, 350, 800, 1600, 3200, 6400].get(g as usize)?;
    // More conservative households keep additional savings.
    let buffer = 80 + 30 * i64::from(n) + cost * i64::from(id % 3) / 4;
    (cash >= cost + buffer && (g < 2 || wages > 0 || cash >= cost * 3 + buffer)).then_some(cost)
}
#[test]
fn early_growth() {
    for id in 1..100 {
        assert!((1..=14).any(|day| review_due(id, 0, day)));
        assert!(budget(id, 0, 300, 4, 2).is_some());
        assert!(budget(id, 1, 100, 4, 2).is_none());
        assert!(!review_due(id, 2, 45));
    }
}
