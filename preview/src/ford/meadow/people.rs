//! The directory, family tree and observation card use the same stable IDs.
use super::super::ui::{Canvas, BG, GOLD, SOFT};
use super::*;
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Star(u64),
    Watch(u64),
    Kin(u64),
    Filter(usize),
    Random,
    Alerts,
    Dismiss,
}
use Action::*;
#[derive(Default)]
pub(super) struct State {
    filter: [usize; 5],
    muted: bool,
    previous: BTreeMap<u64, Snapshot>,
    news: VecDeque<String>,
}
struct Snapshot {
    name: String,
    home: Id,
    job: Option<Id>,
    partner: Option<u64>,
    children: usize,
    stage: &'static str,
}
const OPTIONS: [&[&str]; 5] = [
    &["Everyone", "Favorites"],
    &[
        "All jobs", "Farm", "Market", "Workshop", "Services", "No job",
    ],
    &[
        "All roots",
        "Human",
        "Dwarf",
        "Elf",
        "Gnome",
        "Halfling",
        "Draconian",
        "Orc",
        "Goblin",
        "Mixed roots",
    ],
    &["All ages", "Child", "Adult", "Elder"],
    &["All balances", "Under 100", "100 to 499", "500 or more"],
];
// Filters match a single inherited bit, including people with mixed roots.
// Keep the mixed-only selection outside the eight ancestry bits.
fn matches_roots(mask: u8, option: usize) -> bool {
    match option {
        0 => true,
        1..=8 => mask & (1 << (option - 1)) != 0,
        9 => mask.count_ones() > 1,
        _ => false,
    }
}
pub(super) fn rows(g: &Meadow) -> Vec<(&'static str, u64)> {
    let city = &g.city;
    if g.tray == 46 {
        return city
            .journal_id(g.selected, g.resident_index)
            .map(|id| city.family_links(id))
            .unwrap_or_default();
    }
    let [favorites, job, roots, age, money] = g.people.filter;
    let query = g.search_name.to_ascii_lowercase();
    city.world
        .economy
        .residents
        .iter()
        .filter_map(|(&id, r)| {
            if favorites != 0 && !city.world.journals.favorites.contains(&id)
                || !matches_roots(r.ancestry, roots)
                || age != 0 && city.resident_stage(id) != OPTIONS[3][age]
            {
                return None;
            }
            if job != 0 {
                let kind = match city.workplace_site(id) {
                    None => 5,
                    Some(i) => match city.world.lots.get(&i).map(|l| l.kind) {
                        Some(Farms) => 1,
                        Some(Commerce) => 2,
                        Some(Industry) => 3,
                        _ => 4,
                    },
                };
                if job != kind {
                    return None;
                }
            }
            if money != 0 {
                let balance = city
                    .world
                    .finance
                    .households
                    .get(&r.home)
                    .map_or(0, |a| a.cash);
                if money
                    != match balance {
                        ..100 => 1,
                        100..500 => 2,
                        _ => 3,
                    }
                {
                    return None;
                }
            }
            if !query.is_empty() && !city.resident_name(id).to_ascii_lowercase().contains(&query) {
                return None;
            }
            Some(("Resident", id))
        })
        .collect()
}
pub(super) fn filters(c: &mut Canvas<Button>, g: &Meadow, family: bool) {
    if family {
        c.text(
            50.,
            131.,
            0,
            "Choose a name for the journal or Family to continue through living relatives.",
            SOFT,
        );
        c.button(
            [798., 72., 200., 36.],
            "All residents",
            Button::Directory(0),
            false,
        );
    } else {
        for (i, labels) in OPTIONS.iter().enumerate() {
            let k = g.people.filter[i];
            c.button(
                [48. + i as f32 * 157., 122., 149., 36.],
                labels[k],
                Button::People(Filter(i)),
                k != 0,
            );
        }
        c.button(
            [840., 122., 180., 36.],
            "Random match",
            Button::People(Random),
            false,
        );
        c.button(
            [1030., 122., 192., 36.],
            if g.people.muted {
                "Alerts off"
            } else {
                "Favorite alerts"
            },
            Button::People(Alerts),
            !g.people.muted,
        );
        c.button(
            [798., 74., 200., 36.],
            "Clear filters",
            Button::People(Filter(5)),
            false,
        );
    }
}
impl Meadow {
    pub(super) fn people_action(&mut self, action: Action) {
        self.hud = true;
        match action {
            Star(id) => {
                if !self.city.world.economy.residents.contains_key(&id) {
                    return;
                }
                let stars = &mut self.city.world.journals.favorites;
                if !stars.insert(id) {
                    stars.remove(&id);
                }
                self.favorite_updates();
            }
            Kin(id) => {
                self.act(Button::Journal(id));
                self.act(Button::Family(0));
            }
            Watch(id) => {
                if !self.city.world.economy.residents.contains_key(&id) {
                    return;
                }
                self.act(Button::Tool(Inspect));
                self.start_observing(id);
                self.zoom = 6.;
            }
            Filter(i) => {
                if i == OPTIONS.len() {
                    self.search_name.clear();
                    self.people.filter = [0; 5];
                } else {
                    let k = &mut self.people.filter[i];
                    *k = (*k + 1) % OPTIONS[i].len();
                }
                self.directory_page = 0;
            }
            Random => {
                let choices = rows(self);
                let mut bytes = [0; 8];
                if !choices.is_empty() && getrandom::fill(&mut bytes).is_ok() {
                    self.people_action(Watch(
                        choices[u64::from_ne_bytes(bytes) as usize % choices.len()].1,
                    ));
                }
            }
            Alerts => {
                self.people.muted = !self.people.muted;
                self.people.news.clear();
            }
            Dismiss => {
                self.people.news.pop_front();
            }
        }
    }
    pub(super) fn favorite_updates(&mut self) {
        let city = &self.city;
        let state = &mut self.people;
        let favorites = &city.world.journals.favorites;
        if favorites.is_empty() && state.previous.is_empty() {
            return;
        }
        let mut current = BTreeMap::new();
        for &id in favorites {
            let Some(r) = city.world.economy.residents.get(&id) else {
                continue;
            };
            let (partner, children) = city.family_summary(id);
            let snap = Snapshot {
                name: city.resident_name(id),
                home: r.home,
                job: city.workplace_site(id),
                partner,
                children,
                stage: city.resident_stage(id),
            };
            if let Some(old) = state.previous.remove(&id) {
                for (changed, event) in [
                    (snap.children > old.children, "welcomed a child"),
                    (snap.partner != old.partner && partner.is_some(), "married"),
                    (snap.stage != old.stage, "entered a new life stage"),
                    (snap.home != old.home, "moved home"),
                    (snap.job != old.job, "changed employment"),
                ] {
                    if changed && !state.muted {
                        state.news.push_back(format!("{}  /  {}", snap.name, event));
                    }
                }
            }
            current.insert(id, snap);
        }
        for (&id, old) in &state.previous {
            if !state.muted && !city.world.economy.residents.contains_key(&id) {
                state
                    .news
                    .push_back(format!("{} is no longer in town", old.name));
            }
        }
        state.previous = current;
        while state.news.len() > 12 {
            state.news.pop_front();
        }
    }
}
pub(super) fn notice(c: &mut Canvas<Button>, g: &Meadow) {
    if g.tray != 0 || g.guided() || !ribbon::standard(g) {
        return;
    }
    if let Some(note) = g.people.news.front() {
        c.panel([360., 58., 560., 42.], BG);
        c.fitted(372., 71., 455., 0, note, GOLD);
        c.button([836., 62., 78., 34.], "OK", Button::People(Dismiss), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_root_filter_includes_mixed_households() {
        for mask in 1..=u8::MAX {
            let selected = (1..=8).filter(|&i| matches_roots(mask, i)).count();
            assert_eq!(selected as u32, mask.count_ones());
            assert_eq!(matches_roots(mask, 9), selected > 1);
            assert_eq!(
                observer_sim::meadow::heritage_label(mask)
                    .split('/')
                    .count(),
                selected
            );
        }
        assert_eq!(&OPTIONS[2][1..=8], &observer_sim::meadow::PEOPLES);
    }

    #[test]
    fn cycle_directory_filters_and_clear_without_losing_favorites() -> Result<(), String> {
        let mut g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
        let id = *g.city.world.economy.residents.keys().next().unwrap();
        g.people_action(Star(id));
        g.people_action(Filter(0));
        let save = g.city.encode()?;
        g.city.restore(&save)?;
        assert_eq!(rows(&g), [("Resident", id)]);
        // Exercise a mixed resident in the same directory, including the high bit.
        g.city
            .world
            .economy
            .residents
            .get_mut(&id)
            .unwrap()
            .ancestry = 8 | 128;
        for selected in 1..OPTIONS[2].len() {
            g.people_action(Filter(2));
            assert_eq!(!rows(&g).is_empty(), matches!(selected, 4 | 8 | 9));
        }
        g.people_action(Filter(2));
        assert_eq!(g.people.filter[2], 0);
        g.people_action(Filter(5));
        assert_eq!(rows(&g).len(), g.city.world.economy.residents.len());
        assert!(g.city.world.journals.favorites.contains(&id));
        Ok(())
    }

    #[test]
    fn favorites_survive_save_filter_and_observe() -> Result<(), String> {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        g.capture("vale_venues");
        let id = *g.city.world.economy.residents.keys().next().unwrap();
        g.act(Button::Directory(0));
        g.people_action(Star(id));
        let bytes = g.city.encode()?;
        g.people_action(Star(id));
        assert!(g.city.world.journals.favorites.is_empty());
        g.city.restore(&bytes)?;
        g.favorite_updates();
        g.people_action(Filter(0));
        assert_eq!(rows(&g), [("Resident", id)]);
        panel::draw(&mut g);
        assert!(g
            .buttons
            .iter()
            .any(|(_, a)| *a == Button::People(Watch(id))));
        g.people_action(Random);
        assert_eq!(g.observation.selected, Some(id));
        assert!(g.observing());
        g.people_action(Kin(id));
        assert_eq!(g.tray, 46);
        assert_eq!(rows(&g), g.city.family_links(id));
        g.people.previous.get_mut(&id).unwrap().home = SIZE;
        g.favorite_updates();
        assert!(g.people.news.front().unwrap().contains("moved"));
        g.people_action(Alerts);
        assert!(g.people.news.is_empty());
        Ok(())
    }
}
