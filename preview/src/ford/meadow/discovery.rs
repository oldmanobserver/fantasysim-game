//! Observe the player's settlement. Offers have no gameplay effects.
use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;
use std::collections::{BTreeSet, VecDeque};
const OFF: u64 = 1 << 63;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Learn,
    Dismiss,
}
#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
enum Event {
    Crowding,
    Birth,
    Business,
    Horse,
    Winter,
    Wages,
    Trade,
    Election,
    Neighbor,
    Inheritance,
}
use Event::*;
impl Event {
    fn bit(self) -> u64 {
        1 << self as u8
    }
    // Topic indices follow the Field Guide order.
    fn topic(self) -> (usize, &'static str, &'static str) {
        match self {
            Crowding => (3, "Housing", "A crowded home"),
            Birth => (1, "Settlers", "A child is born"),
            Business => (5, "Work", "A business opens"),
            Horse => (4, "Animals", "A horse changes hands"),
            Winter => (2, "Survival", "Winter approaches"),
            Wages => (5, "Work", "A missed payday"),
            Trade => (11, "Trade", "A shipment arrives"),
            Election => (10, "Government", "The council votes"),
            Neighbor => (12, "Neighbours", "A new neighbour"),
            Inheritance => (13, "History", "A family inherits"),
        }
    }
}
struct Tip(Event, String);
#[derive(Default)]
pub(super) struct State {
    town: Option<(u32, u16)>,
    tick: u64,
    day: u64,
    payroll: u64,
    paid: BTreeSet<Id>,
    seen: u64,
    queue: VecDeque<Tip>,
    next: u64,
}
impl State {
    fn wants(&self, e: Event) -> bool {
        self.seen & e.bit() == 0
    }
    fn offer(&mut self, e: Event, detail: String) {
        if self.wants(e) {
            self.seen |= e.bit();
            self.queue.push_back(Tip(e, detail));
        }
    }
    fn current(&self) -> Option<&Tip> {
        self.queue.front().filter(|_| self.tick >= self.next)
    }
    fn observe(&mut self, c: &City) {
        let w = &c.world;
        let town = (w.seed, c.district_number());
        let initial = self.town != Some(town) || w.ticks < self.tick;
        if initial {
            *self = Self {
                town: Some(town),
                seen: w.discoveries,
                ..Default::default()
            };
        }
        let day = c.day();
        let payroll = w.finance.booked_day();
        let new_statement = initial || self.payroll != payroll;
        let dawn = new_statement || self.day != day;
        self.payroll = payroll;
        // Check short trips once per game tick. More expensive checks run hourly or daily.
        if !initial && !dawn && self.tick == w.ticks {
            return;
        }
        let hour = initial || self.tick / 30 != w.ticks / 30;
        self.tick = w.ticks;
        if self.wants(Horse) && c.horse_sale_in_progress() {
            self.offer(
                Horse,
                "A handler is delivering a purchased horse. Check pasture space.".into(),
            );
        }
        if self.wants(Election) && c.last_election_day().is_some() {
            self.offer(
                Election,
                "Check the result in Council before changing taxes.".into(),
            );
        }
        if hour || dawn {
            if self.wants(Business) {
                if let Some(id) = w
                    .economy
                    .residents
                    .values()
                    .filter_map(|r| r.job)
                    .find(|k| {
                        w.lots.get(k).is_some_and(|lot| {
                            lot.built() && matches!(lot.kind, Commerce | Industry)
                        }) && !c.premises(*k).closed
                    })
                {
                    self.offer(
                        Business,
                        format!(
                            "{} has staff. Inspect its suppliers and payroll.",
                            c.street_address(id)
                        ),
                    );
                }
            }
            if self.wants(Trade) && c.last_delivery(town.1).is_some() {
                self.offer(
                    Trade,
                    "A grain delivery reached this district. Trace its source in Map.".into(),
                );
            }
            if self.wants(Neighbor) && c.region_totals().0 > 1 {
                let side = c.region_size().map_or(0, |r| r.side());
                if let Some(site) = (0..side * side).find(|&k| {
                    k != town.1
                        && c.settlement_root(k) == Some(k)
                        && c.regional_city(k)
                            .is_some_and(|x| x.settlement_population() > 0)
                }) {
                    self.offer(
                        Neighbor,
                        format!(
                            "Map {} is settled. Compare supplies before trading.",
                            site + 1
                        ),
                    );
                }
            }
        }
        if dawn {
            self.day = day;
            if self.wants(Birth) && c.birth_count() > 0 {
                self.offer(
                    Birth,
                    "Check the household's beds and food as the family grows.".into(),
                );
            }
            if self.wants(Crowding) {
                if let Some(&id) = w
                    .finance
                    .households
                    .keys()
                    .find(|&&id| c.crowding(id).0 > 0)
                {
                    self.offer(
                        Crowding,
                        format!(
                            "{} ran short of beds. Crowding can lower morale.",
                            c.street_address(id)
                        ),
                    );
                }
            }
            if self.wants(Winter) {
                let d = w
                    .camp
                    .as_ref()
                    .filter(|a| !a.people.is_empty())
                    .map_or(day, |a| u64::from(a.calendar_day()));
                if (256..=270).contains(&d) && c.settlement_population() > 0 {
                    self.offer(
                        Winter,
                        "Check food, fuel and shelter before the first frost.".into(),
                    );
                }
            }
            if self.wants(Wages) && new_statement {
                if let Some(&id) = self
                    .paid
                    .iter()
                    .find(|id| w.finance.households.get(id).is_some_and(|a| a.wages == 0))
                {
                    self.offer(
                        Wages,
                        format!(
                            "{} received no wages. Check jobs and savings.",
                            c.street_address(id)
                        ),
                    );
                }
                self.paid.clear();
                self.paid.extend(
                    w.finance
                        .households
                        .iter()
                        .filter_map(|(&id, a)| (a.wages > 0).then_some(id)),
                );
            }
            if self.wants(Inheritance) {
                let book = &w.lineage;
                if let Some((&home, _)) = book.titles.iter().find(|(_, owners)| {
                    owners.windows(2).any(|pair| {
                        book.people
                            .get(&pair[0])
                            .is_some_and(|a| a.heir == Some(pair[1]))
                    })
                }) {
                    self.offer(
                        Inheritance,
                        format!(
                            "{} passed to an heir. Review the deed in History.",
                            c.street_address(home)
                        ),
                    );
                }
            }
        }
        // Old facts on a loaded map are a baseline, never a burst of prompts.
        if initial {
            self.queue.clear();
        }
    }
}
impl Meadow {
    pub(super) fn discovery_enabled(&self) -> bool {
        self.city.world.discoveries & OFF == 0
    }
    pub(super) fn toggle_discovery(&mut self) {
        self.city.world.discoveries ^= OFF;
        self.discovery = State::default();
        self.hud = true;
    }
    pub(super) fn discovery_tick(&mut self) {
        if !self.discovery_enabled()
            || self.menu_open()
            || self.guided()
            || self.reviewing_visit()
            || self.in_district
        {
            return;
        }
        let old = self.discovery.current().map(|x| x.0);
        self.discovery.observe(&self.city);
        if old != self.discovery.current().map(|x| x.0) {
            self.hud = true;
        }
    }
    pub(super) fn discovery_action(&mut self, a: Action) {
        if !self.discovery_enabled() || self.discovery.current().is_none() {
            return;
        }
        if let Some(Tip(e, _)) = self.discovery.queue.pop_front() {
            self.city.world.discoveries |= e.bit();
            self.discovery.next = self.discovery.tick.saturating_add(30);
            self.hud = true;
            if a == Action::Learn {
                self.open_field_topic(e.topic().0);
            }
        }
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let Some(Tip(kind, description)) = g.discovery.current() else {
        return;
    };
    if !g.discovery_enabled()
        || g.access.help
        || g.access.immersive
        || g.observing()
        || g.guide_index.is_some()
        || !matches!(g.tray, 0..=5)
        || g.in_district
        || g.reviewing_visit()
        || g.regional_selection.is_some()
    {
        return;
    }
    let (_, topic, title) = kind.topic();
    let rect = [374., 454., 532., 108.];
    c.buttons.push((rect, Button::Ignore));
    c.panel(rect, BG);
    c.fitted(389., 465., 500., 1, title, GOLD);
    c.fitted(389., 489., 500., 0, description, WHITE);
    c.button(
        [389., 516., 321., 35.],
        &format!("Learn about {topic}"),
        Button::Discovery(Action::Learn),
        false,
    );
    c.button(
        [719., 516., 171., 35.],
        "Dismiss",
        Button::Discovery(Action::Dismiss),
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Meadow {
        Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]))
    }
    #[test]
    fn field_link_opens_help_and_dismisses_only_the_current_offer() {
        let mut g = empty();
        g.size = (1280, 720);
        g.discovery.observe(&g.city);
        g.discovery.offer(Crowding, "Home needs space".into());
        panel::draw(&mut g);
        let learn = Button::Discovery(Action::Learn);
        assert!(g.buttons.iter().any(|b| b.1 == learn));
        g.act(learn);
        assert!(g.access.help);
        assert_eq!(g.city.world.discoveries, Crowding.bit());
        assert!(g.discovery.current().is_none());
    }
    #[test]
    fn season_is_based_on_live_occupied_day() {
        let mut g = empty();
        let at = tile(44, 46).unwrap();
        g.city.author(creator::Action::Village, at, at).unwrap();
        for _ in 0..180 {
            g.city.step();
        }
        let mut d = State::default();
        g.city.world.archive.projected = 254;
        d.observe(&g.city);
        assert!(d.wants(Winter));
        g.city.world.archive.projected += 1;
        d.observe(&g.city);
        assert!(matches!(d.current(), Some(Tip(Winter, _))));
    }
    #[test]
    fn quiet_on_load_offer_once_after_a_real_hire() {
        let mut g = empty();
        let mut d = State::default();
        d.observe(&g.city);
        let at = tile(44, 46).unwrap();
        g.city.author(creator::Action::Village, at, at).unwrap();
        for _ in 0..180 {
            g.city.step();
            d.observe(&g.city);
        }
        assert_eq!(d.queue.iter().filter(|x| x.0 == Business).count(), 1);
        let mut restored = State::default();
        restored.observe(&g.city);
        assert!(restored.queue.is_empty());
    }
    #[test]
    fn dismissed_and_disabled_are_saved() {
        let mut g = empty();
        g.discovery.offer(Birth, "Test".into());
        g.discovery_action(Action::Dismiss);
        assert!(g.city.world.discoveries & Birth.bit() != 0);
        g.toggle_discovery();
        assert!(!g.discovery_enabled());
        let mut loaded = empty();
        loaded.city.restore(&g.city.encode().unwrap()).unwrap();
        assert!(!loaded.discovery_enabled());
        loaded.toggle_discovery();
        loaded.discovery.observe(&loaded.city);
        loaded.discovery.offer(Birth, "Test".into());
        assert!(loaded.discovery.queue.is_empty());
    }
    #[test]
    fn wait_between_offers() {
        let mut g = empty();
        g.discovery.observe(&g.city);
        g.discovery.offer(Election, String::new());
        g.discovery.offer(Neighbor, String::new());
        g.discovery_action(Action::Dismiss);
        assert!(g.discovery.current().is_none());
        for _ in 0..30 {
            g.city.step();
        }
        g.discovery.observe(&g.city);
        assert!(matches!(g.discovery.current(), Some(Tip(Neighbor, _))));
    }
}
