use super::*;
pub(super) const NAMES: [&str; 8] = [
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

impl City {
    fn extend_plot(&mut self, id: Id, p: Plot) {
        // Changing frontage must never roll a new founding household.
        let base = self.family(id).0 - self.world.society.arrival(id);
        self.world.society.grown_family(id, base);
        self.claim(id, p);
    }
    fn extension(&self, id: Id, g: u8) -> Option<Plot> {
        let old = self.world.plots[&id];
        let (w, d) = [(1, 1), (1, 2), (2, 2), (3, 3), (4, 4), (5, 5), (5, 5)][g as usize];
        let rule = self.zone_rule(id);
        for reverse in [old.reverse, !old.reverse] {
            let p = Plot {
                width: w.max(old.width),
                depth: d.max(old.depth),
                reverse,
                ..old
            };
            let cells = p.cells(id);
            if !cells.is_empty()
                && old.cells(id).iter().all(|i| cells.contains(i))
                && cells.iter().all(|&i| {
                    self.root(i) == id
                        || (self.root(i) == i
                            && self
                                .world
                                .lots
                                .get(&i)
                                .is_some_and(|l| l.kind == Homes && l.progress == 0)
                            && !self.world.plots.contains_key(&i)
                            && self.zone_rule(i) == rule
                            && self.can_zone(i, Homes)
                            && self.permits_vertical(i, rule))
                })
            {
                return Some(p);
            }
        }
        None
    }
    pub(super) fn expand_home(&mut self, id: Id, g: u8, cost: i64) {
        let plot = self.extension(id, g);
        if g >= 3 && plot.is_none() {
            return;
        }
        if let Some(p) = plot {
            self.extend_plot(id, p);
        }
        let end = self.day() + 3 + u64::from(g) * 5;
        let f = &mut self.world.finance;
        f.households.get_mut(&id).unwrap().cash -= cost;
        f.outside += cost;
        f.housing.as_mut().unwrap().projects.insert(id, end);
    }
}
#[test]
fn adjoining_land() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(0, 5, Road);
    c.edit(124, 124, Homes);
    for _ in 0..720 {
        c.step();
    }
    assert!(c.extension(124, 1).is_none());
    c.restore(&c.encode().unwrap()).expect("baseline");
    c.edit(248, 248, Homes);
    let p = c.extension(124, 1).unwrap();
    let before = c.family(124);
    c.extend_plot(124, p);
    assert_eq!(before, c.family(124));
    assert_eq!(c.root(248), 124);
    assert!(c.extension(124, 3).is_none());
    c.restore(&c.encode().unwrap()).unwrap();
    assert_eq!(c.root(248), 124);
}

#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Deed {
    pub(super) since: u64,
    pub(super) transfers: u32,
    pub(super) history: Vec<(u64, u64, u64)>,
}
impl HousingMarket {
    pub(in crate::meadow) fn pass_deed(&mut self, id: Id, day: u64, old: u64, new: u64) {
        if !self.owns(id) {
            return;
        }
        let deed = self.deeds.entry(id).or_insert_with(|| Deed {
            since: day,
            ..Default::default()
        });
        deed.transfers = deed.transfers.saturating_add(1);
        if deed.history.len() == 32 {
            deed.history.remove(0);
        }
        deed.history.push((day, old, new));
    }
}
#[test]
fn deed_keeps_mortgage() {
    let mut m = HousingMarket::default();
    m.contracts.insert(
        12,
        Tenure {
            owned: true,
            debt: 40,
            ..Default::default()
        },
    );
    m.pass_deed(12, 60, 2, 9);
    assert_eq!(m.contracts[&12].debt, 40);
    assert_eq!(m.deeds[&12].history, [(60, 2, 9)]);
    m.remove(12);
    assert!(m.deeds.is_empty());
}

pub(super) fn upkeep(grade: u8, a: &mut Account, outside: &mut i64) -> bool {
    let cost = i64::from(grade.saturating_sub(2)).pow(2) * 4;
    if a.cash < cost + 50 {
        return false;
    }
    a.cash -= cost;
    *outside += cost;
    true
}
#[test]
fn upkeep_preserves_food_money() {
    let mut a = Account {
        cash: 150,
        ..Default::default()
    };
    let mut outside = 0;
    assert!(upkeep(7, &mut a, &mut outside));
    assert!(!upkeep(7, &mut a, &mut outside));
    assert_eq!((a.cash, outside), (50, 100));
}
