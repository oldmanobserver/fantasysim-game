//! Searchable property directory. Keep the filtered map and rows on the same snapshot.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
mod catalog;
use catalog::*;
const PAGE: usize = 8;
const CATEGORIES: [&str; 7] = [
    "All buildings",
    "Homes",
    "Commerce",
    "Industry",
    "Farms",
    "Civic",
    "Castle",
];
const LEVELS: [&str; 5] = ["All levels", "Surface", "Underground", "Canopy", "Loft"];
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Open,
    Search,
    Clear,
    Category(usize),
    Kind(bool),
    Level,
    Bookmarks,
    Star(Id),
    Similar(Id),
    Step(bool),
    Random,
    Page(usize),
    Pick(Id),
    Visit(Id),
    Ledger(Id),
    Close,
}
use Action::*;
#[derive(Default)]
pub(super) struct Directory {
    query: String,
    typing: bool,
    ctrl: bool,
    category: usize,
    kind: String,
    level: usize,
    bookmarks: bool,
    page: usize,
    picked: Option<Id>,
    click: Option<(Id, std::time::Instant)>,
}
pub(super) fn business(city: &City, id: Id) -> Option<String> {
    (city.world.lots.get(&id).is_some_and(|l| l.kind == Commerce) || city.sport_at(id).is_some())
        .then(|| city.venue_name(id))
}
fn kinds(city: &City, category: usize) -> Vec<String> {
    let mut types = vec![String::new()];
    for e in entries(city) {
        if category == 0 || category == e.category {
            types.push(e.kind);
        }
    }
    types.sort();
    types.dedup();
    types
}
fn results(g: &Meadow) -> Vec<Entry> {
    let d = &g.buildings;
    let q = d.query.trim().to_lowercase();
    let mut rows = entries(&g.city);
    rows.retain(|r| {
        (d.category == 0 || r.category == d.category)
            && (d.kind.is_empty() || r.kind == d.kind)
            && (d.level == 0 || usize::from(r.floor) + 1 == d.level)
            && (!d.bookmarks || g.city.is_favorite_place(r.id))
            && (q.is_empty()
                || format!(
                    "{} {} {} {} #{}",
                    r.name, r.kind, r.address, CATEGORIES[r.category], r.id
                )
                .to_lowercase()
                .contains(&q))
    });
    rows.sort_by(|a, b| (&a.name, &a.address, a.id).cmp(&(&b.name, &b.address, b.id)));
    rows
}
impl Meadow {
    pub(super) fn building_input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::ModifiersChanged(m) => {
                self.buildings.ctrl = m.state().control_key();
                return false;
            }
            WindowEvent::Focused(false) => {
                self.buildings.ctrl = false;
                return false;
            }
            _ => {}
        }
        let WindowEvent::KeyboardInput { event: key, .. } = event else {
            return false;
        };
        if !key.state.is_pressed() {
            return false;
        }
        let PhysicalKey::Code(k) = key.physical_key else {
            return false;
        };
        if self.atlas.open
            || self.in_district
            || self.observing()
            || self.guided()
            || self.access.help
            || self.naming.is_some()
            || self.zone.naming.is_some()
            || !ribbon::standard(self)
        {
            return false;
        }
        if self.buildings.ctrl && k == KeyCode::KeyF {
            if !key.repeat {
                self.act(Button::Buildings(Open));
                self.act(Button::Buildings(Search));
            }
            return true;
        }
        if self.tray != 47 {
            return false;
        }
        if self.buildings.typing {
            self.building_key(k, key.text.as_deref());
            return true;
        }
        if k == KeyCode::Escape {
            self.act(Button::Buildings(Close));
            return true;
        }
        false
    }
    fn building_key(&mut self, k: KeyCode, text: Option<&str>) {
        let d = &mut self.buildings;
        match k {
            KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter => d.typing = false,
            KeyCode::Backspace => {
                d.query.pop();
            }
            KeyCode::Delete => d.query.clear(),
            _ => {
                if let Some(t) = text {
                    d.query.extend(
                        t.chars()
                            .filter(|c| !c.is_control())
                            .take(42usize.saturating_sub(d.query.chars().count())),
                    );
                }
            }
        }
        d.page = 0;
        d.picked = None;
        self.hud = true;
    }
    pub(super) fn building_action(&mut self, a: Action) {
        let last = self.buildings.click.take();
        self.buildings.typing = false;
        match a {
            Open => {
                self.atlas.open = false;
                self.tray = 47;
                self.flight.held = [false; 6];
                return;
            }
            Close => {
                self.tray = 0;
                return;
            }
            Search => {
                self.buildings.typing = true;
                return;
            }
            Clear => self.buildings = Default::default(),
            Category(n) => {
                self.buildings.category = n;
                self.buildings.kind.clear();
            }
            Kind(next) => {
                let v = kinds(&self.city, self.buildings.category);
                let i = v
                    .iter()
                    .position(|s| s == &self.buildings.kind)
                    .unwrap_or(0);
                self.buildings.kind = v[(i + if next { 1 } else { v.len() - 1 }) % v.len()].clone();
            }
            Level => self.buildings.level = (self.buildings.level + 1) % LEVELS.len(),
            Bookmarks => self.buildings.bookmarks ^= true,
            Star(id) => {
                self.city.toggle_favorite_place(id);
                return;
            }
            Similar(id) => {
                if let Some(row) = entries(&self.city).into_iter().find(|r| r.id == id) {
                    self.buildings = Directory {
                        kind: row.kind,
                        category: row.category,
                        ..Default::default()
                    };
                    self.tray = 47;
                }
            }
            Random | Step(_) => {
                let rows = results(self);
                let n = rows.len();
                if n == 0 {
                    self.tray = 47;
                    return;
                }
                let i = rows.iter().position(|r| Some(r.id) == self.selected);
                let j = match a {
                    Step(true) => i.map_or(0, |v| (v + 1) % n),
                    Step(false) => i.map_or(n - 1, |v| (v + n - 1) % n),
                    _ => {
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .subsec_nanos() as usize
                            % n
                    }
                };
                self.buildings.page = j / PAGE;
                self.buildings.picked = Some(rows[j].id);
                self.act(Button::Locate(rows[j].id));
                return;
            }
            Page(n) => {
                self.buildings.page = n;
                self.buildings.picked = None;
                return;
            }
            Pick(id) => {
                self.buildings.picked = Some(id);
                if last.is_some_and(|(prev, time)| prev == id && time.elapsed().as_millis() < 450) {
                    self.act(Button::Locate(id));
                } else {
                    self.buildings.click = Some((id, std::time::Instant::now()));
                }
                return;
            }
            Visit(id) => {
                self.act(Button::Locate(id));
                self.focus_property(id, false);
                return;
            }
            Ledger(id) => {
                self.building_ledger(id);
                return;
            }
        }
        self.buildings.page = 0;
        self.buildings.picked = None;
    }
}
const JADE: [f32; 3] = [0.39, 0.83, 0.64];
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let d = &g.buildings;
    let rows = results(g);
    let last = rows.len().saturating_sub(1) / PAGE;
    let page = d.page.min(last);
    let visible = &rows[page * PAGE..rows.len().min((page + 1) * PAGE)];
    let selected = visible
        .iter()
        .find(|e| Some(e.id) == d.picked)
        .or(visible.first());
    let b = Button::Buildings;
    c.text(26., 77., 2, "Buildings", GOLD);
    c.button(
        [204., 70., 545., 36.],
        &if d.typing {
            format!("Find   {}_", d.query)
        } else if d.query.is_empty() {
            "Ctrl+F    Name, type, address or lot #".into()
        } else {
            format!("Find   {}", d.query)
        },
        b(Search),
        d.typing,
    );
    c.button([756., 70., 87., 36.], "Clear", b(Clear), false);
    c.fitted(
        860.,
        81.,
        292.,
        0,
        &format!("{} matches    Page {} / {}", rows.len(), page + 1, last + 1),
        WHITE,
    );
    c.button([1164., 70., 89., 36.], "Close", b(Close), false);
    for (i, label) in CATEGORIES.iter().enumerate() {
        c.button(
            [25. + i as f32 * 134., 115., 129., 31.],
            label,
            b(Category(i)),
            d.category == i,
        );
    }
    c.button(
        [964., 115., 140., 31.],
        LEVELS[d.level],
        b(Level),
        d.level != 0,
    );
    c.button(
        [1110., 115., 143., 31.],
        "Favorites",
        b(Bookmarks),
        d.bookmarks,
    );
    c.button([25., 155., 34., 31.], "<", b(Kind(false)), false);
    c.button(
        [62., 155., 256., 31.],
        if d.kind.is_empty() {
            "All types   >"
        } else {
            &d.kind
        },
        b(Kind(true)),
        !d.kind.is_empty(),
    );
    if !rows.is_empty() {
        c.button([325., 155., 150., 31.], "Random match", b(Random), false);
    }
    ribbon::frame(c, [25., 199., 301., 301.]);
    let pos = |id: Id| {
        (
            31. + 2.33 * f32::from(id % SIDE),
            205. + 2.33 * f32::from(id % PLANE / SIDE),
        )
    };
    for (&id, l) in &g.city.world.lots {
        if l.kind.road() {
            let (x, y) = pos(id);
            c.rect([x, y, 2., 2.], [0.34, 0.4, 0.43]);
        }
    }
    for r in &rows {
        let (x, y) = pos(r.id);
        let rect = [x - 2., y - 2., 5., 5.];
        c.rect(
            rect,
            if g.city.is_favorite_place(r.id) {
                GOLD
            } else {
                JADE
            },
        );
        c.buttons.push((rect, Button::Locate(r.id)));
    }
    if let Some(r) = selected {
        let (x, y) = pos(r.id);
        c.rect([x - 4., y - 4., 9., 9.], WHITE);
        c.rect([x - 2., y - 2., 5., 5.], BG);
    }
    c.text(27., 510., 0, "Select a marker to locate", SOFT);
    c.text(27., 535., 0, "White   Selected", WHITE);
    c.text(27., 557., 0, "Green   Matches", JADE);
    c.text(180., 557., 0, "Gold   Saved", GOLD);
    for (i, r) in visible.iter().enumerate() {
        let y = 199. + i as f32 * 39.;
        let on = selected.is_some_and(|e| e.id == r.id);
        c.button([344., y, 909., 36.], "", b(Pick(r.id)), on);
        let ink = if on { BG } else { WHITE };
        c.fitted(354., y + 10., 221., 0, &r.name, ink);
        c.fitted(585., y + 10., 140., 0, &r.kind, ink);
        c.fitted(736., y + 10., 237., 0, &r.address, ink);
        c.fitted(987., y + 10., 250., 0, CATEGORIES[r.category], ink);
    }
    if let Some(r) = selected {
        let id = r.id;
        let saved = g.city.is_favorite_place(id);
        c.button(
            [734., 548., 120., 35.],
            if saved { "Unfavorite" } else { "Favorite" },
            b(Star(id)),
            saved,
        );
        c.button(
            [860., 548., 131., 35.],
            "Find similar",
            b(Similar(id)),
            false,
        );
        c.fitted(
            345.,
            518.,
            620.,
            0,
            &format!("{}    /    {}    /    Lot #{}", r.name, r.address, id),
            GOLD,
        );
        c.button(
            [344., 548., 128., 35.],
            "Inspect",
            Button::Locate(id),
            false,
        );
        c.button([478., 548., 124., 35.], "Visit", b(Visit(id)), false);
        if g.city.world.lots.get(&id).is_none_or(|l| l.built()) {
            c.button([608., 548., 120., 35.], "Ledger", b(Ledger(id)), false);
        }
    } else {
        c.text(
            365.,
            275.,
            1,
            "No matches. Clear filters or try another name.",
            SOFT,
        );
    }
    if page > 0 {
        c.button(
            [997., 548., 125., 35.],
            "Previous",
            b(Page(page - 1)),
            false,
        );
    }
    if page < last {
        c.button([1128., 548., 125., 35.], "Next", b(Page(page + 1)), false);
    }
}

pub(super) fn shortcuts(c: &mut Canvas<Button>, g: &Meadow) -> bool {
    if g.tray != 0
        || g.tool != Inspect
        || g.observing()
        || g.guided()
        || !ribbon::standard(g)
        || g.access.help
        || g.in_district
        || g.follow.is_some()
    {
        return false;
    }
    let Some(id) = g.selected else { return false };
    let city = &g.city;
    let Some(root) = city
        .service_at(id)
        .or_else(|| city.estate_at(id))
        .or_else(|| {
            let r = city.root(id);
            city.world.plots.contains_key(&r).then_some(r)
        })
    else {
        return false;
    };
    let b = Button::Buildings;
    let saved = city.is_favorite_place(root);
    c.button(
        [346., 611., 147., 28.],
        " < Prev match",
        b(Step(false)),
        false,
    );
    c.button(
        [499., 611., 140., 28.],
        "Find similar",
        b(Similar(root)),
        false,
    );
    c.button(
        [645., 611., 135., 28.],
        if saved { "Unfavorite" } else { "Favorite" },
        b(Star(root)),
        saved,
    );
    c.button(
        [786., 611., 147., 28.],
        "Next match >",
        b(Step(true)),
        false,
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(g: &mut Meadow, b: Button) {
        panel::draw(g);
        let ([x, y, w, h], _) = g
            .buttons
            .iter()
            .find(|(_, v)| *v == b)
            .copied()
            .expect("missing directory control");
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(b), "obstructed at {x},{y}");
        g.act(b);
    }
    #[test]
    fn favorite_similar_and_resume() -> Result<(), String> {
        let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
        g.capture("vale_venues");
        let id = g.city.venue_ids()[0];
        let b = Button::Buildings;
        g.act(Button::Locate(id));
        click(&mut g, b(Star(id)));
        click(&mut g, b(Similar(id)));
        let saved = g.city.encode()?;
        g.city.restore(&saved)?;
        let kind = g.city.venue_kind(id);
        assert!(results(&g).iter().all(|r| r.kind == kind));
        click(&mut g, b(Bookmarks));
        assert_eq!(results(&g).len(), 1);
        click(&mut g, b(Random));
        click(&mut g, b(Step(true)));
        click(&mut g, b(Step(false)));
        assert_eq!(g.selected, Some(id));
        click(&mut g, b(Open));
        assert_eq!(g.buildings.kind, kind);
        click(&mut g, b(Star(id)));
        assert!(results(&g).is_empty());
        click(&mut g, b(Clear));
        let first = results(&g)[0].id;
        click(&mut g, b(Pick(first)));
        click(&mut g, b(Pick(first)));
        assert_eq!(g.selected, Some(first));
        Ok(())
    }
    #[test]
    fn search_and_visit() -> Result<(), String> {
        let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
        g.capture("vale_venues");
        let b = Button::Buildings;
        click(&mut g, b(Open));
        let id = g.city.venue_ids()[0];
        let before = g.city.encode()?;
        for text in [
            g.city.venue_name(id),
            g.city.venue_kind(id).to_lowercase(),
            g.city.street_address(id),
        ] {
            click(&mut g, b(Clear));
            click(&mut g, b(Category(2)));
            click(&mut g, b(Search));
            g.building_key(KeyCode::KeyA, Some(&text));
            assert!(results(&g).iter().any(|e| e.id == id));
        }
        click(&mut g, b(Pick(id)));
        click(&mut g, b(Visit(id)));
        assert_eq!(g.selected, Some(id));
        assert_eq!(g.tray, 0);
        assert!(before == g.city.encode()?);
        Ok(())
    }
}
