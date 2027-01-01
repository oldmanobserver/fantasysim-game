use super::*;
use std::collections::BTreeSet;
impl City {
    pub fn staffing_audit(&self) -> Vec<String> {
        let w = &self.world;
        let mut staff = BTreeSet::new();
        let mut conflicts = 0;
        let mut vacant = 0;
        let mut posts = 0;
        for (crew, need) in w
            .services
            .sites
            .values()
            .filter(|s| s.progress == 6 && s.staffing != 2)
            .map(|s| (&s.workers, s.kind.required()))
            .chain(
                w.castle
                    .estates
                    .values()
                    .map(|e| (&e.workers, e.kind.required())),
            )
        {
            posts += 1;
            vacant += (need as usize).saturating_sub(crew.len());
            for id in crew {
                if !staff.insert(*id) || !w.economy.residents.contains_key(id) {
                    conflicts += 1;
                }
            }
        }
        let camp = w.camp.as_ref().map_or(0, |c| {
            conflicts += c
                .people
                .keys()
                .filter(|p| w.economy.residents.contains_key(*p))
                .count();
            c.people.len()
        });
        let mut report = vec![
            format!("{} in town / {camp} in camp", w.economy.residents.len()),
            format!("{posts} sites / {} staff", staff.len()),
            format!("{vacant} open posts / {conflicts} conflicts"),
        ];
        if let Some(c) = &w.camp {
            report.push(c.summary());
        }
        report
    }
}
#[test]
fn accountability_camp_is_counted_once() {
    let mut city = City::new_game(3, [8; 5]);
    city.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Wilderness, &mut city, 6000, 1).unwrap());
    let lines = city.staffing_audit();
    assert_eq!(lines[0], "0 in town / 6 in camp");
    assert!(lines[2].ends_with("0 conflicts"));
}
