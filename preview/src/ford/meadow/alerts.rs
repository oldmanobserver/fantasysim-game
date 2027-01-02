//! The HUD keeps a short, session-local log. Decisions belong to the simulation.
//! Dismissing a card never spends funds or accepts a petition.
use super::super::ui::{width, Canvas, GOLD, RED, SOFT, WHITE};
use super::*;
use Button::{Alert, Tray};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Hearing(u64),
    Fixture(Id, u64),
    Petition(usize, u64, bool),
    Food,
    Crowding,
    Construction(Id),
    Waiting,
    Debt,
    Attack,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Fold,
    History(bool),
    Page(usize),
    Later(Key),
    Dismiss(Key),
    Restore(Key),
    Review(Key),
    Locate(Key),
    Resident(Key),
}
use Action::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Urgent,
    Decision,
    Warning,
    Information,
}
use Priority::*;
#[derive(Clone)]
struct Card {
    key: Key,
    priority: Priority,
    title: String,
    detail: String,
    review: Button,
    home: Option<Id>,
}
impl Card {
    fn new(
        key: Key,
        priority: Priority,
        title: impl Into<String>,
        detail: impl Into<String>,
        review: Button,
    ) -> Self {
        Self {
            key,
            priority,
            title: title.into(),
            detail: detail.into(),
            review,
            home: None,
        }
    }
    // Priority controls ordering. The heading tells the player whether a
    // choice is involved, even when a deadline makes it urgent.
    fn heading(&self) -> (&'static str, [f32; 3]) {
        match (self.key, self.priority) {
            (Key::Hearing(_), Urgent) => ("Decision due today", RED),
            (Key::Hearing(_), _) => ("Council decision", GOLD),
            (Key::Petition(_, _, false), _) => ("Optional decision", GOLD),
            (Key::Petition(_, _, true), _) => ("In progress / tracked daily", SOFT),
            (Key::Attack, Decision) => ("Action available", GOLD),
            (_, Urgent) => ("Urgent problem", RED),
            (_, Warning) => ("Problem to check", RED),
            _ => ("For information", SOFT),
        }
    }
    fn outcome(&self, city: &City, next: &[Card]) -> &'static str {
        let a = &city.world.ambitions;
        match self.key {
            Key::Petition(i, opened, active) => {
                if next.iter().any(|c| c.key == Key::Petition(i, opened, true)) {
                    "Accepted"
                } else if a
                    .completed_petitions()
                    .any(|(j, day)| j == i && day >= opened)
                {
                    "Completed"
                } else if a.petition_set_aside(i, city.day()) {
                    if active {
                        "Withdrawn"
                    } else {
                        "Declined"
                    }
                } else if active {
                    "Closed"
                } else {
                    "Closed automatically"
                }
            }
            Key::Fixture(..) => "Event ended",
            Key::Hearing(_) => "Hearing closed",
            Key::Attack => "Response ended",
            _ => "Resolved",
        }
    }
    fn primary(&self) -> &'static str {
        match self.key {
            Key::Hearing(_) => "Compare rulings",
            Key::Fixture(..) => "Watch event",
            Key::Petition(_, _, true) => "View progress",
            Key::Petition(_, _, false) => "Review petition",
            Key::Food => "Manage food",
            Key::Crowding => "Inspect home",
            Key::Waiting => "Find housing",
            Key::Construction(_) => "Inspect project",
            Key::Debt => "Review unpaid bills",
            Key::Attack if self.priority == Information => "Watch drill",
            Key::Attack if self.priority == Decision => "Review stand-down",
            Key::Attack => "Manage defense",
        }
    }
    fn at(mut self, id: Option<Id>) -> Self {
        self.home = id;
        self
    }
}

fn notices(city: &City) -> Vec<Card> {
    let w = &city.world;
    let mut out = Vec::new();
    for (&id, site) in &w.services.sites {
        if !site.kind.is_sport() {
            continue;
        }
        if let Some(s) = city.sport_at(id).filter(|_| city.fixture_live(id)) {
            out.push(Card::new(
                Key::Fixture(id, city.day()),
                Information,
                format!("{} live", s.name()),
                city.sport_status(id),
                Button::GoVenue(id),
            ));
            break;
        }
    }
    if w.defense.active {
        out.push(Card::new(
            Key::Attack,
            if !w.defense.engaged() {
                Decision
            } else if w.defense.threats {
                Urgent
            } else {
                Information
            },
            if !w.defense.engaged() {
                "Response finished"
            } else if w.defense.threats {
                "Attack under way"
            } else {
                "Defense drill"
            },
            if w.defense.engaged() && !w.defense.threats {
                "Practice only. No attack."
            } else if w.defense.engaged() {
                "Check the city defense response."
            } else {
                "Stand down to release residents."
            },
            Button::Breach(breach::Command::Page(breach::Tab::Defense)),
        ));
    }
    if let Some((title, day)) = city.hearing_deadline() {
        out.push(Card::new(
            Key::Hearing(day),
            if city.day() == day { Urgent } else { Decision },
            title,
            format!("Decide by Day {day} or defer to council"),
            Tray(15),
        ));
    }
    if w.finance.arrears > 0 {
        out.push(Card::new(
            Key::Debt,
            Urgent,
            "Overdue payments",
            format!("Treasury owes {} crowns", w.finance.arrears),
            Tray(6),
        ));
    }
    let signal = city.meal_signal(None);
    let hungry = signal.first;
    let mut crowded = None;
    let mut uncovered = None;
    let hungry_count = signal.short;
    let mut crowded_count = 0;
    for &id in w.plots.keys() {
        let lot = w.lots[&id];
        if lot.kind != Homes || !lot.built() {
            continue;
        }

        if city.family(id).0 > city.household_room(id) {
            crowded.get_or_insert(id);
            if city.crowding(id).3 < city.family(id).0.saturating_sub(city.household_room(id)) {
                uncovered.get_or_insert(id);
            }
            crowded_count += 1;
        }
    }
    let missed = signal.missed;
    if missed > 0 || hungry.is_some() {
        let title = match hungry_count {
            0 => "Meals missed".into(),
            1 => "1 household needs food".into(),
            n => format!("{n} households need food"),
        };
        let detail = match missed {
            0 => "Check market access and supplies.".into(),
            1 => "1 missed meal at last serving".into(),
            n => format!("{n} missed meals at last serving"),
        };
        out.push(
            Card::new(
                Key::Food,
                if missed > 0 { Urgent } else { Warning },
                title,
                detail,
                Button::Lantern(lantern::Command::Page(lantern::Tab::Food)),
            )
            .at(hungry),
        );
    }
    if let Some(id) = uncovered.or(crowded) {
        let title = if crowded_count == 1 {
            "1 overcrowded home".into()
        } else {
            format!("{crowded_count} overcrowded homes")
        };
        out.push(
            Card::new(
                Key::Crowding,
                if uncovered.is_none() {
                    Information
                } else {
                    Warning
                },
                title,
                city.sleeping_plan(id),
                Button::Locate(id),
            )
            .at(Some(id)),
        );
    }
    if let Some(id) = city.delayed_site() {
        let p = &w.works.as_ref().unwrap().sites[&id];
        let days = p.idle_ticks(w.ticks) / 720;
        out.push(Card::new(
            Key::Construction(id),
            Warning,
            format!("{} stalled for {days} days", p.kind.label()),
            format!(
                "{}  /  Timber {} of {}",
                city.work_blocker(id, p),
                p.delivered,
                p.timber
            ),
            Button::Locate(id),
        ));
    }
    let waiting = w.society.waiting_families();
    if waiting > 0 {
        out.push(Card::new(
            Key::Waiting,
            Warning,
            "Housing shortage",
            if waiting == 1 {
                "1 family needs a home".into()
            } else {
                format!("{waiting} families need homes")
            },
            Tray(5),
        ));
    }
    for (i, opened, name, goal, streak) in w.ambitions.open_petitions() {
        let detail = if let Some(days) = streak {
            format!("{goal}  ({days} of 3 days)")
        } else {
            goal.to_string()
        };
        out.push(Card::new(
            Key::Petition(i, opened, streak.is_some()),
            if streak.is_some() {
                Information
            } else {
                Decision
            },
            format!("{name} petition"),
            detail,
            Button::GoalsPage(0),
        ));
    }
    out.sort_by_key(|c| c.priority);
    out
}

#[derive(Default)]
pub(super) struct Board {
    current: Vec<Card>,
    hidden: Vec<(Key, Option<u64>)>,
    log: std::collections::VecDeque<(Key, String, String)>,
    stamp: Option<(u32, u64, u64)>,
    logged_food: Option<u64>,
    folded: bool,
    history: bool,
    page: usize,
}

impl Board {
    pub(super) fn sync(&mut self, city: &City) {
        let day = city.day();
        let stamp = (city.world.seed, day, city.world.ticks);
        if self
            .stamp
            .is_some_and(|prev| prev.0 != stamp.0 || stamp < prev)
        {
            *self = Self::default();
        }
        self.stamp = Some(stamp);
        let next = notices(city);
        // Only close paced food incidents at a serving. A returning shopper
        // may change the forecast several times within a single incident.
        if let Some(w) = city.world.works.as_ref() {
            if let Some(t) = w.history.recovered.filter(|&t| self.logged_food != Some(t)) {
                self.logged_food = Some(t);
                self.log.push_front((
                    Key::Food,
                    "Meals restored".into(),
                    city.food_history().unwrap_or_default(),
                ));
            }
        }
        for card in &self.current {
            if card.key == Key::Food && city.world.works.is_some() {
                continue;
            }
            if !next.iter().any(|c| c.key == card.key) {
                self.log.push_front((
                    card.key,
                    card.title.clone(),
                    format!("{} on Day {day}", card.outcome(city, &next)),
                ));
            }
        }
        self.log.truncate(32);
        self.hidden.retain(|&(key, until)| {
            next.iter().any(|c| {
                c.key == key
                    && !self
                        .current
                        .iter()
                        .any(|old| old.key == key && c.priority < old.priority)
            }) && until.is_none_or(|d| d > day)
        });
        self.current = next;
        self.page = self.page.min(self.pages() - 1);
    }
    fn visible(&self) -> impl Iterator<Item = &Card> {
        self.current
            .iter()
            .filter(|c| !self.hidden.iter().any(|h| h.0 == c.key))
    }
    fn pages(&self) -> usize {
        let count = if self.history {
            self.log.len()
        } else {
            self.visible().count()
        };
        count.div_ceil(4).max(1)
    }
}

impl Meadow {
    pub(super) fn alert_action(&mut self, action: Action) {
        self.hud = true;
        let b = &mut self.alerts;
        match action {
            Fold => b.folded = !b.folded,
            History(history) => {
                b.history = history;
                b.page = 0;
            }
            Page(page) => b.page = page.min(b.pages() - 1),
            Restore(key) => {
                b.hidden.retain(|&(k, _)| k != key);
                b.history = false;
                b.page = 0;
            }
            Later(key) | Dismiss(key) => {
                let Some(card) = b.visible().find(|c| c.key == key).cloned() else {
                    return;
                };
                let day = self.city.day();
                let until = if matches!(action, Later(_)) {
                    if matches!(key,Key::Hearing(end) if end<=day) {
                        return;
                    }
                    Some(day + 1)
                } else {
                    if matches!(key, Key::Hearing(_)) {
                        return;
                    }
                    None
                };
                b.hidden.push((key, until));
                let detail = until.map_or_else(
                    || format!("Dismissed on Day {day}"),
                    |d| format!("Reminder on Day {d}"),
                );
                b.log.push_front((key, card.title, detail));
                b.log.truncate(32);
            }
            Review(key) | Locate(key) | Resident(key) => {
                let Some(card) = b.visible().find(|c| c.key == key).cloned() else {
                    return;
                };
                if let Key::Petition(index, day, _) = key {
                    if !self.city.world.ambitions.review_petition(index, day) {
                        return;
                    }
                }
                let button = match (action, card.home) {
                    (Locate(_), Some(id)) => Button::Locate(id),
                    (Resident(_), Some(id)) => {
                        let Some((&person, _)) = self
                            .city
                            .world
                            .economy
                            .residents
                            .iter()
                            .find(|(_, r)| r.home == id)
                        else {
                            return;
                        };
                        Button::Journal(person)
                    }
                    _ => card.review,
                };
                self.act(button);
                if matches!(key, Key::Construction(_)) {
                    self.work_folded = false;
                    if self.menu.activity == 2 {
                        self.menu.activity = 0;
                    }
                }
                if action == Review(Key::Food) {
                    // Keep the policy controls open while pointing to the problem.
                    let focus = if card.home.is_some() {
                        lantern::Command::FindHome
                    } else {
                        lantern::Command::FindMiss
                    };
                    self.act(Button::Lantern(focus));
                }
            }
        }
    }
}
fn line(c: &mut Canvas<Button>, y: f32, text: &str, color: [f32; 3]) {
    let mut end = text.len();
    while end > 0 && width(0, &text[..end]) > 294. {
        end = text[..end].char_indices().next_back().map_or(0, |(i, _)| i);
    }
    if end == text.len() {
        c.text(955., y, 0, text, color);
    } else {
        c.text(955., y, 0, &format!("{}...", &text[..end]), color);
    }
}

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if !matches!(g.tray, 0..=2 | 4)
        || g.selected.is_some()
        || g.follow.is_some()
        || g.guided()
        || g.facility.is_some()
        || g.estate.is_some()
    {
        return;
    }
    let b = &g.alerts;
    let count = b.visible().count();
    if count == 0 && b.log.is_empty() {
        return;
    }
    let offset = if finder::visible(g) { 26. } else { 0. };
    let heading = format!("Alerts and Decisions ({count})");
    if b.folded {
        c.button(
            [940., 58. + offset, 324., 31.],
            &heading,
            Alert(Fold),
            count > 0,
        );
        return;
    }
    let total = if b.history { b.log.len() } else { count };
    let rows = total.saturating_sub(4 * b.page).clamp(1, 4);
    let bottom = 124. + offset + rows as f32 * 116.;
    let pages = b.pages();
    ribbon::frame(
        c,
        [
            940.,
            58. + offset,
            324.,
            bottom - 58. - offset + if pages > 1 { 37. } else { 4. },
        ],
    );
    c.text(
        951.,
        68. + offset,
        usize::from(width(1, &heading) < 225.),
        &heading,
        GOLD,
    );
    c.button(
        [1181., 64. + offset, 75., 23.],
        "Collapse",
        Alert(Fold),
        false,
    );
    for (i, label) in ["Current", "History"].into_iter().enumerate() {
        let history = i == 1;
        c.button(
            [949. + 155. * i as f32, 92. + offset, 151., 25.],
            label,
            Alert(History(history)),
            b.history == history,
        );
    }
    if total == 0 {
        line(
            c,
            146. + offset,
            if b.history {
                "No recent alerts."
            } else {
                "No active alerts."
            },
            SOFT,
        );
    }
    for i in 0..rows.min(total) {
        let y = 124. + offset + 116. * i as f32;
        let index = b.page * 4 + i;
        c.panel([949., y, 307., 112.], [0.025, 0.039, 0.051]);
        if b.history {
            let (key, title, detail) = &b.log[index];
            line(c, y + 8., title, WHITE);
            line(c, y + 32., detail, SOFT);
            if b.hidden.iter().any(|h| h.0 == *key) {
                c.button(
                    [954., y + 59., 130., 27.],
                    "Show again",
                    Alert(Restore(*key)),
                    false,
                );
            }
            continue;
        }
        let Some(card) = b.visible().nth(index) else {
            continue;
        };
        let (label, color) = card.heading();
        c.rect([949., y, 2., 112.], color);
        line(c, y + 2., label, color);
        line(c, y + 20., &card.title, WHITE);
        c.fitted(955., y + 39., 294., 0, &card.detail, SOFT);
        let key = card.key;
        let later = !matches!(key,Key::Hearing(end) if end<=g.city.day());
        let secondary = card.home.is_some() || !matches!(key, Key::Hearing(_));

        c.button(
            [954., y + 57., if later { 184. } else { 296. }, 25.],
            card.primary(),
            Alert(Review(key)),
            card.priority != Information,
        );
        if later {
            c.button(
                [1142., y + 57., 108., 25.],
                "Remind tomorrow",
                Alert(Later(key)),
                false,
            );
        }
        if secondary {
            let mut x = 954.;
            if card.home.is_some() {
                if key != Key::Crowding {
                    c.button([x, y + 85., 75., 23.], "Locate", Alert(Locate(key)), false);
                    x += 79.;
                }
                c.button(
                    [x, y + 85., 93., 23.],
                    "Resident",
                    Alert(Resident(key)),
                    false,
                );
                x += 97.;
            }
            c.button(
                [x, y + 85., 1250. - x, 23.],
                "Dismiss alert",
                Alert(Dismiss(key)),
                false,
            );
        } else {
            line(c, y + 87., "The council acts if you wait.", SOFT);
        }
    }
    if pages > 1 {
        c.button(
            [949., bottom, 86., 26.],
            "Previous",
            Alert(Page((b.page + pages - 1) % pages)),
            false,
        );
        c.center(
            1102.,
            bottom + 5.,
            0,
            &format!("{} of {pages}", b.page + 1),
            WHITE,
        );
        c.button(
            [1170., bottom, 86., 26.],
            "Next",
            Alert(Page((b.page + 1) % pages)),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn town() -> Meadow {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(tile(1, 5).unwrap(), tile(45, 5).unwrap(), Road);
        c.edit(tile(1, 6).unwrap(), tile(12, 8).unwrap(), Homes);
        for _ in 0..40 {
            c.step();
        }
        c.project(1, None);
        let mut g = Meadow::from_city(c);
        panel::draw(&mut g);
        g
    }

    #[test]
    fn hearing_deadline_reappears_before_council_and_logs_resolution() {
        let mut g = town();
        let key = Key::Hearing(4);
        let open = |g: &Meadow| g.alerts.visible().any(|c| c.key == key);
        assert!(open(&g));
        let before = g.city.encode().unwrap();
        g.act(Alert(Fold));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, button)| *button == Alert(Fold)));
        g.act(Alert(Fold));
        g.act(Alert(Dismiss(key)));
        assert!(open(&g));
        g.act(Alert(Later(key)));
        assert!(!open(&g));
        assert_eq!(before, g.city.encode().unwrap());
        g.city.project(1, None);
        panel::draw(&mut g);
        assert!(open(&g));
        g.city.project(1, None);
        panel::draw(&mut g);
        g.act(Alert(Later(key)));
        assert!(open(&g));
        g.act(Alert(Review(key)));
        assert_eq!(g.tray, 15);
        g.act(Button::Goal(ambitions::Action::EventWait));
        panel::draw(&mut g);
        assert!(!open(&g));
        assert!(g
            .alerts
            .log
            .iter()
            .any(|r| r.0 == key && r.2.contains("Hearing closed")));
    }

    #[test]
    fn petition_actions_and_history_target_the_correct_issuer() {
        let mut g = town();
        let (key, title) = g
            .alerts
            .visible()
            .filter(|c| matches!(c.key, Key::Petition(..)))
            .last()
            .map(|c| (c.key, c.title.clone()))
            .unwrap();
        g.act(Alert(Dismiss(key)));
        g.act(Alert(History(true)));
        panel::draw(&mut g);
        assert!(g
            .buttons
            .iter()
            .any(|(_, button)| *button == Alert(Restore(key))));
        g.act(Alert(Restore(key)));
        g.act(Alert(Review(key)));
        assert_eq!((g.tray, g.goals), (8, 0));
        assert!(g.city.world.ambitions.prompt().unwrap().contains(&title));
        g.act(Button::Goal(ambitions::Action::Accept));
        panel::draw(&mut g);
        assert!(g
            .alerts
            .current
            .iter()
            .any(|c| c.title == title && c.priority == Information));
    }

    #[test]
    fn history_separates_dismissal_acceptance_withdrawal_and_decline() {
        let mut g = town();
        let key = g
            .alerts
            .visible()
            .find(|c| matches!(c.key, Key::Petition(..)))
            .unwrap()
            .key;
        g.act(Alert(Dismiss(key)));
        assert!(g.alerts.log[0].2.starts_with("Dismissed"));
        g.act(Alert(Restore(key)));
        g.act(Alert(Review(key)));
        g.act(Button::Goal(ambitions::Action::Accept));
        panel::draw(&mut g);
        assert!(g.alerts.log[0].2.starts_with("Accepted"));
        g.act(Button::Goal(ambitions::Action::Decline));
        panel::draw(&mut g);
        assert!(g.alerts.log[0].2.starts_with("Withdrawn"));
        g.act(Button::Goal(ambitions::Action::Decline));
        panel::draw(&mut g);
        assert!(g.alerts.log[0].2.starts_with("Declined"));
    }
    #[test]
    fn location_and_journal_follow_an_affected_home() {
        let mut g = town();
        let home = g.city.world.economy.residents.values().next().unwrap().home;
        g.alerts.current = vec![Card::new(
            Key::Crowding,
            Warning,
            "Overcrowding",
            "One more bed needed",
            Button::Locate(home),
        )
        .at(Some(home))];
        g.act(Alert(Review(Key::Crowding)));
        assert_eq!(g.tray, 0);
        assert_eq!(g.tool, Inspect);
        assert_eq!(g.selected, Some(home));
        g.act(Alert(Resident(Key::Crowding)));
        assert_eq!(g.tray, 12);
        assert_eq!(g.selected, Some(home));
    }

    #[test]
    fn displaced_family_review_offers_zoning_without_building() {
        let mut g = town();
        let home = g.city.world.economy.residents.values().next().unwrap().home;
        assert!(g.city.edit(home, home, Erase) > 0);
        panel::draw(&mut g);
        assert!(g.alerts.visible().any(|c| c.key == Key::Waiting));
        let before = g.city.encode().unwrap();
        g.act(Alert(Review(Key::Waiting)));
        assert_eq!(g.tray, 5);
        assert!(g.selected.is_none());
        g.cursor = (1180., 142.);
        panel::draw(&mut g);
        assert!(g.button() == Some(Button::Tool(Homes)));
        g.act(Button::Tool(Homes));
        assert_eq!(g.tool, Homes);
        assert_eq!(before, g.city.encode().unwrap());
    }

    #[test]
    fn reviewing_food_preserves_policy_and_shows_an_affected_site() {
        let mut g = town();
        g.capture_lantern("lantern_food");
        g.act(Button::Lantern(lantern::Command::Toggle));
        g.selected = None;
        panel::draw(&mut g);
        let before = g.city.encode().unwrap();
        g.act(Alert(Review(Key::Food)));
        assert!(g.lantern.tab == Some(lantern::Tab::Food));
        assert!(g.city.hungry(g.selected.unwrap()));
        assert_eq!(before, g.city.encode().unwrap());
        // A household may already have restocked since the missed meal.
        let home = g.selected.take().unwrap();
        g.city.world.economy.relief.last_shortage.insert(home, 1);
        g.alerts.current = vec![Card::new(
            Key::Food,
            Urgent,
            "Meals missed",
            "Last serving",
            Button::Lantern(lantern::Command::Page(lantern::Tab::Food)),
        )];
        g.act(Alert(Review(Key::Food)));
        assert!(g
            .city
            .world
            .economy
            .relief
            .last_shortage
            .contains_key(&g.selected.unwrap()));
    }

    #[test]
    fn purpose_survives_urgency_and_acceptance() {
        let heading = |key, p| Card::new(key, p, "", "", Button::Ignore).heading().0;
        assert_eq!(heading(Key::Hearing(7), Urgent), "Decision due today");
        assert_eq!(
            heading(Key::Petition(2, 3, false), Decision),
            "Optional decision"
        );
        assert_eq!(
            heading(Key::Petition(2, 3, true), Information),
            "In progress / tracked daily"
        );
        assert_eq!(heading(Key::Attack, Information), "For information");
        assert_eq!(heading(Key::Food, Urgent), "Urgent problem");
    }
    #[test]
    fn primary_labels_name_the_destination_and_fit() {
        for key in [
            Key::Hearing(1),
            Key::Fixture(1, 1),
            Key::Petition(1, 1, false),
            Key::Petition(1, 1, true),
            Key::Food,
            Key::Crowding,
            Key::Waiting,
            Key::Debt,
            Key::Attack,
        ] {
            let card = Card::new(key, Decision, "", "", Button::Ignore);
            assert_ne!(card.primary(), "Review");
            assert!(width(0, card.primary()) <= 178.);
        }
    }
    #[test]
    fn every_visible_alert_is_clickable_across_pages() {
        let mut g = town();
        for page in 0..g.alerts.pages() {
            g.act(Alert(Page(page)));
            panel::draw(&mut g);
            for ([x, y, w, h], button) in g.buttons.clone() {
                if matches!(button, Alert(_)) {
                    g.cursor = (x + w / 2., y + h / 2.);
                    assert!(g.button() == Some(button), "Blocked alert at {x} {y}");
                }
            }
        }
        for tray in [3, 5, 7, 15] {
            g.tray = tray;
            panel::draw(&mut g);
            assert!(!g.buttons.iter().any(|(_, b)| matches!(b, Alert(_))));
        }
    }
}

#[cfg(test)]
#[path = "alert_review.rs"]
mod review;

#[test]
fn delayed_project_can_be_found_and_managed() {
    let mut city = City::new_game(46, [36, 12, 16, 250, 100]);
    city.enable_works();
    let id = tile(46, 46).unwrap();
    city.edit(id, id, Road);
    let mut p = observer_sim::meadow::works::Project::plan(Road, 1, None).unwrap();
    p.opened = Some(0);
    city.world.works.as_mut().unwrap().sites.insert(id, p);
    city.world.ticks = 3 * 720;
    let mut g = Meadow::from_city(city);
    g.alerts.sync(&g.city);
    let key = Key::Construction(id);
    assert!(g.alerts.visible().any(|c| c.key == key));
    g.act(Alert(Review(key)));
    assert_eq!(g.selected, Some(id));
    assert!(work_panel::show_activity(&g));
    panel::draw(&mut g);
    let order = Button::WorkOrder(id, false, true);
    assert!(g.buttons.iter().any(|(_, b)| *b == order));
    g.act(order);
    assert!(g.city.world.works.as_ref().unwrap().sites[&id].priority);
    g.act(Button::WorkOrder(id, true, true));
    assert!(g.city.delayed_site().is_none());
    g.act(Button::WorkOrder(id, false, false));
    assert!(!g.city.world.works.as_ref().unwrap().sites[&id].paused);
}
