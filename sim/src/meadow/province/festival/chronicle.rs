//! One shared review after all district clocks advance. Never run twice when changing view.
use super::*;
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::meadow::province) struct Chronicle {
    moves: u64,
}
impl Chronicle {
    pub(in crate::meadow::province) fn valid(&self) -> bool {
        self.moves < u64::MAX
    }
    fn migrate(&mut self, from: u16, a: &mut City, b: &mut City, bonus: u32) {
        if !a.world.society.permits_migration() || !b.world.society.permits_migration() {
            return;
        }
        let Some((score, _)) = b.lodging() else {
            return;
        };
        // The destination is exclusively borrowed and its lodging cannot change during transfer.
        let Some(party) = a.volunteer(1 + u64::from(a.world.seed), u64::from(from), score + bonus)
        else {
            return;
        };
        if !b.host_migrant(&party) {
            a.receive(party);
            return;
        }
        self.moves += 1;
    }
}
impl City {
    pub(in crate::meadow) fn review_region(&mut self) {
        let now = self.region_tick();
        if now % 720 != 360 || self.province.as_ref().is_none_or(|p| p.others.is_empty()) {
            return;
        }
        let mut pairs = std::collections::BTreeSet::new();
        for (a, _, b, _) in self.regional_links() {
            pairs.insert((a, b));
        }
        let routes: Vec<_> = pairs
            .into_iter()
            .filter(|&(a, b)| self.journey_path(a, b).is_some())
            .collect();
        let mut p = self.province.take().unwrap();
        let active = p.state.active;
        let book = &mut p.state.chronicle;
        let mut used = std::collections::BTreeSet::new();
        for (a, b) in routes {
            let (from, to) = if (now / 720 + u64::from(a)).is_multiple_of(2) {
                (a, b)
            } else {
                (b, a)
            };
            if used.contains(&from) || used.contains(&to) {
                continue;
            }
            let before = book.moves;
            let mut review =
                |source: &mut City, target: &mut City| book.migrate(from, source, target, 0);
            if from == active {
                review(self, p.others.get_mut(&to).unwrap());
            } else if to == active {
                review(p.others.get_mut(&from).unwrap(), self);
            } else {
                let mut source = p.others.remove(&from).unwrap();
                review(&mut source, p.others.get_mut(&to).unwrap());
                p.others.insert(from, source);
            }
            if book.moves > before {
                used.extend([from, to]);
            }
        }
        self.province = Some(p);
    }
}
#[test]
fn migrant_keeps_identity_and_population() -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let id = tile(44, 46).unwrap();
    city.author(creator::Action::Village, id, id)?;
    for _ in 0..720 {
        city.step();
    }
    let mut other = city.clone();
    let n = city.total.people;
    let mut book = Chronicle::default();
    book.migrate(7, &mut city, &mut other, 500);
    assert_eq!(book.moves, 1);
    assert_eq!(n * 2, city.total.people + other.total.people);
    other.restore(&other.encode()?)?;
    assert!(other.world.economy.residents.keys().any(|&id| other
        .world
        .society
        .passport(47, 8, id)
        .map
        == 7));
    Ok(())
}
