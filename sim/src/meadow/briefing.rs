//! Read-only council figures. Keep current deprivation separate from forecasts.
use super::*;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MealSignal {
    pub tick: u64,
    pub short: u32,
    pub first: Option<Id>,
    pub missed: u32,
}
impl City {
    pub fn meal_signal(&self, network: Option<Id>) -> MealSignal {
        let e = &self.world.economy;
        let mut r = MealSignal {
            tick: self.world.ticks,
            ..Default::default()
        };
        for &id in self.world.plots.keys() {
            if network.is_some() && self.district(id) != network {
                continue;
            }
            let l = self.world.lots[&id];
            if l.kind == Homes && l.built() && self.hungry(id) {
                r.first.get_or_insert(id);
                r.short += 1;
            }
        }
        if e.relief.missed > 0 {
            r.missed = if network.is_none() {
                e.relief.missed
            } else {
                e.relief
                    .last_shortage
                    .iter()
                    .filter(|(h, _)| self.district(**h) == network)
                    .map(|(_, n)| *n)
                    .sum()
            };
        }
        r
    }
}
#[test]
fn phase413_seats_are_not_visits() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.total.people = 60;
    city.total.pupils = 21;
    city.total.open[3] = 2;
    city.total.pending[4] = 1;
    city.districts.insert(0, city.total.clone());
    let s = city.planning_totals(None);
    let care = &s.services[3];
    assert_eq!((care.nominal, care.covered, care.short), (60, 0, 60));
    assert_eq!((s.services[4].demand, s.services[4].queued), (21, 1));
    assert_eq!(s.tick, city.meal_signal(None).tick);
}
