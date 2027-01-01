//! One read-only entry point for map clicks, linked premises and directory visits.
use super::super::ui::{Canvas, GOLD, SOFT, WHITE};
use super::*;
use Button::InspectSite as I;
mod business;
mod history;
mod people;
mod watch;
pub(super) use watch::overlay;

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Tab {
    #[default]
    Overview,
    People,
    Visitors,
    Business,
    History,
    Property,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Tab(Tab),
    Page(usize),
    Site(Id),
    Person(u64),
    Track(u64),
    Regulars,
    Labels,
    Watch,
    Tour,
    Inside,
    Journal(u64),
    Return,
    Manage,
    Done,
    Close,
    Back,
}
struct Location {
    site: Id,
    tab: Tab,
    page: usize,
    person: Option<u64>,
    previous_page: usize,
    regulars: bool,
}
#[derive(Default)]
pub(super) struct State {
    manage: Option<Id>,
    watch: bool,
    pub(super) labels: bool,
    person: Option<u64>,
    previous_page: usize,
    regulars: bool,
    return_to: Option<Id>,
    tab: Tab,
    page: usize,
    trail: Vec<Location>,
}
impl State {
    pub(super) fn managing(&self, id: Id) -> bool {
        self.manage == Some(id)
    }
}
fn root(c: &City, id: Id) -> Option<Id> {
    if id >= SIZE {
        return None;
    }
    c.service_at(id).or_else(|| c.estate_at(id)).or_else(|| {
        let site = c.root(id);
        c.world.plots.contains_key(&site).then_some(site)
    })
}
pub(super) fn available(g: &Meadow, id: Id) -> bool {
    g.tool == Inspect
        && g.tray == 0
        && g.build.is_none()
        && g.estate.is_none()
        && !g.guided()
        && !g.in_district
        && g.region.return_to.is_none()
        && g.follow.is_none()
        && ribbon::standard(g)
        && root(&g.city, id).is_some()
}
fn selected(g: &Meadow) -> Option<Id> {
    let id = g.selected?;
    available(g, id).then(|| root(&g.city, id)).flatten()
}
pub(super) fn act(g: &mut Meadow, a: Action) {
    if a == Action::Return {
        if let Some(id) = g.inspector.return_to.take() {
            g.tray = 0;
            g.selected = Some(id);
            g.focus_property(id, true);
            g.hud = true;
        }
        return;
    }
    let Some(id) = selected(g) else { return };
    let s = &mut g.inspector;
    match a {
        Action::Tab(tab) => {
            s.person = None;
            s.tab = tab;
            s.regulars = false;
            s.page = 0;
        }
        Action::Page(n) => s.page = n,
        Action::Person(who) => {
            if s.person.is_none() {
                s.previous_page = s.page;
            }
            s.person = Some(who);
            s.page = 0;
            s.watch = false;
        }
        Action::Labels => s.labels = !s.labels,
        Action::Watch => {
            s.watch = !s.watch;
            if s.watch {
                g.focus_property(id, true);
            }
        }
        Action::Inside => {
            g.focus_property(id, false);
            g.set_floor(floors::Mode::Auto);
        }
        Action::Tour => {
            let pool = people::related(g, id).into_iter().map(|p| p.0).collect();
            g.tour_place(pool);
        }
        Action::Track(who) => g.start_observing(who),
        Action::Journal(who) => {
            s.return_to = Some(id);
            g.act(Button::Journal(who));
        }
        Action::Back if s.person.is_some() => {
            s.person = None;
            s.page = s.previous_page;
        }
        Action::Regulars => {
            s.regulars = !s.regulars;
            s.page = 0;
        }
        Action::Return => unreachable!(),
        Action::Manage => {
            s.manage = Some(id);
            g.venue_focus = None;
            g.zone.pending = None;
        }
        Action::Done => {
            s.manage = None;
            g.zone.pending = None;
            g.zone.naming = None;
        }
        Action::Close => {
            g.selected = None;
            g.venue_focus = None;
            g.inspector = State::default();
            g.release_focus();
            g.mark = true;
        }
        Action::Site(_) | Action::Back => {
            let destination = if let Action::Site(to) = a {
                if to == id || root(&g.city, to).is_none() {
                    return;
                }
                if s.trail.len() >= 24 {
                    s.trail.remove(0);
                }
                s.trail.push(Location {
                    site: id,
                    tab: s.tab,
                    page: s.page,
                    person: s.person,
                    previous_page: s.previous_page,
                    regulars: s.regulars,
                });
                Location {
                    site: to,
                    tab: Tab::Overview,
                    page: 0,
                    person: None,
                    previous_page: 0,
                    regulars: false,
                }
            } else {
                let Some(prev) = s.trail.pop() else { return };
                prev
            };
            let trail = std::mem::take(&mut s.trail);
            g.act(Button::Locate(destination.site));
            g.inspector.trail = trail;
            g.inspector.tab = destination.tab;
            g.inspector.page = destination.page;
            g.inspector.person = destination.person;
            g.inspector.previous_page = destination.previous_page;
            g.inspector.regulars = destination.regulars;
        }
    }
    g.hud = true;
}
fn title(c: &City, id: Id) -> String {
    buildings::business(c, id).unwrap_or_else(|| {
        if let Some(s) = c.world.services.sites.get(&id) {
            s.kind.label().to_string()
        } else if let Some(s) = c.world.castle.estates.get(&id) {
            format!("{:?}", s.kind)
        } else {
            c.site_label(id).to_string()
        }
    })
}
struct Row {
    label: String,
    action: Option<Button>,
    heading: bool,
}
impl Row {
    fn text(s: impl Into<String>) -> Self {
        Self {
            label: s.into(),
            action: None,
            heading: false,
        }
    }
    fn heading(s: impl Into<String>) -> Self {
        Self {
            heading: true,
            ..Self::text(s)
        }
    }
    fn link(s: impl Into<String>, b: Button) -> Self {
        Self {
            action: Some(b),
            ..Self::text(s)
        }
    }
    fn person(s: impl Into<String>, who: u64) -> Self {
        Self::link(s, I(Action::Person(who)))
    }
    fn site(s: impl Into<String>, id: Id) -> Self {
        Self::link(s, I(Action::Site(id)))
    }
}
fn premises(city: &City, id: Id) -> Vec<(Id, &'static str)> {
    ["Surface", "Mine", "Canopy", "Loft"]
        .into_iter()
        .enumerate()
        .filter_map(|(i, label)| root(city, id % PLANE + i as Id * PLANE).map(|site| (site, label)))
        .collect()
}
fn details(c: &City, site: Id, who: u64) -> Vec<Row> {
    let Some(r) = c.world.economy.residents.get(&who) else {
        return vec![Row::text("This resident has left town")];
    };
    let mut rows = vec![
        Row::heading(c.resident_name(who)),
        Row::text(c.daily_action(who)),
        Row::link("Follow resident", I(Action::Track(who))),
        Row::link("Read journal", I(Action::Journal(who))),
    ];
    if r.home != site {
        rows.push(Row::site(
            format!("Home   {}", c.street_address(r.home)),
            r.home,
        ));
    }
    if let Some(job) = c.workplace_site(who).filter(|&job| job != site) {
        rows.push(Row::site(format!("Work   {}", c.workplace_label(who)), job));
    }
    if let Some(pay) = c.wage_receipt(who) {
        rows.push(Row::text(pay));
    }
    rows.push(Row::text(c.tastes_line(who)));
    let destinations = c.favorite_destinations(who);
    if !destinations.is_empty() {
        rows.push(Row::heading("Most visited   /   Last 7 days"));
        for (place, count) in destinations {
            let name = format!("{}    {count} visits", title(c, place));
            rows.push(if place == site {
                Row::text(format!("{name} here"))
            } else {
                Row::site(name, place)
            });
        }
    }
    rows
}
fn overview(g: &Meadow, id: Id) -> Vec<Row> {
    let c = &g.city;
    let mut rows = vec![];
    if g.inspector.tab == Tab::Property {
        rows.push(Row::heading("Premises at this address"));
        for (site, name) in premises(c, id) {
            let label = format!("{name}   /   {}", title(c, site));
            rows.push(if site == id {
                Row::text(format!("{label}   (here)"))
            } else {
                Row::site(label, site)
            });
        }
        rows.push(Row::heading("Property and rent"));
        rows.extend(c.lease_lines(Some(id)).into_iter().skip(1).map(Row::text));
        return rows;
    }
    let e = &c.world.economy;
    if let Some(l) = c.world.lots.get(&id) {
        if !l.built() {
            rows.push(Row::heading(format!("Construction    {} / 6", l.progress)));
        } else if l.kind == Homes {
            rows.push(Row::text(format!(
                "Household food    {} portions",
                e.stock.get(&id).copied().unwrap_or_default()
            )));
        } else {
            let assigned = e.residents.values().filter(|r| r.job == Some(id)).count();
            if matches!(l.kind, Commerce | Industry | Farms) {
                let owner = match c.world.banking.firm_equity(id) {
                    Some(Some(h)) => {
                        Row::site(format!("Owner    Household at {}", c.street_address(h)), h)
                    }
                    Some(None) => Row::text("Owner    Treasury"),
                    None if c.world.finance.firms.contains_key(&id) => {
                        Row::text("Owner    Private syndicate")
                    }
                    None => Row::text("Awaiting business account"),
                };
                rows.push(owner);
                rows.push(Row::text(format!(
                    "Employees    {assigned} assigned / {} funded",
                    c.job_limit(id)
                )));
            }
            if l.kind == Commerce {
                let lines = c.venue_lines(id);
                rows.extend(lines.into_iter().skip(1).take(4).map(Row::text));
            }
            let stock = c.output_line(id);
            if !stock.is_empty() {
                rows.push(Row::text(stock));
            }
        }
    } else {
        if c.estate_at(id).is_some() {
            if c.watch_worker(id).is_some() {
                rows.push(Row::link("Follow guard", Button::Follow(Focus::Patrol(id))));
            }
            rows.extend(c.estate_info(id).iter().cloned().map(Row::text));
        } else if c.sport_at(id).is_some() {
            rows.extend(c.venue_lines(id).into_iter().skip(1).map(Row::text));
        } else {
            rows.extend(c.service_lines(id).into_iter().map(Row::text));
        }
    }
    if !c.world.lots.get(&id).is_some_and(|l| l.kind == Homes) {
        let (count, unique) = c.visits_today(id);
        if count > 0 {
            rows.push(Row::link(
                format!("Today    {count} visits   /   {unique} people"),
                I(Action::Tab(Tab::History)),
            ));
        }
    }
    let register = g.building_register(id);
    let places = c.building_places(id);
    let register_first = rows.len() % 9 == 8;
    if register_first {
        rows.push(Row::text(register.clone()));
    }
    if !places.is_empty() {
        rows.push(Row::heading("Building capacity"));
        rows.extend(
            places
                .into_iter()
                .map(|(name, n)| Row::text(format!("{name}    {n}"))),
        );
    }
    if !register_first {
        rows.push(Row::text(register));
    }
    rows.extend(c.bonus_lines(id).into_iter().map(Row::text));
    rows
}
pub(super) fn return_button(c: &mut Canvas<Button>, g: &Meadow) {
    if g.inspector.return_to.is_some() && g.tray == 12 {
        c.button(
            [455., 578., 300., 29.],
            "Back to building",
            I(Action::Return),
            false,
        );
    }
    if selected(g).is_some_and(|id| g.inspector.managing(id)) {
        c.button(
            [944., 54., 310., 28.],
            "Return to inspection",
            I(Action::Done),
            false,
        );
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) -> bool {
    let Some(id) = selected(g) else { return false };
    let s = &g.inspector;
    if s.managing(id) {
        return false;
    }
    let city = &g.city;
    if s.watch {
        watch::compact(c, g, id);
        return true;
    }
    let home = city
        .world
        .lots
        .get(&id)
        .is_some_and(|l| l.built() && l.kind == Homes)
        && s.tab == Tab::Overview
        && s.person.is_none();
    if home {
        panel::roster(c, g, id);
    }
    let top = if home { 324. } else { 85. };
    let x = 886.;
    let rect = [x - 12., top, 390., 605. - top];
    ribbon::frame(c, rect);
    c.buttons.push((rect, Button::Ignore));
    c.fitted(x, top + 8., 282., 3, &title(city, id), GOLD);
    if !s.trail.is_empty() || s.person.is_some() {
        c.button(
            [x + 285., top + 7., 44., 26.],
            "Back",
            I(Action::Back),
            false,
        );
    }
    c.button([x + 334., top + 7., 31., 26.], "X", I(Action::Close), false);
    let kind = if city.world.lots.get(&id).is_some_and(|l| l.kind == Commerce) {
        city.venue_kind(id)
    } else if let Some(s) = city.world.services.sites.get(&id) {
        s.kind.label()
    } else if city.estate_at(id).is_some() {
        "Castle"
    } else {
        city.site_label(id)
    };
    c.fitted(
        x,
        top + 40.,
        365.,
        0,
        &format!("{}   /   {}", kind, city.street_address(id)),
        SOFT,
    );
    let tabs = [
        (Tab::Overview, "Overview"),
        (Tab::People, "People"),
        (Tab::Visitors, "Visitors"),
        (Tab::Business, "Operations"),
        (Tab::History, "History"),
        (Tab::Property, "Property"),
    ];
    let w = 368. / 3.;
    for (i, (tab, name)) in tabs.into_iter().enumerate() {
        c.button(
            [
                x + (i % 3) as f32 * w,
                top + 62. + (i / 3) as f32 * 31.,
                w - 3.,
                28.,
            ],
            name,
            I(Action::Tab(tab)),
            tab == s.tab,
        );
    }
    let rows = if let Some(who) = s.person {
        details(city, id, who)
    } else if matches!(s.tab, Tab::People | Tab::Visitors) {
        people::rows(g, id, s.tab == Tab::Visitors)
    } else if s.tab == Tab::History {
        history::rows(city, id, s.regulars)
    } else if s.tab == Tab::Business {
        business::rows(g, id)
    } else {
        overview(g, id)
    };
    let n = if home { 2 } else { 9 };
    let pages = rows.len().div_ceil(n).max(1);
    let page = s.page.min(pages - 1);
    for (i, row) in rows.iter().skip(page * n).take(n).enumerate() {
        let y = top + 129. + i as f32 * 34.;
        if let Some(b) = row.action {
            c.button([x, y, 365., 28.], &row.label, b, false);
        } else {
            c.fitted(
                x + 3.,
                y + 6.,
                359.,
                0,
                &row.label,
                if row.heading { GOLD } else { WHITE },
            );
        }
    }
    if pages > 1 {
        c.button(
            [x, 528., 86., 28.],
            "< Prev",
            I(Action::Page((page + pages - 1) % pages)),
            false,
        );
        c.center(x + 182., 534., 0, &format!("{} / {pages}", page + 1), GOLD);
        c.button(
            [x + 279., 528., 86., 28.],
            "Next >",
            I(Action::Page((page + 1) % pages)),
            false,
        );
    }
    c.button([x, 564., 68., 31.], "Inside", I(Action::Inside), false);
    c.button([x + 71., 564., 63., 31.], "Watch", I(Action::Watch), false);
    c.button(
        [x + 137., 564., 62., 31.],
        "Labels",
        I(Action::Labels),
        s.labels,
    );
    c.button([x + 202., 564., 51., 31.], "Tour", I(Action::Tour), false);
    c.button(
        [x + 256., 564., 109., 31.],
        "Manage property",
        I(Action::Manage),
        false,
    );
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_person_returns_to_visitor_page() -> Result<(), String> {
        let mut g = Meadow::from_city(City::festival([36, 12, 16, 30, 24])?);
        let id = g
            .city
            .venue_ids()
            .into_iter()
            .max_by_key(|&i| g.city.venue_attendance(i))
            .unwrap();
        let who = g.city.venue_guests(id).next().unwrap();
        g.act(Button::Locate(id));
        g.act(I(Action::Tab(Tab::Visitors)));
        g.act(I(Action::Page(1)));
        g.act(I(Action::Person(who)));
        let home = g.city.world.economy.residents[&who].home;
        g.act(I(Action::Site(home)));
        assert_eq!(g.selected, Some(home));
        g.act(I(Action::Back));
        assert_eq!(g.inspector.person, Some(who));
        g.act(I(Action::Track(who)));
        assert!(g.observing());
        g.finish_observing(true);
        g.act(I(Action::Journal(who)));
        assert_eq!(g.tray, 12);
        g.act(I(Action::Return));
        assert_eq!(g.selected, Some(id));
        g.act(I(Action::Back));
        assert_eq!(g.inspector.page, 1);
        assert!(g.inspector.person.is_none());
        Ok(())
    }
    #[test]
    fn inspect_first_and_manage_explicitly() -> Result<(), String> {
        let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
        let id = g.city.venue_ids()[0];
        let before = g.city.encode()?;
        for action in [Button::Locate(id), Button::GoVenue(id)] {
            g.act(action);
            panel::draw(&mut g);
            assert_eq!(title(&g.city, id), g.city.venue_name(id));
            assert!(!g.zone_active());
            assert!(g.buttons.iter().any(|(_, b)| *b == I(Action::Manage)));
            g.act(I(Action::Manage));
            assert!(g.zone_active());
            g.act(I(Action::Done));
            assert!(!g.zone_active());
            g.act(I(Action::Tab(Tab::Property)));
            assert!(premises(&g.city, id).iter().any(|(site, _)| *site == id));
        }
        assert!(before == g.city.encode()?);
        Ok(())
    }
}
