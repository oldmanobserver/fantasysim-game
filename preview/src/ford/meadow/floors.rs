//! Per-property display only. Never change the city layer or the saved simulation.
use super::super::ui::{Canvas, BG};
use super::*;
use std::cell::Cell;
use view::interior;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(super) enum Mode {
    #[default]
    Auto,
    Exterior,
    Cellar,
    Through(usize),
    Only(usize),
    Spread,
}
use Mode::*;

#[derive(Default)]
pub(super) struct Floors {
    selected: Option<(Id, Mode)>,
    focus: Option<(Id, usize)>,
    walking: Cell<Option<(Id, u64, Mode)>>,
    rendered: Option<(Id, Mode)>,
    bedding: Option<(Id, u64, bool)>,
}

impl Mode {
    pub(super) fn visible(self, n: usize) -> bool {
        match self {
            Cellar | Exterior => false,
            Through(k) => n <= k,
            Only(k) => n == k,
            _ => true,
        }
    }
    pub(super) fn extra(self, n: usize) -> f32 {
        if self == Spread {
            n as f32 * 1.4
        } else {
            0.
        }
    }
}

impl Meadow {
    pub(super) fn building_register(&self, cell: Id) -> String {
        let city = &self.city;
        let id = city
            .service_at(cell)
            .or_else(|| city.estate_at(cell))
            .unwrap_or_else(|| city.root(cell));
        let (w, d) = if let Some(s) = city.world.services.sites.get(&id) {
            let size = s.kind.size();
            (size, size)
        } else if let Some(e) = city.world.castle.estates.get(&id) {
            let size = e.kind.size();
            (size, size)
        } else if let Some(p) = city.world.plots.get(&id) {
            (Id::from(p.width), Id::from(p.depth))
        } else {
            (1, 1)
        };
        let n = interior::storeys(self, id);
        let cellar = if city.home_cellar(id) {
            " + cellar"
        } else {
            ""
        };
        let entry = city
            .service_road(id)
            .or_else(|| city.estate_road(id))
            .or_else(|| city.door(id))
            .map_or_else(
                || "No access".to_string(),
                |gate| format!("Entry {},{}", gate % SIDE + 1, gate / SIDE % SIDE + 1),
            );
        format!("{w} x {d} plot  /  {n}F{cellar}  /  {entry}")
    }
    pub(super) fn floor_site(&self) -> Option<Id> {
        let (site, _) = interior::candidate(self)?;
        (interior::storeys(self, site) > 1).then_some(site)
    }
    fn floor_choice(&self, site: Id) -> Mode {
        if self.observing() {
            return Auto;
        }
        let n = interior::storeys(self, site);
        match self.floors.selected {
            Some((root, mode)) if root == site => match mode {
                Through(i) | Only(i) if i >= n => Auto,
                _ => mode,
            },
            _ => Auto,
        }
    }
    pub(super) fn floor_mode(&self, site: Id) -> Mode {
        let choice = self.floor_choice(site);
        if choice != Auto || self.first_person() {
            return choice;
        }
        self.visit
            .filter(|v| v.site == site && self.observing())
            .and_then(|v| {
                self.floors
                    .walking
                    .get()
                    .filter(|&(root, id, _)| root == site && id == v.person)
            })
            .map_or(Through(0), |(_, _, k)| k)
    }
    pub(super) fn record_floor(&self, site: Id, id: u64, level: Mode) {
        self.floors.walking.set(Some((site, id, level)));
    }
    pub(super) fn sync_floors(&mut self) {
        // Only the exposed room needs bedding updates, including cottages
        // with no floor picker. Avoid scanning the household on every frame.
        let focused = interior::interior_key(self).map(|(id, _)| id);
        let tick = self.city.world.ticks;
        if self.floors.bedding.map(|(id, t, _)| (id, t)) != focused.map(|id| (id, tick)) {
            let next = focused.map(|id| {
                let beds = self.city.household_room(id);
                let open = beds > 0
                    && self.city.family(id).0 > beds
                    && interior::home::bedding_open(self, id);
                (id, tick, open)
            });
            if self.floors.bedding.map(|(_, _, open)| open) != next.map(|(_, _, open)| open) {
                self.world = true;
            }
            self.floors.bedding = next;
        }
        let site = self.floor_site();
        if self.visit.is_none() {
            self.floors.walking.set(None);
        }
        if self
            .floors
            .selected
            .is_some_and(|(id, _)| Some(id) != site || self.observing())
        {
            self.floors.selected = None;
            self.floors.focus = None;
        }
        let next = site.map(|id| (id, self.floor_mode(id)));
        if self.floors.rendered != next {
            self.floors.rendered = next;
            self.world = true;
            self.hud = true;
            self.actors = true;
        }
    }
    pub(super) fn set_floor(&mut self, mode: Mode) {
        let Some(id) = self.floor_site() else { return };
        if self.observing() {
            return;
        }
        match mode {
            Only(k) | Through(k) => self.floors.focus = Some((id, k)),
            Cellar | Auto => self.floors.focus = None,
            _ => {}
        }
        self.floors.selected = (mode != Auto).then_some((id, mode));
        self.world = true;
        self.hud = true;
        self.mark = true;
        self.actors = true;
    }
    pub(super) fn floor_camera(&self, mut cam: Camera) -> Camera {
        if let Some((id, mode)) = self
            .floors
            .selected
            .filter(|_| !self.observing() && !self.in_district)
        {
            if self.floor_site() == Some(id) {
                let rise = interior::rise(self, id);
                match mode {
                    Through(n) | Only(n) => cam.target.y += rise * n as f32,
                    Spread => {
                        let lift = (rise + mode.extra(1))
                            * (interior::storeys(self, id) - 1
                                + usize::from(self.city.home_cellar(id)))
                                as f32;
                        cam.target.y += lift * 0.5;
                        cam.radius += lift * 0.94;
                        cam.pitch = cam.pitch.min(0.54);
                    }
                    _ => {}
                }
            }
        }
        cam
    }
    fn current_level(&self, id: Id) -> usize {
        self.floors
            .focus
            .filter(|(site, _)| *site == id)
            .map_or(0, |(_, k)| {
                k.min(interior::storeys(self, id).saturating_sub(1))
            })
    }
    pub(super) fn floor_key(&mut self, key: KeyCode) -> bool {
        if !matches!(key, KeyCode::PageUp | KeyCode::PageDown)
            || self.observing()
            || self.access.help
            || self.menu_open()
        {
            return false;
        }
        let Some(id) = self.floor_site() else {
            return false;
        };
        let mode = self.floor_choice(id);
        let index = self.current_level(id);
        if mode == Cellar || (key == KeyCode::PageDown && index == 0 && self.city.home_cellar(id)) {
            self.set_floor(if mode == Cellar && key == KeyCode::PageUp {
                Through(0)
            } else {
                Cellar
            });
            return true;
        }
        let index = if key == KeyCode::PageUp {
            (index + 1).min(interior::storeys(self, id) - 1)
        } else {
            index.saturating_sub(1)
        };
        self.set_floor(if matches!(mode, Only(_)) {
            Only(index)
        } else {
            Through(index)
        });
        true
    }
}

const STOPS: [(&str, i32, i32); 16] = [
    ("Street overview", 0, 0),
    ("Human cottage", 33, 45),
    ("Dwarf family home", 34, 45),
    ("Elf manor", 36, 45),
    ("Gnome mansion", 39, 45),
    ("Halfling estate", 43, 45),
    ("Draconian house", 48, 45),
    ("Orc townhouse", 50, 45),
    ("Goblin townhouse", 52, 45),
    ("Library", 54, 44),
    ("Hospital", 56, 43),
    ("Brewery", 52, 47),
    ("Workshop", 56, 47),
    ("New arrivals", 59, 47),
    ("Making room", 61, 47),
    ("A new bed", 63, 47),
];
impl Meadow {
    pub(super) fn walk_jump(&mut self, n: i8) {
        let Some(current) = self.walk_stop else {
            return;
        };
        if n == 0 {
            self.walk_stop = None;
            self.hud = true;
            return;
        }
        let i = (current as i32 + n as i32).rem_euclid(STOPS.len() as i32) as usize;
        self.walk_stop = Some(i);
        self.tool = Inspect;
        self.tray = 0;
        self.camera.yaw = if STOPS[i].2 == 47 {
            std::f32::consts::PI
        } else {
            0.
        };
        self.camera.pitch = 0.98;
        self.selected = None;
        if i == 0 {
            self.release_focus();
            self.frame_house_walk();
        } else {
            let (_, x, z) = STOPS[i];
            let root = tile(x, z).unwrap();
            self.selected = Some(root);
            self.focus_property(root, false);
            self.message = match i {
                13 => "New arrivals   /   Watch bedding unfold at 20:00".into(),
                14 => "Making room   /   Resume through midnight to see the next review".into(),
                15 => "A new bed   /   Watch morale recover after the purchase".into(),
                _ => {
                    let count = interior::storeys(self, root);
                    format!(
                        "{}    /    {count} floor{}",
                        STOPS[i].0,
                        if count == 1 { "" } else { "s" }
                    )
                }
            };
        }
        self.refresh();
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if !ribbon::standard(g)
        || g.guided()
        || g.access.help
        || g.in_district
        || g.tray > 5
        || g.regional_selection.is_some()
    {
        return;
    }
    if let Some(i) = g.walk_stop.filter(|_| !g.observing() && g.tool == Inspect) {
        c.panel([440., 579., 400., 38.], BG);
        c.button([444., 583., 42., 30.], "<", Button::WalkStop(-1), false);
        c.center(
            615.,
            591.,
            0,
            &format!("{}   {}", i, STOPS[i].0),
            super::super::ui::GOLD,
        );
        c.button([748., 583., 42., 30.], ">", Button::WalkStop(1), false);
        c.button([794., 583., 42., 30.], "X", Button::WalkStop(0), false);
    }
    let Some(id) = g.floor_site() else { return };
    let count = interior::storeys(g, id);
    if g.observing() {
        if g.floor_mode(id) == Cellar {
            c.panel([552., 60., 176., 28.], BG);
            c.center(640., 66., 0, "Following   Cellar", super::super::ui::GOLD);
        } else if let Through(k) = g.floor_mode(id) {
            c.panel([552., 60., 176., 28.], BG);
            c.center(
                640.,
                66.,
                0,
                &format!("Following   {} / {}", k + 1, count),
                super::super::ui::GOLD,
            );
        }
        return;
    }
    let mode = g.floor_choice(id);
    let level = g.current_level(id);
    let only = matches!(mode, Only(_));
    let cellar = g.city.home_cellar(id);
    let w = 344. + count as f32 * 42. + if cellar { 70. } else { 0. };
    let mut x = 640. - w * 0.5;
    c.panel([x - 4., 60., w + 8., 60.], BG);
    let hint = match mode {
        Auto => "Ground floor   /   PgUp and PgDn change floors".into(),
        Only(k) => format!(
            "Floor {} alone   /   Isolate again to show lower floors",
            k + 1
        ),
        Through(k) => format!("Floors 1 to {}   /   Higher floors hidden", k + 1),
        Exterior => "Exterior   /   Auto returns inside".into(),
        Cellar => "Cellar   /   PgUp returns to the ground floor".into(),
        Spread => format!(
            "Floors separated   /   Isolate returns to floor {}",
            level + 1
        ),
    };
    c.fitted(x + 5., 98., w - 10., 0, &hint, super::super::ui::GOLD);
    let mut item = |width: f32, label: &str, value: Mode, active: bool| {
        c.button(
            [x, 64., width - 3., 30.],
            label,
            Button::Floors(value),
            active,
        );
        x += width;
    };
    item(92., "Exterior", Exterior, mode == Exterior);
    item(62., "Auto", Auto, mode == Auto);
    if cellar {
        item(70., "Cellar", Cellar, mode == Cellar);
    }
    for n in 0..count {
        item(
            42.,
            &(n + 1).to_string(),
            if only { Only(n) } else { Through(n) },
            matches!(mode,Only(k)|Through(k) if k==n),
        );
    }
    item(
        103.,
        "Isolate",
        if only { Through(level) } else { Only(level) },
        only,
    );
    item(87., "Spread", Spread, mode == Spread);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Meadow {
        let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24]).unwrap());
        g.size = (1280, 720);
        g.paused = true;
        g.walk_stop = Some(0);
        g.frame_house_walk();
        g
    }

    #[test]
    fn stop_controls_inspect_all_floors_without_editing_city() {
        let mut g = town();
        let saved = g.city.encode().unwrap();
        let initial = g.layer;
        for (stop, &(_, x, z)) in STOPS.iter().enumerate().skip(1) {
            g.act(Button::WalkStop(1));
            assert_eq!(g.walk_stop, Some(stop));
            g.camera.target = g.flight.destination.take().unwrap();
            g.camera.radius = g.zoom;
            let id = tile(x, z).unwrap();
            g.sync_floors();
            assert_eq!(view::interior_key(&g).map(|v| v.0), Some(id));
            panel::draw(&mut g);
            assert!(g.buttons.iter().any(|(_, b)| *b == Button::WalkStop(1)));
            let count = interior::storeys(&g, id);
            assert!(g.building_register(id).contains(&format!("{count}F")));
            assert!(g.building_register(id).contains("plot"));
            if count == 1 {
                continue;
            }
            for k in interior::home::room_links(&g, id) {
                assert!(k < count);
            }
            assert!(g.buttons.iter().any(|(_, b)| *b == Button::Floors(Spread)));
            for n in 0..count {
                g.act(Button::Floors(Only(n)));
                assert!((0..count).all(|k| g.floor_mode(id).visible(k) == (k == n)));
                assert_eq!(g.floor_site(), Some(id));
            }
            g.act(Button::Floors(Spread));
            assert!(g.surface_camera().radius > g.camera.radius);
            assert_eq!(g.current_level(id), count - 1);
            g.act(Button::Floors(Auto));
            assert_eq!(g.current_level(id), 0);
            g.act(Button::Floors(Exterior));
            assert!(view::interior_key(&g).is_none());
            assert!(g.floor_key(KeyCode::PageUp));
            assert_eq!(g.floor_mode(id), Through(1));
            assert!(g.floor_key(KeyCode::PageDown));
            assert_eq!(g.floor_mode(id), Through(0));
            assert_eq!(g.layer, initial);
        }
        assert_eq!(saved, g.city.encode().unwrap());
    }
    #[test]
    fn follow_changes_the_cut_when_the_person_walks_upstairs() {
        let mut g = town();
        let home = tile(43, 45).unwrap();
        let who = *g
            .city
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| r.home == home)
            .unwrap()
            .0;
        let door = g.city.door(home).unwrap();
        let r = g.city.world.economy.residents.get_mut(&who).unwrap();
        r.at = door;
        r.next = door;
        r.target = Some(home);
        r.blocked = false;
        g.start_observing(who);
        g.update_visit(who, 0.);
        let visit = g.visit.as_mut().unwrap();
        visit.action = "Reading";
        visit.progress = 0.;
        view::world_people(&mut g);
        assert_eq!(g.floor_mode(home), Through(0));
        g.visit.as_mut().unwrap().progress = 1.;
        g.clock = 1.;
        view::world_people(&mut g);
        assert_eq!(g.floor_mode(home), Through(3));
        g.visit.as_mut().unwrap().action = "Fetching supplies";
        view::world_people(&mut g);
        assert_eq!(g.floor_mode(home), Cellar);
        g.switch_view();
        assert_eq!(g.floor_mode(home), Cellar);
        g.switch_view();
        assert_eq!(g.floor_mode(home), Auto);
        g.finish_observing(true);
        g.sync_floors();
        assert_eq!(g.floor_mode(home), Through(0));
    }
}
