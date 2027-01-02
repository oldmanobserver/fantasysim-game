use crate::diagnostics::event as log_event;
mod alerts;
mod atlas;
mod buildings;
mod desktop;
mod district;
mod finder;
mod flight;
mod heights_view;
mod inspector;
mod work_panel;
use flight::height;
mod review;
#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Person(u64),
    Freight(Id),
    Patrol(Id),
    Party,
}
mod access;
mod bells;
mod breach;
mod cinema;
mod civic;
mod discovery;
mod floors;
mod history;
mod home;
mod keep_view;
mod lantern;
mod medallions;
mod observation;
mod panel;
mod people;
mod pioneers;
mod region_map;
mod regions;
mod ribbon;
mod riding;
mod roads;
#[cfg_attr(not(windows), allow(dead_code))]
mod score;
mod street_view;
mod studio;
#[cfg(test)]
mod treasury_capture;
mod trends;
mod tutorial;
mod view;
mod zoning;
use super::{
    Camera, Gpu, KeyCode, Mesh, MouseButton, MouseScrollDelta, PhysicalKey, Terrain, WindowEvent, V,
};
use observer_sim::meadow::*;
use std::{fs, path::PathBuf};
use Use::*;
#[derive(Clone, Copy, PartialEq)]
enum Button {
    Atlas(atlas::Op),
    WalkStop(i8),
    Floors(floors::Mode),
    RegionMap(region_map::Op),
    Tour(cinema::Action),
    People(people::Action),
    Observe,
    Eyes,
    Alert(alerts::Action),
    Region(u8),
    RoadShape(u8),
    Menu,
    Graduate,
    CameraNext,
    CivicAnswer(u8),
    Journey(u8),
    Pioneer(pioneers::Action),
    Discovery(discovery::Action),
    NextGuide,
    FreeGuide,
    Mentor(tutorial::Coach),
    Chapters,
    LeaveLesson,
    Foreign(diplomacy::Action),
    Locate(Id),
    FindSettlers,
    FoldWork,
    CloseWork,
    CycleWork,
    WorkOrder(Id, bool, bool),
    BudgetPage(u8),
    HistoryDays(usize),
    HistoryMetric,
    InspectGoal(usize),
    PinGoal,
    ExploreBack,
    LessonFold,
    ContinueSchool,
    Buildings(buildings::Action),
    InspectSite(inspector::Action),
    Journal(u64),
    SleepPage(Id, usize),
    NextResident,
    Directory(usize),
    Family(usize),
    Hours,
    Legacy(legacy::Action),
    Bank(banking::Action),
    Council(society::Action),
    Goal(ambitions::Action),
    GoalsPage(u8),
    Record,
    Facility(services::Kind),
    Money(finance::Action),
    PreviewBudget(finance::Action),
    CancelBudget,
    RouteDetail,
    VenuePage(usize),
    GoVenue(Id),
    Lease(i64),
    Residential(bool),
    Develop,
    SellDeed,
    Unit(Id),
    Textile(bool),
    Desk(usize),
    NextNominee,
    AllNominees,
    Appoint(Option<u64>),
    BridgeAid,
    Patron(usize),
    Association(bool),
    Difficulty,
    ProtestPolicy,
    Concessions,
    Respond(crises::Action),
    FarmAid,
    March(frontier::Action),
    Alliance(alliances::Action),
    Festival,
    Scry,
    Casting,
    Department(budgets::Action),
    SetGate,
    River(i8),
    Circuit,
    Tray(u8),
    Access(access::Action),
    Studio(studio::Command),
    History(history::Action),
    Lantern(lantern::Command),
    Breach(breach::Command),
    Tool(Use),
    Estate(CastleKind),
    Level(u16),
    Elevate(i8),
    Visit(Id),
    NameTree(Id),
    BuildTool(Build),
    Policy,
    Zone(zoning::Action),
    Civic(civic::Action),
    Organic,
    Undo,
    Redo,
    Play,
    Speed,
    Save,
    Load,
    Turn(i8),
    Reset,
    Follow(Focus),
    District(district::Command),
    Ignore,
}
mod pace;
type CityScore = (u64, u32, u64, usize, u32, u32);
pub struct Meadow {
    alerts: alerts::Board,
    visual_detail: [u8; 12],
    watching: Option<observer_sim::meadow::connected::Key>,
    realm: Option<Box<observer_sim::meadow::connected::Realm>>,
    guide_index: Option<u8>,
    guide_hint: bool,
    guide_graduation: bool,
    guide_story: bool,
    guide_read: Option<u8>,
    menu: home::Menu,
    regional_selection: Option<u16>,
    charter: observer_sim::meadow::province::Charter,
    proposals: Option<(u16, [Result<String, String>; 2])>,
    training: tutorial::Training,
    lesson: Option<usize>,
    pulse: f32,
    desk: usize,
    nominee: usize,
    tray: u8,
    budget_page: u8,
    history_days: usize,
    trends: trends::Trends,
    goal_index: usize,
    pinned: Option<usize>,
    lesson_fold: bool,
    exploration: u8,
    buildings: buildings::Directory,
    inspector: inspector::State,
    pending_budget: Option<finance::Action>,
    route_detail: bool,
    venue_focus: Option<Id>,
    venue_page: usize,
    zone: zoning::Menu,
    portraits: civic::Portraits,
    civic: CivicPlan,
    signatures: bool,
    goals: u8,
    resident_index: usize,
    search_name: String,
    directory_page: usize,
    previous: Vec<CityScore>,
    facility: Option<services::Kind>,
    pub camera: Camera,
    district: Option<Box<district::Lab>>,
    in_district: bool,
    city: City,
    lantern: lantern::Menu,
    access: access::Menu,
    discovery: discovery::State,
    studio: studio::Menu,
    history: history::Menu,
    breach: breach::Menu,
    layer: u16,
    build: Option<Build>,
    naming: Option<(Id, String)>,
    paused: bool,
    speed: u32,
    timing: pace::Meter,
    clock: f32,
    tool: Use,
    estate: Option<CastleKind>,
    selected: Option<Id>,
    stroke: Option<Id>,
    region: regions::Visit,
    path: roads::Stroke,
    hover: Option<Id>,
    pan: bool,
    orbit: bool,
    pick_pending: bool,
    control: bool,
    shift: bool,
    flight: flight::Flight,
    zoom: f32,
    cursor: (f32, f32),
    size: (u32, u32),
    buttons: Vec<([f32; 4], Button)>,
    message: String,
    base: bool,
    vegetation: bool,
    relief: view::Relief,
    streets: std::cell::RefCell<view::walking::Street>,
    walking_memory: std::cell::RefCell<view::walking::Memory>,
    audience: std::cell::RefCell<view::Audience>,
    approach: std::collections::HashMap<u64, (Id, Id)>,
    tour: cinema::State,
    people: people::State,
    atlas: atlas::Guide,
    walk_stop: Option<usize>,
    sleep_page: Option<(Id, usize)>,
    floors: floors::Floors,
    visit: Option<view::Visit>,
    checkout: Option<(Id, u64)>,
    observation: observation::State,
    follow: Option<Focus>,
    finder: finder::Finder,
    work_folded: bool,
    work_notice: Option<(u64, &'static str)>,
    ride: Option<riding::Ride>,
    detail_center: Option<V>,
    hidden: Vec<Id>,
    treetop: Option<Id>,
    center_tree: bool,
    climb: f32,
    world: bool,
    mark: bool,
    hud: bool,
    actors: bool,
}
fn home() -> Camera {
    Camera {
        target: V::new(0., 0.55, 0.),
        yaw: 0.,
        pitch: 0.76,
        radius: 39.,
    }
}
fn directory() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("FantasyObserver")
        .join("Meadow-v16")
}
fn point(id: Id) -> V {
    V::new(
        (id % SIDE) as f32 * 2. + 1. - SIDE as f32,
        0.55,
        (id % PLANE / SIDE) as f32 * 2. + 1. - SIDE as f32,
    )
}
impl Meadow {
    pub fn new(t: &Terrain) -> Self {
        Self::from_city(City::from_terrain(t))
    }
    fn from_city(city: City) -> Self {
        Self {
            alerts: Default::default(),
            visual_detail: [2; 12],
            watching: None,
            realm: None,
            guide_index: None,
            guide_hint: false,
            guide_graduation: false,
            guide_story: false,
            guide_read: None,
            menu: Default::default(),
            regional_selection: None,
            charter: Default::default(),
            proposals: None,
            training: Default::default(),
            lesson: None,
            pulse: 0.,
            camera: home(),
            district: None,
            in_district: false,
            desk: 0,
            nominee: 0,
            tray: 1,
            budget_page: 0,
            history_days: 30,
            trends: Default::default(),
            goal_index: 5,
            pinned: None,
            lesson_fold: false,
            exploration: 0,
            buildings: Default::default(),
            inspector: Default::default(),
            pending_budget: None,
            route_detail: false,
            venue_focus: None,
            venue_page: 0,
            zone: Default::default(),
            portraits: Default::default(),
            civic: Default::default(),
            signatures: false,
            goals: 0,
            resident_index: 0,
            search_name: String::new(),
            directory_page: 0,
            previous: Vec::new(),
            facility: None,
            city,
            lantern: Default::default(),
            access: access::Menu::initial(),
            discovery: Default::default(),
            studio: Default::default(),
            history: Default::default(),
            breach: Default::default(),
            layer: 0,
            build: None,
            naming: None,
            paused: true,
            speed: 1,
            timing: Default::default(),
            clock: 0.,
            tool: Road,
            estate: None,
            selected: None,
            stroke: None,
            region: Default::default(),
            path: Default::default(),
            hover: None,
            pan: false,
            orbit: false,
            pick_pending: false,
            shift: false,
            control: false,
            flight: Default::default(),
            zoom: home().radius,
            cursor: (0., 0.),
            size: (1280, 720),
            buttons: vec![],
            message: String::new(),
            base: true,
            vegetation: true,
            relief: Default::default(),
            streets: Default::default(),
            walking_memory: Default::default(),
            audience: Default::default(),
            approach: Default::default(),
            tour: Default::default(),
            people: Default::default(),
            atlas: Default::default(),
            walk_stop: None,
            sleep_page: None,
            floors: floors::Floors::default(),
            visit: None,
            checkout: None,
            observation: Default::default(),
            follow: None,
            finder: Default::default(),
            work_folded: false,
            work_notice: None,
            ride: None,
            detail_center: None,
            hidden: vec![],
            treetop: None,
            center_tree: true,
            climb: 0.,
            world: true,
            mark: true,
            hud: true,
            actors: true,
        }
    }
    pub fn suspend_input(&mut self) {
        self.flight.held = [false; 6];
        self.orbit = false;
        self.pan = false;
        self.control = false;
        self.shift = false;
        self.stroke = None;
        self.mark = true;
    }
    pub fn refresh(&mut self) {
        self.base = true;
        self.world = true;
        self.vegetation = true;
        self.mark = true;
        self.hud = true;
        self.actors = true;
        self.pan = false;
        self.orbit = false;
        self.stroke = None;
    }
    pub fn time(&self) -> f32 {
        if self.in_district {
            return self.district.as_ref().unwrap().town.ticks as f32 + self.clock;
        }
        self.city.world.ticks as f32 + self.clock
    }
    fn scale(&self) -> f32 {
        let fit = (self.size.0 as f32 / 1280.).min(self.size.1 as f32 / 720.);
        fit * self.ui_factor()
    }
    pub fn surface_camera(&self) -> Camera {
        self.floor_camera(self.base_camera())
    }
    fn base_camera(&self) -> Camera {
        if self.close_view() {
            return self.camera;
        }
        let mut c = self.camera;
        // Keep the lesson plots inside the central HUD area on narrow windows.
        if self.guided() && self.layer == 0 {
            c.radius *= (self.size.1 as f32 / (720. * self.scale())).clamp(1., 3.);
        }
        if !self.in_district {
            let y = self.elevation();
            let surface = (1. - y.abs() / 3.7).clamp(0., 1.);
            let ground_aim = c.target.y + self.relief.rise(c.target) * surface + y;
            c.target.y = ground_aim;
            let (s, r) = c.yaw.sin_cos();
            let (h, v) = c.pitch.sin_cos();
            let eye = c.target + c.radius * V::new(v * s, h, v * r);
            let floor = (self.relief.rise(eye) + c.eye_floor()) * surface + y;
            c.target.y += (floor - eye.y).max(0.);
        }
        c
    }
    fn hit(&self) -> Option<Id> {
        let (eye, ray) = self.pointer_ray()?;
        let hit = self.ground_hit(eye, ray);
        // Empty air is transparent to inspection. Keep layered building tools exact.
        if self.tool == Inspect
            && self.tray == 0
            && self.build.is_none()
            && self.facility.is_none()
            && self.estate.is_none()
            && !self.guided()
            && self.reading_floor() >= 2
            && ray.y < -0.001
            && !hit.is_some_and(|id| {
                self.city.world.strata.terrain.contains(&id)
                    || self.city.world.lots.contains_key(&id)
            })
        {
            let ground = self.relief.pick(eye, ray);
            if let Some(id) = tile(
                ((ground.x + SIDE as f32) / 2.).floor() as i32,
                ((ground.z + SIDE as f32) / 2.).floor() as i32,
            ) {
                if self.city.world.lots.contains_key(&id) {
                    return Some(id);
                }
            }
        }
        hit
    }
    fn pointer_ray(&self) -> Option<(V, V)> {
        let (x, y) = self.cursor;
        if self.button().is_some() {
            return None;
        }
        let c = self.surface_camera();
        let (s, r) = c.yaw.sin_cos();
        let (h, v) = c.pitch.sin_cos();
        let mut eye = c.target + c.radius * V::new(v * s, h, v * r);
        if self.in_district {
            eye.y = eye.y.max(c.eye_floor());
        }
        let h = (eye - c.target).normalize().y;
        let v = (1. - h * h).sqrt();
        let unit = 2. * 0.39f32.tan() * self.scale() / self.size.1 as f32;
        let ray = V::new(-s * v, -h, -r * v)
            + V::new(r, 0., -s) * (x - 640.) * unit
            + V::new(-s * h, v, -r * h) * (360. - y) * unit;
        Some((eye, ray))
    }
    fn ground_hit(&self, eye: V, ray: V) -> Option<Id> {
        if ray.y >= -0.001 {
            return None;
        }
        let level = self.reading_floor();
        let p = if level == 0 && !self.in_district {
            self.relief.pick(eye, ray)
        } else {
            eye + ray * ((height(level) + 0.55 - eye.y) / ray.y)
        };
        tile(
            if self.in_district {
                (((p.x + SIDE as f32) / 2.).floor() as i32).rem_euclid(i32::from(SIDE))
            } else {
                ((p.x + SIDE as f32) / 2.).floor() as i32
            },
            ((p.z + SIDE as f32) / 2.).floor() as i32,
        )
        .map(|id| {
            if self.in_district {
                id
            } else {
                id + level * PLANE
            }
        })
    }
    // Intersect the visible deck and home volumes independently of ground editing.
    fn landmark(&self) -> Option<Id> {
        if self.in_district || self.elevation() < -1. || self.guided() {
            return None;
        }
        let (eye, ray) = self.pointer_ray()?;
        let st = &self.city.world.strata;
        let mut nearest = f32::INFINITY;
        let mut hit = None;
        let mut test = |id: Id, base: f32, h: f32| {
            let center = point(id) + V::Y * (base + h * 0.5);
            let extent = V::new(1., h * 0.5, 1.);
            let a = (center - extent - eye) / ray;
            let b = (center + extent - eye) / ray;
            let near = a.min(b).max_element().max(0.);
            if near <= a.max(b).min_element() && near < nearest {
                nearest = near;
                hit = Some(self.city.root(id));
            }
        };
        for &id in st.terrain.range(2 * PLANE..3 * PLANE) {
            let house = self
                .city
                .world
                .lots
                .get(&self.city.root(id))
                .is_some_and(|l| l.built() && !l.kind.road());
            test(id, view::HEIGHT - 0.25, if house { 3.4 } else { 1. });
        }
        for &id in st.terrain.range(PLANE..2 * PLANE) {
            let root = self.city.root(id);
            if self
                .city
                .world
                .lots
                .get(&root)
                .is_some_and(|l| l.built() && l.kind == Homes)
                && self.city.vertical_clear(id)
            {
                test(id, self.relief.rise(point(id)), 3.1);
            }
        }
        for &id in st.stairs.union(&st.lifts).filter(|&&id| floor(id) == 1) {
            test(
                id,
                self.relief.rise(point(id)),
                if st.lifts.contains(&id) { 3.8 } else { 2. },
            );
        }
        hit
    }
    fn zoom_by(&mut self, n: f32) {
        if self.close_view() {
            return self.zoom_chase(n);
        }
        let old = self.camera.radius;
        self.flight.anchor = None;
        self.flight.destination = None;
        if n > 0.
            && !self.observing()
            && self.flight.y.abs() < 0.1
            && self.flight.goal.abs() < 0.1
            && self.treetop.is_none()
            && self.stroke.is_none()
            && self.tool == Inspect
            && self.build.is_none()
        {
            if let Some(id) = self.landmark().filter(|&i| floor(i) == 2) {
                self.follow = None;
                self.treetop = Some(id);
                self.center_tree = true;
                self.zoom = self.zoom.min(13.);
            }
        }
        self.zoom = (self.zoom * (-n * 0.14).exp()).clamp(
            if self.in_district { 4. } else { 1.05 },
            if self.in_district { 36. } else { 108. },
        );
        if !self.in_district
            && self.treetop.is_none()
            && self.follow.is_none()
            && n > 0.
            && old - self.zoom > 0.01
        {
            if let Some((eye, ray)) = self.pointer_ray().filter(|(_, r)| r.y < -0.12) {
                let focus = self.surface_camera().target;
                let hit = eye + ray * ((focus.y - eye.y) / ray.y);
                let end = self.camera.target + (hit - focus) * (1. - self.zoom / old);
                self.flight.anchor = Some((end, old - self.zoom));
            }
        }
        if self.zoom >= 23. {
            self.treetop = None;
        }
    }
    fn button(&self) -> Option<Button> {
        let (x, y) = self.cursor;
        self.buttons
            .iter()
            .rev()
            .find(|([a, b, w, h], _)| x >= *a && x < a + w && y >= *b && y < b + h)
            .map(|e| e.1)
    }
    fn load_scores(&mut self, dir: &std::path::Path) {
        self.previous = Self::scores(dir).unwrap_or_default();
    }
    fn scores(dir: &std::path::Path) -> std::io::Result<Vec<CityScore>> {
        use std::io::Read;
        match fs::File::open(dir.join("scores.json")) {
            Ok(file) => {
                let rows: Vec<CityScore> = serde_json::from_reader(file.take(4096))?;
                if rows.len() > 12 {
                    return Err(std::io::Error::other("Unexpected score count"));
                }
                Ok(rows)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }
    fn store_score(&mut self, dir: &std::path::Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let mut rows = Self::scores(dir)?;
        let next = rows
            .iter()
            .map(|s| s.0)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let w = &self.city.world;
        let a = &w.ambitions;
        rows.push((
            next,
            a.prestige() + w.legacy.prestige() + w.objectives.fame(),
            self.city.day(),
            w.economy.residents.len(),
            a.prosperity,
            a.happiness,
        ));
        if rows.len() > 12 {
            rows.remove(0);
        }
        let tmp = dir.join("scores.pending");
        fs::write(&tmp, serde_json::to_vec(&rows)?)?;
        fs::rename(tmp, dir.join("scores.json"))?;
        self.previous = rows;
        Ok(())
    }
    fn act(&mut self, b: Button) {
        if let Button::Discovery(a) = b {
            return self.discovery_action(a);
        }
        if let Button::Pioneer(a) = b {
            return self.pioneer_action(a);
        }
        if matches!(
            b,
            Button::Load
                | Button::Tool(_)
                | Button::GoVenue(_)
                | Button::Undo
                | Button::Redo
                | Button::Tray(_)
                | Button::BuildTool(_)
        ) {
            self.inspector = Default::default();
        }

        if matches!(
            b,
            Button::Tool(_) | Button::Reset | Button::Load | Button::Locate(_)
        ) {
            self.atlas.rider = None;
        }
        if let Button::Atlas(op) = b {
            return self.atlas_action(op);
        }
        if let Button::WalkStop(n) = b {
            return self.walk_jump(n);
        }
        if let Button::Floors(mode) = b {
            return self.set_floor(mode);
        }
        if let Button::Tour(action) = b {
            return self.tour_action(action);
        }
        if let Button::People(action) = b {
            return self.people_action(action);
        }
        if b == Button::Eyes {
            if !self.close_view() {
                self.switch_view()
            }
            if !self.first_person() {
                self.switch_view()
            }
            return;
        }
        if b == Button::Observe {
            return self.switch_view();
        }
        if let Button::Follow(Focus::Person(id)) = b {
            self.pin_settler(id);
            if self.observation.selected == Some(id) && self.tray == 0 {
                if self.observing() {
                    self.finish_observing(true)
                } else {
                    self.start_observing(id)
                }
                return;
            }
        }
        if self.observing()
            && !matches!(
                b,
                Button::Play | Button::Speed | Button::Turn(_) | Button::Ignore | Button::Save
            )
        {
            self.finish_observing(true);
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::Tray(_)
                | Button::Locate(_)
                | Button::Journal(_)
                | Button::Reset
                | Button::Load
                | Button::Undo
                | Button::Redo
        ) {
            self.observation.selected = None;
        }
        if self.realm.is_some()
            && matches!(
                b,
                Button::Undo
                    | Button::Redo
                    | Button::Studio(_)
                    | Button::History(
                        history::Action::Review(_)
                            | history::Action::Jump(_)
                            | history::Action::Rewind
                            | history::Action::Wedding
                            | history::Action::Pin
                            | history::Action::Fork
                            | history::Action::Return
                    )
            )
        {
            self.message =
                "Connected maps use shared time. Restore all maps in World Atlas.".into();
            self.hud = true;
            return;
        }
        if !self.in_district {
            match b {
                Button::Elevate(n) => {
                    self.change_height(n);
                    return;
                }
                Button::Visit(n) => {
                    self.visit_site(n);
                    return;
                }
                _ => {}
            }
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::Tray(_)
                | Button::Level(_)
                | Button::Play
                | Button::BuildTool(_)
        ) {
            self.access.bells.select();
        }
        if matches!(
            b,
            Button::Level(_)
                | Button::Reset
                | Button::Load
                | Button::Tool(_)
                | Button::BuildTool(_)
        ) {
            self.release_focus();
        }
        self.stroke = None;
        self.naming = None;
        self.zone.naming = None;
        if let Button::Civic(a) = b {
            self.civic_action(a);
            return;
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::Level(_)
                | Button::Undo
                | Button::Redo
                | Button::Load
                | Button::Tray(_)
        ) {
            self.zone.pending = None;
        }
        if !matches!(
            b,
            Button::Ignore
                | Button::Play
                | Button::Speed
                | Button::Turn(_)
                | Button::Save
                | Button::Access(_)
        ) {
            self.facility = None
        }
        if let Button::Access(a) = b {
            self.access_action(a);
            return;
        }
        if self.studio.draft.is_some()
            && matches!(
                b,
                Button::Load
                    | Button::Save
                    | Button::History(
                        history::Action::Fork | history::Action::Return | history::Action::Pin
                    )
            )
        {
            self.message = "Test branch. Return to the draft in J before saving.".into();
            self.hud = true;
            return;
        }
        if let Button::District(cmd) = b {
            self.district_action(cmd);
            return;
        }
        if self.in_district
            && !matches!(
                b,
                Button::Play | Button::Speed | Button::Turn(_) | Button::Ignore
            )
        {
            self.district_key(b);
            return;
        }
        self.message.clear();
        self.hud = true;
        self.mark = true;
        if matches!(
            b,
            Button::Tool(_) | Button::Reset | Button::Undo | Button::Redo | Button::Load
        ) {
            self.follow = None;
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::BuildTool(_)
                | Button::Level(_)
                | Button::Breach(_)
                | Button::Lantern(_)
        ) {
            self.estate = None;
        }
        if matches!(
            b,
            Button::Tool(_) | Button::BuildTool(_) | Button::Estate(_)
        ) {
            self.breach = Default::default();
            self.lantern = Default::default();
            self.world = true;
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::BuildTool(_)
                | Button::Estate(_)
                | Button::Lantern(_)
                | Button::Breach(_)
                | Button::Load
                | Button::Undo
                | Button::Redo
        ) {
            self.history = Default::default();
        }
        if matches!(
            b,
            Button::Tool(_)
                | Button::BuildTool(_)
                | Button::Estate(_)
                | Button::Lantern(_)
                | Button::Breach(_)
                | Button::History(_)
                | Button::Load
        ) {
            self.studio.page = 0;
            self.studio.tool = None;
        }
        if matches!(b, Button::Tray(_) | Button::Tool(_)) {
            self.venue_focus = None;
        }
        if matches!(b, Button::Tray(_)) {
            self.history = Default::default();
            self.studio.page = 0;
            self.breach = Default::default();
            self.lantern = Default::default();
            self.follow = None;
        }
        match b {
            Button::Atlas(op) => self.atlas_action(op),
            Button::WalkStop(n) => self.walk_jump(n),
            Button::Floors(mode) => self.set_floor(mode),
            Button::RegionMap(op) => self.region_map_action(op),
            Button::Alert(action) => self.alert_action(action),
            Button::Facility(k) => {
                if self.tray == 5 {
                    self.tray = 7;
                    self.signatures = false;
                }
                self.estate = None;
                self.build = None;
                self.tool = Inspect;
                self.selected = None;
                self.facility = Some(k);
                self.message = format!(
                    "{}   {}x{}   {} crowns    {}",
                    k.label(),
                    k.size(),
                    k.size(),
                    self.city.service_price(k),
                    k.benefit()
                );
            }
            Button::Develop => {
                self.message = self.city.development_policy().into();
            }
            Button::SellDeed => {
                self.message = self.city.sell_home(self.selected).into();
            }
            Button::Residential(aid) => {
                self.message = self.city.housing_policy(aid).into();
            }
            Button::Lease(rate) => {
                self.message = self.city.lease_rate(self.selected, rate).into();
            }
            Button::Unit(level) => {
                if let Some(id) = self.selected {
                    self.layer = level;
                    self.flight.goal = height(level);
                    self.selected = Some(id % PLANE + level * PLANE);
                    self.refresh();
                } else {
                    self.message = "Inspect a home to choose an address.".into();
                }
            }
            action @ (Button::CloseWork | Button::CycleWork) => {
                self.menu.activity = if matches!(action, Button::CloseWork) {
                    2
                } else {
                    // Reopen directly after X, even once the camp is gone.
                    match self.menu.activity {
                        2 => 1,
                        1 => 0,
                        _ if work_panel::show_activity(self) => 2,
                        _ => 1,
                    }
                };
                self.work_folded = false;
                self.persist();
                self.hud = true;
            }
            Button::WorkOrder(id, paused, priority) => {
                if self.city.direct_works(id, paused, priority) {
                    self.message = if paused {
                        "Construction paused."
                    } else if priority {
                        "Priority requested for the next shift. Family shelter comes first."
                    } else {
                        "Normal construction scheduling resumes next shift."
                    }
                    .into();
                    self.refresh();
                }
            }
            Button::FoldWork => {
                self.work_folded = !self.work_folded;
                self.hud = true;
            }
            Button::FindSettlers => self.find_settlers(),
            Button::Locate(id) => {
                self.act(Button::Tool(Inspect));
                self.tray = 0;
                self.follow = None;
                self.selected = Some(id);
                self.focus_property(id, true);
                self.message = "Double-click a property to focus. Home returns to ground.".into();
            }
            Button::Buildings(a) => self.building_action(a),
            Button::InspectSite(a) => inspector::act(self, a),
            Button::BudgetPage(n) => {
                self.budget_page = n;
                self.pending_budget = None;
            }
            Button::HistoryMetric => {
                self.trends.metric = (self.trends.metric + 1) % trends::LABELS.len()
            }
            Button::HistoryDays(n) => self.history_days = n,
            Button::InspectGoal(n) => self.goal_index = n,
            Button::PinGoal => {
                self.pinned = if self.pinned == Some(self.goal_index) {
                    None
                } else {
                    Some(self.goal_index)
                }
            }
            Button::ContinueSchool => {}
            Button::LessonFold => self.lesson_fold = !self.lesson_fold,
            Button::ExploreBack => {}
            Button::PreviewBudget(a) => {
                self.pending_budget = Some(a);
            }
            Button::CancelBudget => {
                self.pending_budget = None;
            }
            Button::VenuePage(n) => {
                self.venue_page = n;
                self.tray = 44;
            }
            Button::GoVenue(id) => {
                self.venue_focus = Some(id);
                self.selected = Some(id);
                self.tray = 0;
                self.flight = Default::default();
                self.layer = floor(id);
                self.region = Default::default();
                self.tool = Inspect;
                self.follow = None;
                self.camera.target = point(id)
                    + self
                        .city
                        .sport_at(id)
                        .map_or(V::ZERO, |s| (V::X + V::Z) * f32::from(s.kind().size() - 1));
                self.zoom = 20.;
                self.message = "Neighborhood life   /   Council opens the venue directory".into();
                self.world = true;
            }
            Button::RouteDetail => {
                self.route_detail = !self.route_detail;
            }
            Button::Money(a) => {
                self.pending_budget = None;
                self.message = self
                    .city
                    .finance_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
                self.world = true;
            }
            Button::Goal(a) => {
                self.message = self
                    .city
                    .ambition(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
            }
            Button::GoalsPage(page) => {
                if page == 7 {
                    self.load_scores(&directory());
                }
                self.goals = page;
                self.tray = 8;
                self.tool = Inspect;
                self.build = None;
                self.estate = None
            }
            Button::Legacy(a) => {
                self.message = self
                    .city
                    .legacy_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
            }
            Button::Record => {
                self.message = if self.studio.draft.is_some() {
                    "Return to the draft first.".into()
                } else {
                    match self.store_score(&directory()) {
                        Ok(()) => "Score added to the local city records.".into(),
                        Err(e) => format!("Could not store score. {e}"),
                    }
                };
            }
            Button::Department(a) => {
                self.message = self
                    .city
                    .budget_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Scry => match self.city.scry_ruin() {
                Ok(id) => {
                    self.selected = Some(id);
                    self.focus_property(id, true);
                    self.message = format!(
                        "Vision at {}, {} / Scout now to confirm for 40 crowns",
                        id % SIDE + 1,
                        id / SIDE + 1
                    );
                }
                Err(e) => self.message = e,
            },
            Button::Casting => {
                self.message = self
                    .city
                    .mana_action()
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Festival => {
                self.message = self
                    .city
                    .rites_action()
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Alliance(a) => {
                self.message = self
                    .city
                    .alliance_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::March(a) => {
                self.message = self
                    .city
                    .frontier_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::FarmAid => {
                self.message = self
                    .city
                    .season_action()
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Respond(a) => {
                self.message = self
                    .city
                    .crisis_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Association(public) => {
                self.message = self.city.association_policy(public).into();
            }
            Button::Patron(i) => {
                self.message = self.city.endow(i).map(str::to_owned).unwrap_or_else(|e| e)
            }
            Button::Difficulty => self.message = self.city.change_difficulty().into(),
            Button::ProtestPolicy => self.message = self.city.protest_policy().into(),
            Button::Concessions => {
                self.message = self
                    .city
                    .politics_action()
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Desk(i) => {
                self.desk = i;
                self.nominee = 0;
            }
            Button::NextNominee => self.nominee = self.nominee.wrapping_add(1),
            Button::AllNominees => {
                self.selected = None;
                self.nominee = 0;
            }
            Button::Appoint(id) => {
                self.message = self.city.appoint(self.desk, id).unwrap_or_else(|e| e)
            }
            Button::BridgeAid => {
                self.message = self
                    .city
                    .cycle_action()
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e)
            }
            Button::Textile(b) => self.message = self.city.textile_policy(b).into(),
            Button::SetGate => {
                self.message = self
                    .selected
                    .ok_or_else(|| "Select a road first".to_string())
                    .and_then(|id| self.city.trade_action(id, TradeAction::Gate))
                    .map_or_else(|e| e, |_| "Copperdeep gate set".into())
            }
            Button::Council(a) => {
                self.message = self
                    .city
                    .society_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
            }
            Button::Bank(a) => {
                self.message = self
                    .city
                    .banking_action(a, self.selected)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
            }
            Button::Foreign(a) => {
                self.message = self
                    .city
                    .diplomacy_action(a)
                    .map(str::to_owned)
                    .unwrap_or_else(|e| e);
            }
            Button::Hours => {
                let e = &mut self.city.world.economy;
                e.short_shifts = !e.short_shifts;
                self.message =
                    "Shorter shifts open leisure earlier but reduce farm bonuses.".into();
            }
            Button::SleepPage(home, page) => {
                self.sleep_page = Some((home, page));
                self.hud = true;
            }
            Button::Journal(pid) => {
                let residents = &self.city.world.economy.residents;
                if let Some(person) = residents.get(&pid) {
                    self.resident_index = residents
                        .iter()
                        .filter(|(_, r)| r.home == person.home)
                        .position(|(&id, _)| id == pid)
                        .unwrap_or_default();
                    self.selected = Some(person.home);
                    self.tray = 12;
                    self.tool = Inspect;
                    self.follow = None;
                    self.build = None;
                    self.estate = None;
                } else {
                    self.message = "Resident has left town".into();
                }
            }
            Button::Directory(n) | Button::Family(n) => {
                self.tray = if matches!(b, Button::Family(_)) {
                    46
                } else {
                    45
                };
                self.directory_page = n;
            }
            Button::NextResident => {
                self.follow = None;
                self.resident_index = self.resident_index.wrapping_add(1);
            }
            Button::River(setting) => self.message = self.city.river_gate(setting).into(),
            Button::Circuit => self.message = self.city.circuit_order().into(),
            Button::Tray(i) => {
                self.budget_page = 0;
                self.pending_budget = None;
                self.route_detail = false;
                if i == 7 {
                    self.signatures = false;
                }
                if i == 8 {
                    self.load_scores(&directory());
                }
                self.tray = if self.tray == i { 0 } else { i };
                if self.tray == 6 {
                    self.survey_credit();
                }
                if !matches!(i, 6 | 9 | 10 | 12 | 13 | 14 | 16..=36 | 39..=42 | 201..=206) {
                    self.selected = None;
                }
                self.tool = Inspect;
                self.build = None;
                self.estate = None;
            }
            Button::Access(_) => unreachable!(),
            Button::Studio(cmd) => self.studio_action(cmd),
            Button::History(a) => self.history_action(a),
            Button::Breach(cmd) => {
                self.lantern = Default::default();
                self.breach_command(cmd)
            }
            Button::Lantern(cmd) => {
                self.breach = Default::default();
                self.lantern_command(cmd)
            }
            Button::Civic(_) | Button::District(_) => unreachable!(),
            Button::Tour(_) | Button::People(_) | Button::Observe | Button::Eyes => unreachable!(),
            Button::Follow(f) => {
                self.actors = true;
                self.follow = if self.follow == Some(f) {
                    None
                } else {
                    Some(f)
                };
            }
            Button::Region(i) => self.region_action(i),
            Button::RoadShape(i) => {
                if !self.tool.road() {
                    self.act(Button::Tool(Road));
                }
                self.path.mode = i;
                self.hud = true;
                self.mark = true;
            }
            Button::Visit(_) | Button::Elevate(_) => {}
            Button::Level(level) => {
                self.layer = level;
                self.zone.brush.habitat = 0;
                self.release_focus();
                self.flight.goal = height(level);
                self.selected = None;
                self.refresh();
            }
            Button::BuildTool(tool) => {
                self.build = Some(tool);
                self.follow = None;
                self.selected = None;
                self.tool = Inspect;
            }
            Button::NameTree(id) => {
                self.paused = true;
                self.naming = Some((id, String::new()));
                self.message = "Type a name and press Enter. Esc cancels.".into();
            }
            Button::Organic => {
                self.message = self.city.toggle_growth().into();
                self.build = None;
                self.tool = Inspect;
            }
            Button::Zone(action) => self.zone_action(action),
            Button::Policy => {
                self.city.cycle_policy(self.layer);
                self.message = format!(
                    "{} policy applies to future homes on this level.",
                    self.city.policy(self.layer)
                );
            }
            Button::Estate(kind) => {
                self.tray = 3;
                if self.layer != 0 {
                    self.layer = 0;
                    self.refresh();
                }
                self.change_height(0);
                self.estate = Some(kind);
                self.build = None;
                self.tool = Inspect;
                self.selected = None;
                self.follow = None;
            }
            Button::Tool(k) => {
                self.zone.brush.extraction = false;
                self.tray = match k {
                    Road | Stone => 1,
                    Homes | Commerce | Industry | Farms => 2,
                    Clinic | School => 3,
                    Inspect | Erase => 0,
                };
                self.build = None;
                self.tool = k;
                self.selected = None
            }
            Button::Play => {
                if self.cancel_wait() {
                    return;
                }
                self.paused = !self.paused;
                log_event(format_args!("paused={}", self.paused));
            }
            Button::Speed => {
                self.cancel_wait();
                self.speed = match self.speed {
                    1 => 4,
                    4 => 12,
                    _ => 1,
                };
                self.paused = false;
                log_event(format_args!("speed={}", self.speed));
            }
            Button::Reset => {
                self.region = Default::default();
                self.flight = Default::default();
                self.camera = home();
                self.zoom = self.camera.radius;
                self.selected = None;
            }
            Button::Turn(d) => self.camera.yaw += d as f32 * std::f32::consts::FRAC_PI_4,
            Button::Undo | Button::Redo => {
                let redo = b == Button::Redo;
                let applied = self.city.undo(redo);
                if applied {
                    self.trends.rows.clear();
                }
                log_event(format_args!(
                    "redo={redo} applied={applied} tick={}",
                    self.city.world.ticks
                ));
                if applied {
                    self.clock = 0.;
                    self.paused = true;
                    self.world = true;
                    self.vegetation = true;
                    self.actors = true;
                    self.selected = None;
                    self.message = if redo {
                        "Plan restored   /   Paused"
                    } else {
                        "World and time rewound   /   Paused"
                    }
                    .into()
                } else {
                    self.message = "No more edits in this direction".into()
                }
            }
            Button::Menu => self.open_menu(),
            Button::Save => self.slots(true),
            Button::Load => self.slots(false),
            Button::Chapters => self.open_chapters(),
            Button::CameraNext
            | Button::CivicAnswer(_)
            | Button::Journey(_)
            | Button::Discovery(_)
            | Button::Pioneer(_)
            | Button::NextGuide
            | Button::FreeGuide
            | Button::Mentor(_)
            | Button::Ignore
            | Button::Graduate
            | Button::LeaveLesson => {}
        }
        self.hover = self.hit();
        self.actors = true;
    }
    pub(crate) fn log_snapshot(&self) {
        crate::diagnostics::snapshot(&self.city, self.paused, self.speed, true);
        log_event(format_args!(
            "treasury_v1 {}",
            self.trends.report(&self.city)
        ));
    }
    fn commit(&mut self, a: Id, b: Id) {
        if self.access.help || self.access.immersive {
            return;
        }
        if let Some(kind) = self.facility {
            self.hud = true;
            let outcome = self.city.place_service_with(a, kind, self.civic);
            log_event(format_args!(
                "service={kind:?} tile={a} success={}",
                outcome.is_ok()
            ));
            match outcome {
                Ok(()) => {
                    self.facility = None;
                    self.tray = 0;
                    self.selected = Some(a);
                    self.refresh();
                    self.message = "Site reserved. Connect a road to begin work.".into();
                }
                Err(e) => self.message = e,
            }
            return;
        }
        if self.studio.page != 0 {
            self.studio_commit(a, b);
            return;
        }
        if self.in_district {
            self.district_action(district::Command::Select(b));
            return;
        }
        self.follow = None;
        self.message.clear();
        self.naming = None;
        self.zone.pending = None;
        self.zone.naming = None;
        if self.history.page != 0 {
            self.selected = Some(b);
            self.hud = true;
            return;
        }
        if self.breach.tab.is_some() {
            self.breach_commit(a, b);
            return;
        }
        if self.lantern.tab.is_some() {
            self.lantern_commit(a, b);
            return;
        }
        if let Some(kind) = self.estate {
            let outcome = self.city.place_estate_with(a, kind, self.civic);
            log_event(format_args!(
                "estate={kind:?} tile={a} success={}",
                outcome.is_ok()
            ));
            match outcome {
                Ok(()) => {
                    self.refresh();
                    self.selected = Some(a);
                }
                Err(err) => self.message = err,
            }
        } else if let Some(tool) = self.build {
            let outcome = self.city.build_layer(a, b, tool);
            log_event(format_args!(
                "layer={tool:?} tiles={a}..{b} success={}",
                outcome.is_ok()
            ));
            match outcome {
                Ok(_) => {
                    self.access.bells.place(false);
                    self.refresh();
                    self.selected = Some(a);
                }
                Err(message) => self.message = message,
            }
        } else if self.tool == Inspect {
            log_event(format_args!("inspect tile={b}"));
            self.inspector = Default::default();
            self.venue_focus = None;
            self.resident_index = 0;
            self.selected = Some(self.city.root(b))
        } else {
            let zoning = matches!(self.tool, Homes | Farms | Industry | Commerce);
            let n = if self.shaped() {
                let path = self.knots(b);
                self.path.clear();
                match self.city.lay_road(&path, self.tool) {
                    Ok(n) => n,
                    Err(reason) => {
                        log_event(format_args!("road rejected tiles={a}..{b}"));
                        self.message = reason;
                        self.hud = true;
                        self.mark = true;
                        return;
                    }
                }
            } else if zoning {
                self.city.edit_zone(a, b, self.tool, self.zone.brush)
            } else if self.tool.special() {
                self.city.place_civic(a, self.tool, self.civic)
            } else {
                self.city.edit(a, b, self.tool)
            };
            log_event(format_args!(
                "tick={} tool={} tiles={a}..{b} changed={n} crowns={}",
                self.city.world.ticks,
                self.tool.label(),
                self.city.world.finance.available()
            ));
            if n > 0 && self.tool == Erase {
                self.selected = None;
            }
            if n > 0 {
                self.access
                    .bells
                    .place(matches!(self.tool, Homes | Commerce | Industry | Farms));
                self.world = true;
                self.vegetation = true;
                self.actors = true;
                self.message.clear();
                if zoning && self.layer == 0 && self.zone.brush.habitat >= 2 {
                    self.message = format!(
                        "Zoned {n} tiles on {}. Move the camera to inspect.",
                        if self.zone.brush.habitat == 2 {
                            "Mine"
                        } else {
                            "Canopy"
                        }
                    );
                    self.refresh();
                }
                if self.tool.special() && self.city.door(a).is_none() {
                    self.selected = Some(a);
                    self.message = if panel::waiting_for_road(&self.city, a) {
                        "Site reserved. Waiting for the road at the gold gate.".into()
                    } else {
                        "Site reserved. Add a road at the gold gate to start construction.".into()
                    };
                }
            } else if self.city.world.finance.available() < self.city.build_cost(a, b, self.tool) {
                self.message = "Insufficient crowns. Open Treasury for funding options.".into()
            } else if self.layer != 0 && !self.city.ready(a) {
                self.message = if self.layer == 1 {
                    "Dig a floor before painting. Stairs are optional."
                } else {
                    "Start with stairs, then extend the ground before painting."
                }
                .into()
            } else if zoning && self.layer == 0 && self.zone.brush.habitat >= 2 {
                self.message =
                    "Choose clear land along a road for the new landing and plots.".into()
            } else if self.tool.special() {
                self.message =
                    "Choose unbuilt land with room for the site and gate. Keep roads clear.".into()
            } else {
                self.message =
                    "No change. Erase existing buildings or roads before replacing them.".into()
            }
        }
        self.mark = true;
        self.hud = true;
    }
    // Both the lesson and free play preview the same stroke and commit on release.
    fn left_button(&mut self, down: bool) {
        self.mark = true;
        self.hud = true;
        if down {
            self.stroke = None;
            if let Some(b) = self.button() {
                if self.guided() {
                    self.lesson_action(b);
                } else {
                    self.act(b);
                }
            } else {
                if self.close_view() {
                    return;
                }
                if self.view_step().is_some() {
                    self.cottage_focus(false);
                    return;
                }
                if self.tool == Inspect
                    && self.build.is_none()
                    && self.estate.is_none()
                    && self.facility.is_none()
                    && self.tray == 0
                    && !self.guided()
                    && !self.in_district
                    && ribbon::standard(self)
                {
                    if let Some(person) = self.pick_walker() {
                        self.select_walker(person);
                        return;
                    }
                    self.finish_observing(false);
                    self.observation.selected = None;
                    if let Some(id) = self
                        .landmark()
                        .or_else(|| self.facade())
                        .or_else(|| self.hit().map(|i| self.city.surface_owner(i).unwrap_or(i)))
                    {
                        self.inspect_click(id);
                    }
                    return;
                }
                self.stroke = self.hit().filter(|&id| self.lesson_allows(id));
                if self.stroke.is_none() {
                    self.missed_lesson_start();
                }
                self.road_start();
            }
        } else if let (Some(a), Some(b)) = (self.stroke.take(), self.hit()) {
            if self.guided() {
                self.finish_lesson_stroke(a, b);
            } else if self.control
                && self.layer == 0
                && self.build.is_none()
                && self.estate.is_none()
                && self.facility.is_none()
                && matches!(
                    self.tool,
                    Road | Stone | Homes | Farms | Industry | Commerce
                )
            {
                self.sketch(a, b);
            } else {
                self.commit(a, b);
            }
        }
    }
    pub fn event(&mut self, event: &WindowEvent) {
        if self.menu.example_return.is_some() {
            match event {
                WindowEvent::CloseRequested => self.return_from_example(),
                WindowEvent::KeyboardInput { event: key, .. }
                    if key.state.is_pressed()
                        && !key.repeat
                        && key.physical_key == PhysicalKey::Code(KeyCode::Escape) =>
                {
                    return self.return_from_example()
                }
                _ => {}
            }
        }
        if !matches!(event, WindowEvent::CursorMoved { .. }) {
            self.flush_pick();
        }
        if let WindowEvent::KeyboardInput { event: key, .. } = event {
            if !key.state.is_pressed() {
                if let PhysicalKey::Code(k) = key.physical_key {
                    self.fly_key(k, false);
                }
            }
        }
        if self.map_event(event) {
            return;
        }
        if self.home_event(event) {
            self.flight.held = [false; 6];
            return;
        }
        if self.building_input(event) {
            return;
        }
        use KeyCode::*;
        if let WindowEvent::KeyboardInput { event: key, .. } = event {
            if key.state.is_pressed() && !key.repeat {
                if let PhysicalKey::Code(k) = key.physical_key {
                    if self.atlas_typing(k, key.text.as_deref()) {
                        return;
                    }
                }
                // Windows can send Home as a logical navigation key with a keypad scan code.
                if key.logical_key == winit::keyboard::Key::Named(winit::keyboard::NamedKey::Home)
                    && !self.in_district
                    && self.naming.is_none()
                    && self.zone.naming.is_none()
                    && !self.access.help
                    && self.ride.is_none()
                {
                    if self.guided() {
                        self.lesson_action(Button::Elevate(0));
                    } else {
                        self.act(Button::Elevate(0));
                    }
                    return;
                }
                match key.physical_key {
                    PhysicalKey::Code(F11) => self.access.bells.cycle(),
                    PhysicalKey::Code(F12) if self.guided() => self.access.bells.voice_off ^= true,
                    PhysicalKey::Code(KeyCode::Backquote) if self.guided() => {
                        self.access.still ^= true
                    }
                    _ => return self.play_event(event),
                }
                self.hud = true;
                return;
            }
        }
        self.play_event(event)
    }
    fn play_event(&mut self, event: &WindowEvent) {
        use Button::*;
        use KeyCode::*;
        if self.lesson.is_some() && self.lesson_event(event) {
            return;
        }
        if self.ride_event(event) {
            return;
        }
        match event {
            WindowEvent::DroppedFile(path) => self.offer_package(path),
            WindowEvent::Focused(false) => {
                self.flight.held = [false; 6];
                self.paused = true;
                self.stroke = None;
                self.orbit = false;
                self.pan = false;
                self.hud = true;
                self.mark = true;
                self.control = false;
                self.shift = false
            }
            WindowEvent::ModifiersChanged(m) => {
                self.control = m.state().control_key();
                self.shift = m.state().shift_key()
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if self.tray == 45
                        && ribbon::standard(self)
                        && !self.guided()
                        && !self.in_district
                    {
                        match k {
                            Escape => {
                                self.search_name.clear();
                                self.tray = 12;
                            }
                            Backspace => {
                                self.search_name.pop();
                            }
                            _ => {
                                if let Some(t) = event.text.as_ref() {
                                    for ch in
                                        t.chars().filter(|c| c.is_ascii_alphabetic() || *c == ' ')
                                    {
                                        if self.search_name.len() < 28 {
                                            self.search_name.push(ch);
                                        }
                                    }
                                }
                            }
                        }
                        self.directory_page = 0;
                        self.hud = true;
                        return;
                    }
                    if self.zone_name_key(k, event.text.as_deref()) {
                        return;
                    }
                    if self.ledger_key(k, event.text.as_deref()) {
                        return;
                    }
                    if let Some((id, name)) = &mut self.naming {
                        self.hud = true;
                        match k {
                            Escape => {
                                self.naming = None;
                                self.message.clear();
                            }
                            Enter => {
                                if self.city.rename_tree(*id, name) {
                                    self.naming = None;
                                    self.message = "Tree named".into();
                                }
                            }
                            _ => {
                                if k == Backspace {
                                    name.pop();
                                } else if let Some(text) = event.text.as_deref() {
                                    for c in text.chars() {
                                        if (c.is_ascii_alphanumeric() || " -'".contains(c))
                                            && name.len() < 18
                                        {
                                            name.push(c);
                                        }
                                    }
                                }
                                self.message =
                                    format!("Tree name   {name}_    Enter to keep   Esc to cancel");
                            }
                        }
                        return;
                    }
                    if self.in_district && self.tree_key(k, event.text.as_deref()) {
                        return;
                    }
                    if self.tour.active() && k == KeyN {
                        self.tour_action(cinema::Action::Next);
                        return;
                    }
                    if k == F4
                        && self.observation.selected.is_some()
                        && !self.in_district
                        && !self.access.help
                    {
                        self.switch_view();
                        return;
                    }
                    if k == Escape && self.atlas.rider.take().is_some() {
                        self.hud = true;
                        return;
                    }
                    if k == Backquote && !self.guided() && !self.observing() && !self.in_district {
                        self.atlas_action(atlas::Op::Toggle);
                        return;
                    }
                    if self.floor_key(k) || self.toggle_camera_option(k) {
                        return;
                    }
                    if self.close_view()
                        && !matches!(
                            k,
                            Escape | Space | KeyT | Equal | Minus | NumpadAdd | NumpadSubtract
                        )
                    {
                        return;
                    }
                    if k == Escape && self.observing() && !self.access.help {
                        self.finish_observing(true);
                        return;
                    }
                    if self.access_key(k) {
                        return;
                    }
                    let k = if self.control || self.in_district {
                        k
                    } else {
                        let Some(mapped) = self.menu.translate(k) else {
                            return;
                        };
                        mapped
                    };
                    if !self.control && !self.in_district && self.fly_key(k, true) {
                        return;
                    }
                    if matches!(k, Equal | NumpadAdd | Minus | NumpadSubtract) && !self.control {
                        self.zoom_by(if matches!(k, Equal | NumpadAdd) {
                            1.
                        } else {
                            -1.
                        });
                        return;
                    }
                    if self.control && !self.guided() && !self.in_district && self.wait_key(k) {
                        return;
                    }
                    let b = match k {
                        F4 if self.in_district => District(district::Command::Switch),
                        KeyR if self.in_district => Reset,
                        KeyB => Tray(6),
                        Home => Elevate(0),
                        KeyO => Tray(8),
                        KeyJ => Studio(studio::Command::Toggle),
                        F6 => Elevate(0),
                        F7 => Visit(1),
                        F8 => Visit(2),
                        KeyZ if self.control && self.shift => Redo,
                        KeyZ if self.control => Button::Undo,
                        KeyU | KeyM | KeyZ | KeyY
                            if !self.control
                                && !self.in_district
                                && ribbon::standard(self)
                                && self.stroke.is_none() =>
                        {
                            let (focus, label, missing) = match k {
                                KeyU => (
                                    view::resident_view(self),
                                    "Street view",
                                    "No residents in view. Try a busy street in daylight.",
                                ),
                                KeyM => (
                                    view::mill_view(self),
                                    "Windmill",
                                    "Grow broad farm plots to find a windmill on this level.",
                                ),
                                KeyY => (
                                    view::pasture_view(self),
                                    "Pasture",
                                    "Grow a surface farm at least 3 by 3 to visit a pasture.",
                                ),
                                _ => (
                                    view::market_view(self),
                                    "Market square",
                                    "Market square needs two connected commercial sites of at least 2x2.",
                                ),
                            };
                            if let Some(cam) = focus {
                                self.act(Tool(Inspect));
                                self.change_height(0);
                                self.camera = cam;
                                self.zoom = cam.radius;
                                self.follow = None;
                                self.selected = None;
                                self.hover = None;
                                self.message = format!(
                                    "{label}    Wheel to zoom    V hides controls    G resets"
                                );
                                self.refresh();
                            } else {
                                self.message = missing.into();
                                self.hud = true;
                            }
                            return;
                        }
                        KeyY if self.control => Redo,
                        Digit1 => Tool(Road),
                        Digit2 => Tool(Stone),
                        Digit3 => Tool(Homes),
                        Digit4 => Tool(Commerce),
                        Digit5 => Tool(Industry),
                        Digit6 => Tool(Farms),
                        Digit7 => Tool(Clinic),
                        Digit8 => Tool(School),
                        Digit9 => Estate(CastleKind::Keep),
                        Digit0 => Estate(CastleKind::Refuge),
                        KeyK => Estate(CastleKind::Citadel),
                        KeyX => Tool(Erase),
                        KeyP => Tray(9),
                        KeyI => Tool(Inspect),
                        KeyH => History(history::Action::Toggle),
                        KeyC => Breach(breach::Command::Toggle),
                        KeyL if self.control => Load,
                        KeyL => Lantern(lantern::Command::Toggle),
                        KeyQ => Turn(-1),
                        KeyE => Turn(1),
                        KeyG | KeyR if k == KeyG || self.control => Reset,
                        Space => Play,
                        KeyN if self.layer == 0
                            && !self.in_district
                            && ribbon::standard(self)
                            && self.stroke.is_none() =>
                        {
                            self.mount();
                            return;
                        }
                        KeyT => Speed,
                        F5 => Save,
                        Insert => Load,
                        Escape => {
                            self.release_focus();
                            self.zoom = self.zoom.max(15.);
                            Tool(Inspect)
                        }
                        _ => return,
                    };
                    self.act(b)
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.hud |=
                    self.access.large || self.selected.is_some() || matches!(self.tray, 3 | 7);
                self.hud |= self.observation.hover.is_some();
                // Hover-sensitive trays have already requested their next HUD build.
                let (x, y) = self.cursor;
                let sc = self.scale();
                self.cursor = (
                    640. + (position.x as f32 - self.size.0 as f32 / 2.) / sc,
                    360. + (position.y as f32 - self.size.1 as f32 / 2.) / sc,
                );

                self.hud |= finder::over((x, y)) != finder::over(self.cursor);
                let (dx, dy) = (x - self.cursor.0, y - self.cursor.1);
                self.drag_view(dx, dy);
                self.pick_pending = true;
                if self.stroke.is_some() || !(self.pan || self.orbit) {
                    self.flush_pick();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let n = match delta {
                    MouseScrollDelta::LineDelta(_, n) => *n,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.,
                };
                self.zoom_by(n * self.sensitivity(true));
            }
            WindowEvent::MouseInput { button, state, .. } => {
                let down = state.is_pressed();
                match button {
                    MouseButton::Middle if self.close_view() => {
                        if down {
                            self.recenter_chase()
                        }
                    }
                    MouseButton::Right | MouseButton::Middle => {
                        if down {
                            self.flight.destination = None;
                            self.flight.anchor = None;
                            self.stroke = None;
                            self.hud = true;
                            self.mark = true;
                            self.orbit =
                                self.close_view() || *button == MouseButton::Middle || self.shift;
                            self.pan = !self.orbit;
                            if self.pan {
                                if self.in_district {
                                    self.district.as_mut().unwrap().follow = 0;
                                }
                                self.follow = None;
                                self.hud = true;
                            }
                        } else {
                            self.pan = false;
                            self.orbit = false
                        }
                    }
                    MouseButton::Left => self.left_button(down),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn drag_view(&mut self, dx: f32, dy: f32) {
        if self.close_view() {
            if self.orbit {
                self.turn_chase(dx, dy)
            }
            return;
        }
        let before = self.camera.target;
        if self.pan {
            self.center_tree = false;
            let (s, c) = self.camera.yaw.sin_cos();
            let z = dy / self.camera.pitch.sin().max(0.26);
            let f = self.camera.radius * 0.00114;
            self.camera.target.x = (self.camera.target.x + (dx * c + z * s) * f).clamp(-228., 228.);
            self.camera.target.z =
                (self.camera.target.z + (-dx * s + z * c) * f).clamp(-158., SIDE as f32);
        }
        if self.orbit {
            self.camera.yaw += dx * 0.007 * self.sensitivity(false);
            self.camera.pitch =
                (self.camera.pitch - dy * 0.005 * self.sensitivity(false)).clamp(0.10, 1.52);
            // Raise the aim to eye level for shallow street views, while picking
            // still traces the actual ray to the fixed road plane.
            if !self.in_district {
                self.camera.target.y =
                    0.55 + 0.58 * ((0.31 - self.camera.pitch) / 0.2).clamp(0., 1.);
            }
        }
        if self.pan || self.orbit {
            if self.guided() {
                self.view_moved(before, dx);
            }
            self.hud |= self.zone.overlay && self.zone_active();
            self.actors = true;
        }
    }
    fn narration_line(&self) -> Option<usize> {
        if self.arriving() && !self.menu_open() {
            return Some(tutorial::ARRIVAL_VOICE);
        }
        if self.settler_voice_visible()
            && self.guide_read.is_some()
            && !self.menu_open()
            && self
                .city
                .world
                .pioneers
                .is_some_and(|p| Some(p.chapter) == self.guide_read && !p.hidden && !p.folded)
        {
            return Some(bells::READ);
        }
        self.lesson
            .filter(|_| !self.menu_open())
            .map(|i| self.lesson_line(i))
    }
    pub fn live_audio(&mut self, active: bool) {
        if active {
            self.prepare_settler_voice();
        }
        let line = self.narration_line();
        self.access
            .bells
            .weather(matches!(self.city.weather(), "Heavy rain" | "Storm"));
        self.access.bells.update(
            active,
            self.reading_floor(),
            self.climb > 0.45 || self.elevation() > 5.,
            self.city.total.people > 0,
            line,
        );
    }
    pub(crate) fn frame_scene(&self, size: [u32; 2], focused: bool) -> crate::telemetry::Scene {
        crate::telemetry::Scene {
            people: self.city.total.people as usize,
            speed: if self.running() { self.speed } else { 0 },
            size,
            focused,
            menu: self.menu_open(),
        }
    }
    pub fn tick(&mut self, dt: f32) {
        self.poll_city_visit(false);
        self.preferences_tick(dt);
        if self.menu_open() {
            self.title_tick(dt);
        }
        if self.regional_selection.is_some() {
            return;
        }
        if self.menu_open() {
            return;
        }
        if self.guided() && !self.access.still {
            self.pulse = (self.pulse + dt * 0.93).fract();
            self.hud = true;
        }
        self.tick_finder(dt);
        self.advisor_tick(dt);
        self.discovery_tick();
        self.track_region();
        let flying = !self.in_district && self.fly(dt);
        if self.in_district || self.guided() || self.follow.is_some() {
            self.treetop = None;
            self.climb = 0.;
        }
        self.treetop = self
            .treetop
            .filter(|id| self.city.world.strata.terrain.contains(id));
        let goal = self
            .treetop
            .map_or(0., |_| ((23. - self.zoom) / 10.).clamp(0., 1.));
        let blend = 1. - (-10. * dt).exp();
        let mut moving = flying || (self.climb - goal).abs() > 0.001;
        self.climb += (goal - self.climb) * blend;
        if let Some(id) = self.treetop.filter(|_| self.center_tree && !self.pan) {
            let d = (point(id) - self.camera.target) * V::new(1., 0., 1.);
            moving |= d.length_squared() > 0.0001;
            self.camera.target += d * blend;
        }
        if moving || (self.camera.radius - self.zoom).abs() > 0.005 {
            self.actors = true;
            let old = self.camera.radius;
            let rate = if self.settlement() && self.lesson == Some(29) && !self.access.still {
                1.45
            } else {
                18.
            };
            self.camera.radius += (self.zoom - self.camera.radius) * (1. - (-rate * dt).exp());
            self.zoom_anchor(old);
            self.hover = self.hit();
            self.mark = true
        }
        if self.in_district {
            self.tick_district(dt);
            return;
        }
        self.hud |= self.access.bells.elapse(dt);
        self.ride_tick(dt);
        self.studio_tick();
        self.history_tick();
        self.measure_time(dt);
        if self.running() {
            self.clock += dt * self.speed as f32;
            while self.clock >= 1. {
                self.clock -= 1.;
                // Keep the incoming edge for rendered walkers only. The simulation
                // owns the next edge and never needs to predict a second hop.
                self.approach.clear();
                for w in self.observation.walkers.get_mut().iter() {
                    if let Some(r) = self.city.world.economy.residents.get(&w.id) {
                        self.approach.insert(w.id, (r.at, r.next));
                    }
                }
                self.checkout = self
                    .observation
                    .selected
                    .filter(|_| self.observing())
                    .and_then(|id| {
                        let r = self.city.world.economy.residents.get(&id)?;
                        let t = r.target?;
                        (r.shopping
                            && r.basket == 0
                            && t != r.home
                            && self.city.door(t) == Some(r.next))
                        .then_some((t, id))
                    });
                let before = self.city.world.legacy.wonder_count();
                let day = self.city.day();
                let homes = self.city.total.households;
                let businesses = self.city.total.open;
                let sound_before = bells::State::from(&self.city);
                let trees = self.city.world.strata.trees.len();
                let changed = if let Some(r) = self.realm.as_mut() {
                    r.step(&mut self.city)
                } else {
                    self.city.step()
                };
                self.vegetation |= trees != self.city.world.strata.trees.len();
                if self.city.day() != day {
                    self.trends.record(&self.city);
                }
                self.access.bells.compare(sound_before, &self.city);
                let now = &self.city.total;
                let notice = if now.households > homes {
                    Some("Family moved in")
                } else if now.open[0] > businesses[0] {
                    Some("Farm built")
                } else if now.open[1] > businesses[1] {
                    Some("Shop built")
                } else {
                    None
                };
                if let Some(note) = notice {
                    self.work_notice = Some((self.city.world.ticks + 20, note));
                }
                if self.city.world.ticks.is_multiple_of(60) {
                    crate::diagnostics::snapshot(&self.city, self.paused, self.speed, false);
                }
                if self.city.day() != day
                    && !self.guided()
                    && (self.message.is_empty()
                        || self.message.starts_with("Estate news")
                        || self.message.starts_with("Business news"))
                {
                    if let Some(note) = self
                        .city
                        .estate_notice()
                        .or_else(|| self.city.business_notice())
                    {
                        self.message = note;
                    }
                }
                if self.city.day() != day
                    && !self.guided()
                    && (self.message.is_empty() || self.message.starts_with("Treasury /"))
                {
                    self.message = self.trends.milestone().unwrap_or_default();
                }
                self.favorite_updates();
                self.world |= self.city.day() != day;
                self.world |= before != self.city.world.legacy.wonder_count();
                self.world |=
                    changed || self.city.lantern().is_some() || self.city.party_at().is_some();
                self.mark |= self.estate.is_some()
                    || self.lantern.tab.is_some()
                    || self.breach.tab.is_some();
                self.vegetation |= changed && !self.city.world.strata.terrain.is_empty();
                self.hud = true;
                self.timing.ticks += 1;
                self.measure_milestones();
                self.check_wait();
                self.lesson_tick();
                if self.paused {
                    break;
                }
            }
            self.actors = true;
        }
        if self.ride_camera() {
            return;
        }
        if self.observing() {
            if self.tour.active() {
                self.direct_tour(dt);
            }
            if self.observing() {
                self.track_walker(dt);
            }
            return;
        }
        if let Some(f) = self.follow {
            let e = &self.city.world.economy;
            let pair = match f {
                Focus::Patrol(root) => self
                    .city
                    .watch_worker(root)
                    .and_then(|id| e.residents.get(&id))
                    .map(|r| (r.at, r.next)),
                Focus::Party => self.city.party_at().map(|i| (i, i)),
                Focus::Person(id) => e.residents.get(&id).map(|r| (r.at, r.next)).or_else(|| {
                    self.city
                        .world
                        .camp
                        .as_ref()
                        .filter(|c| c.people.contains_key(&id))
                        .map(|c| (c.site, c.site))
                }),
                Focus::Freight(id) => e.deliveries.get(&id).map(|r| (r.at, r.next)),
            };
            if let Some((a, b)) = pair.filter(|&(a, b)| a < SIZE && b < SIZE) {
                self.flight.destination = None;
                self.flight.anchor = None;
                let p = view::travel(self, a, b, self.clock, matches!(f, Focus::Freight(_)));
                let y = height(floor(a)) + (height(floor(b)) - height(floor(a))) * self.clock;
                self.flight.goal = y;
                self.camera.target = V::new(p.x, 0.55, p.z);
                if let Focus::Person(who) = f {
                    if let Some((pos, level)) = view::expedition_position(self, who) {
                        if level == 1 && self.flight.y > -0.1 {
                            self.camera.pitch = self.camera.pitch.max(1.18);
                        }
                        self.flight.goal = height(level);
                        let terrain = if level == 0 {
                            self.relief.rise(pos)
                        } else {
                            0.
                        };
                        self.camera.target = pos + V::Y * (0.35 - terrain);
                    } else if let Some(&(site, slot)) = self.city.active_players().get(&who) {
                        if let Some((feet, _)) =
                            self.audience.borrow().player(site, self.time(), slot)
                        {
                            self.camera.target = feet + V::Y * 0.35;
                        }
                    }
                }
                if floor(a) != floor(b) {
                    self.flight.y = y;
                    self.camera.target.y =
                        p.y - y - self.relief.rise(p) * (1. - y.abs() / 3.7).clamp(0., 1.);
                }
                self.hover = self.hit();
                self.mark = true;
            } else {
                self.follow = None;
                self.hud = true;
            }
        }
    }
    pub fn render(&mut self, g: &mut Gpu, w: u32, h: u32) {
        self.region_refresh();
        if self.size != (w, h) {
            self.size = (w, h);
            self.actors = true;
            self.hud = true
        }
        g.vale = true;
        g.weather(if self.visit.is_some_and(|v| v.progress > 0.60) {
            "Clear"
        } else {
            self.city.weather()
        });
        g.vale_level = 0;
        g.altitude = (!self.in_district).then_some(self.elevation());
        g.cutaway = view::interior_key(self).is_some();
        g.grayscale = self.access.gray;
        if self.in_district {
            self.render_district(g);
            if self.menu_open() {
                g.overlay(&self.home_draw());
            }
            return;
        }
        if self.vegetation || self.base {
            let new = view::Relief::bake(self);
            if new != self.relief {
                self.relief = new;
                self.base = true;
                self.mark = true;
            }
        }
        if self.base {
            g.board(&view::world_land(self));
            g.layer(4, &Mesh::default());
            self.base = false
        }
        if self.vegetation {
            g.layer(1, &view::world_groves(self));
            self.vegetation = false;
        }
        let hidden = view::world_occluders(self);
        let center = (self.city.world.plots.len() > 600 || self.visual_detail[4] < 2).then(|| {
            let v = self.camera.target;
            V::new((v.x / 8.).round() * 8., 0., (v.z / 8.).round() * 8.)
        });
        self.sync_floors();
        let interior = view::interior_key(self);
        if self.world
            || self.hidden != hidden
            || self.detail_center != center
            || self.flight.interior != interior
        {
            if self.flight.interior != interior {
                self.hud = true;
                self.actors = true;
            }
            self.flight.interior = interior;
            self.detail_center = center;
            self.hidden = hidden;
            g.layer(0, &view::world_buildings(self));
            self.world = false;
            self.mark = true;
        }
        self.hud |= (self.zone.overlay && self.zone_active() || self.inspector.labels)
            && (self.mark || self.pan || self.orbit || self.actors);
        if self.actors {
            g.layer(3, &view::world_people(self));
            self.actors = false
        }
        self.position_chase();
        self.update_walker_hover();
        if self.mark || self.observation.hover.is_some() || self.observation.selected.is_some() {
            g.layer(2, &view::world_brush(self));
            self.mark = false
        }
        if self.hud {
            if self.menu_open() {
                let mesh = self.home_draw();
                self.show_interface(g, mesh);
            } else {
                let mesh = panel::draw(self);
                self.show_interface(g, mesh);
            }
            self.hud = false
        }
    }
    pub fn capture(&mut self, name: &str) {
        self.alerts = Default::default();
        self.flight = Default::default();
        self.menu = Default::default();
        self.training = Default::default();
        if name == "vale_advice" {
            self.lesson = None;
            self.access = access::Menu::initial();
            self.capture_advisor();
            self.refresh();
            return;
        }
        if name == "vale_chapters" {
            self.title_scene();
            self.open_chapters();
            return;
        }
        if let Some((n, steps)) = match name {
            "vale_practice" => Some((4, 3)),
            "vale_relics" => Some((8, 10)),
            "vale_recap" => Some((1, 16)),
            "vale_owners" => Some((2, 7)),
            "vale_swaps" => Some((3, 4)),
            "vale_delivery" => Some((4, 8)),
            "vale_compare" => Some((5, 3)),
            "vale_profit" => Some((6, 11)),
            "vale_patrols" => Some((7, 8)),
            _ => None,
        } {
            let mut g = Self::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            g.size = self.size;
            assert!(g.begin_chapter(n, Default::default(), false));
            for _ in 0..steps {
                g.exercise_step();
            }
            *self = g;
            return;
        }
        if name == "vale_roofcraft" {
            let mut g = Self::from_city(City::new(46, [36, 12, 16, 30, 24]));
            g.size = self.size;
            let a = tile(44, 46).unwrap();
            g.city.edit(a, a + 10, Road);
            for (offset, mask) in [(0, 1), (3, 2), (6, 4)] {
                let h = a + offset + SIDE;
                g.city.edit_zone(
                    h,
                    h + 2,
                    Homes,
                    ZoneRule {
                        mode: 2,
                        mask,
                        ..Default::default()
                    },
                );
            }
            for _ in 0..720 {
                g.city.step();
            }
            g.camera.target = point(a + 4 + SIDE) + V::Y * 1.25;
            g.camera.radius = 13.;
            g.camera.pitch = 0.34;
            g.camera.yaw = 3.07;
            g.zoom = g.camera.radius;
            g.access.immersive = true;
            g.refresh();
            *self = g;
            return;
        }
        if name == "vale_landforms" {
            self.capture_new();
            return;
        }
        if matches!(name, "vale_survey" | "vale_story" | "vale_captions") {
            let mut g = Self::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            g.size = self.size;
            let pos = tile(44, 46).unwrap();
            if name == "vale_survey" {
                g.city.world.landform = Landform::Ridges;
                g.city.edit(pos, pos + 8, Road);
                g.selected = Some(pos + SIDE);
            } else {
                g.city.author(creator::Action::Village, pos, pos).unwrap();
                for _ in 0..1440 {
                    let before = bells::State::from(&g.city);
                    g.city.step();
                    g.access.bells.compare(before, &g.city);
                }
                g.selected = g
                    .city
                    .world
                    .economy
                    .residents
                    .values()
                    .next()
                    .map(|p| p.home);
                if name == "vale_captions" {
                    g.access_action(access::Action::Guide);
                    g.access_action(access::Action::Captions);
                }
            }
            g.tray = 0;
            g.tool = Inspect;
            g.camera.target = point(g.selected.unwrap_or(pos));
            g.camera.radius = 15.;
            g.zoom = g.camera.radius;
            g.refresh();
            *self = g;
            return;
        }
        if name == "vale_keys" {
            self.capture_options();
            return;
        }
        if name == "vale_home" {
            self.title_scene();
            return;
        }
        self.climb = 0.;
        self.treetop = None;
        self.center_tree = true;
        self.ride = None;
        self.lantern = Default::default();
        self.breach = Default::default();
        self.estate = None;
        self.history = Default::default();
        self.studio = Default::default();
        self.access = access::Menu::initial();
        self.tray = 0;
        self.facility = None;
        self.lesson = None;
        self.signatures = false;
        if let Some(steps) = match name {
            "vale_tutorial" => Some(0),
            "vale_open_camera" | "vale_open_focus" => Some(25),
            "vale_open_roster" => Some(8),
            "vale_open_journal" => Some(9),
            "vale_open_grove" => Some(16),
            "vale_open_hall" => Some(21),
            "vale_open_canopy" => Some(22),
            "vale_open_school" => Some(26),
            "vale_open_accounts" => Some(28),
            "vale_homes_bright" | "vale_homes_dim" => Some(4),
            "vale_choose_races" => Some(8),
            "vale_lesson" => Some(9),
            "vale_elf_market" => Some(16),
            "vale_dwarf_forge" => Some(20),
            "vale_farm_drag" => Some(12),
            "vale_civic_style" => Some(23),
            "vale_clinic" => Some(24),
            "vale_wait" => Some(26),
            "vale_signatures" | "vale_clinic_bonus" => Some(29),
            "vale_visit" => Some(31),
            "vale_inside" | "vale_descent" | "vale_ascent" | "vale_skyline" | "vale_treetop"
            | "vale_headframe" => Some(36),
            "vale_mine_lesson" => Some(33),
            "vale_canopy_lesson" => Some(35),
            "vale_budget" => Some(37),
            "vale_venues" | "vale_skyball" | "vale_drake" | "vale_craft" | "vale_rune"
            | "vale_moonbow" | "vale_preview_tax" => Some(37),
            "vale_goals_guide" => Some(39),
            "vale_towns_guide" => Some(47),
            "vale_road_choice" => Some(40),
            "vale_road_practice" => Some(41),
            "vale_open_vote_test"
            | "vale_open_crossing"
            | "vale_open_branch"
            | "vale_open_health"
            | "vale_open_arena_place"
            | "vale_open_arena_done"
            | "vale_open_next"
            | "vale_open_revisit"
            | "vale_open_politics"
            | "vale_open_skyball"
            | "vale_graduate" => Some(29),
            "vale_haven" => Some(48),
            "vale_ruins" => Some(53),
            "vale_lives" => Some(44),
            "vale_freehand" | "vale_copperroad" => Some(36),
            _ => None,
        } {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            if name.starts_with("vale_open_") || matches!(name, "vale_tutorial" | "vale_graduate") {
                if name == "vale_tutorial" {
                    self.start_tutorial();
                } else {
                    self.walk_opening(steps);
                }
                match name {
                    "vale_open_camera" => {
                        for _ in 0..6 {
                            self.tick(1.);
                        }
                    }
                    "vale_open_focus" => self.practice_to_focus(),
                    "vale_graduate" => self.tick(3.),
                    "vale_open_revisit" => {
                        self.lesson_action(Button::Graduate);
                        self.access_action(access::Action::Guide);
                    }
                    "vale_open_next" => {
                        self.lesson_action(Button::NextGuide);
                        self.walk_visit();
                    }
                    "vale_open_vote_test" => {
                        self.lesson_action(Button::Tray(35));
                        self.exercise_step();
                    }
                    "vale_open_crossing" | "vale_open_branch" | "vale_open_health" => {
                        self.walk_to_crossing(name);
                    }
                    "vale_open_arena_place" => {
                        self.lesson_action(Button::VenuePage(0));
                        self.exercise_step();
                        self.exercise_step();
                    }
                    "vale_open_arena_done" => {
                        self.lesson_action(Button::VenuePage(0));
                        self.walk_visit();
                    }
                    "vale_open_politics" => self.lesson_action(Button::Tray(35)),
                    "vale_open_skyball" => {
                        self.lesson_action(Button::VenuePage(0));
                        self.exercise_step();
                    }
                    _ => {}
                }
            } else {
                self.walk_lesson(steps);
            }
            if matches!(name, "vale_copperroad" | "vale_freehand") {
                self.lesson_action(Button::LeaveLesson);
                if name == "vale_copperroad" {
                    self.act(Button::Region(1));
                    self.tick(1.);
                } else {
                    self.act(Button::Tool(Road));
                    self.path.mode = 2;
                    self.city
                        .lay_road(
                            &[
                                [11700, 9300],
                                [12330, 9040],
                                [12850, 8420],
                                [13510, 8320],
                                [14230, 8790],
                            ],
                            Road,
                        )
                        .unwrap();
                    self.camera.target = point(tile(60, 45).unwrap());
                    self.zoom = 36.;
                    self.camera.radius = 36.;
                    self.refresh();
                }
                return;
            }
            if matches!(
                name,
                "vale_venues"
                    | "vale_skyball"
                    | "vale_drake"
                    | "vale_craft"
                    | "vale_rune"
                    | "vale_moonbow"
                    | "vale_preview_tax"
            ) {
                self.lesson_action(Button::LeaveLesson);
                match name {
                    "vale_venues" => self.act(Button::VenuePage(0)),
                    "vale_skyball" | "vale_drake" | "vale_craft" | "vale_rune" | "vale_moonbow" => {
                        use observer_sim::meadow::sports::Sport::*;
                        let sport = match name {
                            "vale_drake" => Drake,
                            "vale_craft" => Craft,
                            "vale_rune" => Rune,
                            "vale_moonbow" => Moonbow,
                            _ => Skyball,
                        };
                        self.city
                            .place_service(
                                tile(56, 46 - i32::from(sport.kind().size())).unwrap(),
                                sport.kind(),
                            )
                            .unwrap();
                        let (_, start, end) = sport.schedule();
                        let target = sport.next_day(self.city.day(), self.city.minute());
                        for _ in 0..5040 {
                            if self.city.day() == target && self.city.minute() >= (start + end) / 2
                            {
                                break;
                            }
                            self.city.step();
                        }
                        if let Some(id) = self.city.next_sport(sport, None) {
                            self.act(Button::GoVenue(id));
                            assert!(!self.zone_active() && !self.city.venue_lines(id).is_empty());
                            self.camera.radius = 12.5;
                            self.zoom = 12.5;
                            self.refresh();
                        }
                    }
                    _ => {
                        self.tray = 6;
                        self.act(Button::PreviewBudget(finance::Action::TaxUp));
                    }
                }
                return;
            }
            if name == "vale_signatures" {
                self.lesson_action(Button::LeaveLesson);
                self.act(Button::Tray(7));
                self.act(Button::Civic(civic::Action::Catalogue(true)));
                self.act(Button::Facility(services::Kind::LifeTree));
            }
            if matches!(name, "vale_inside" | "vale_descent" | "vale_ascent") {
                self.lesson_action(Button::LeaveLesson);
                self.flight = Default::default();
                self.camera.yaw = 0.38;
                self.camera.pitch = 0.75;
                self.access.immersive = true;
                if name == "vale_inside" {
                    self.focus_property(tile(43, 47).unwrap(), false);
                } else {
                    self.visit_site(if name == "vale_ascent" { 2 } else { 1 });
                    self.flight.goal = if name == "vale_ascent" { 4.8 } else { -2.6 };
                    self.zoom = 19.;
                }
                self.tick(1.);
                return;
            }
            if name == "vale_homes_dim" {
                self.tick(0.5 / 0.93);
            }
            if matches!(name, "vale_skyline" | "vale_treetop" | "vale_headframe") {
                self.lesson_action(Button::LeaveLesson);
                self.flight = Default::default();
                self.camera.target = point(tile(46, 46).unwrap()) + V::Y * 3.3;
                self.camera.yaw = 0.61;
                self.camera.pitch = 0.49;
                self.camera.radius = 26.;
                self.zoom = 26.;
                if name == "vale_treetop" {
                    self.camera.yaw = 1.0;
                    self.treetop = self.city.organic_focus(2);
                    self.zoom = 11.;
                    self.tick(2.);
                }
                if name == "vale_headframe" {
                    self.camera.target = point(self.city.organic_focus(1).unwrap()) + V::Y;
                    self.camera.yaw = 0.19;
                    self.camera.pitch = 0.64;
                    self.camera.radius = 10.;
                    self.zoom = 10.;
                }
            }
            if name == "vale_farm_drag" {
                self.preview_lesson_farm();
            }
            if name == "vale_wait" {
                for _ in 0..11 {
                    self.tick(1.);
                }
            }
            return;
        }
        if name == "vale_neighbors_walk" || name == "vale_neighbors_later" {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            for (z, end, k) in [(60, 60, Road), (58, 59, Homes), (61, 62, Homes)] {
                self.city
                    .edit(tile(44, z).unwrap(), tile(63, end).unwrap(), k);
            }
            self.layer = 0;
            self.tool = Inspect;
            self.camera = Camera {
                target: point(tile(52, 60).unwrap()),
                yaw: 1.48,
                pitch: 0.47,
                radius: 9.,
            };
            self.zoom = self.camera.radius;
            self.speed = 4;
            self.paused = false;
            self.clock = 0.;
            for _ in 0..75 {
                self.tick(0.25);
            }
            if name == "vale_neighbors_later" {
                self.tick(0.18);
            }
            self.refresh();
            return;
        }
        if matches!(
            name,
            "vale_community" | "vale_stoneworks" | "vale_woodcraft"
        ) {
            *self = Self::from_city(City::new(self.city.world.seed, self.city.capacity));
            let a = tile(44, 46).unwrap();
            let layer = if name == "vale_woodcraft" { 2 } else { 1 };
            let r = ZoneRule {
                mode: 2,
                mask: 1 << layer,
                habitat: layer as u8 + 1,
                ..Default::default()
            };
            self.city.edit(a, a + 22, Road);
            for (x, width, d, k, extraction) in [
                (0, 9, 1, Homes, false),
                (10, 1, 1, Industry, true),
                (11, 1, 1, Industry, false),
                (12, 1, 1, Commerce, false),
                (13, 3, 2, Farms, false),
            ] {
                let p = a + x - SIDE;
                self.city.edit_zone(
                    p,
                    p + width - 1 - SIDE * (d - 1),
                    k,
                    ZoneRule { extraction, ..r },
                );
            }
            for _ in 0..120 {
                self.city.step();
            }
            self.layer = if name == "vale_community" { 0 } else { layer };
            self.flight.y = height(self.layer);
            self.flight.goal = self.flight.y;
            self.tray = if self.layer == 0 { 2 } else { 0 };
            self.zone.brush = r;
            self.tool = if self.layer == 0 { Homes } else { Inspect };
            self.selected = (name == "vale_woodcraft").then_some(a - SIDE + 11 + layer * PLANE);
            self.camera = Camera {
                target: point(a - SIDE + 10),
                yaw: 0.15,
                pitch: 0.88,
                radius: 19.,
            };
            self.zoom = self.camera.radius;
            self.paused = true;
            self.refresh();
            return;
        }
        if name == "vale_planting" {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            let at = |x, z| tile(x, z).unwrap();
            self.city.edit(at(44, 60), at(63, 60), Road);
            self.city.edit(at(44, 57), at(63, 59), Homes);
            self.city
                .build_layer(at(51, 59), at(53, 59), Build::Tree)
                .unwrap();
            for _ in 0..16 {
                self.city.step();
            }
            self.city
                .build_layer(at(49, 57), at(55, 57), Build::Tree)
                .unwrap();
            self.layer = 0;
            self.tool = Inspect;
            self.build = Some(Build::Tree);
            self.camera = Camera {
                target: point(at(52, 59)),
                yaw: 0.24,
                pitch: 0.72,
                radius: 16.,
            };
            self.zoom = self.camera.radius;
            self.speed = 1;
            self.paused = true;
            self.clock = 0.;
            self.refresh();
            return;
        }
        if name == "vale_quay" {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            for (x, z, u, w, k) in [
                (17, 48, 36, 48, Stone),
                (21, 48, 21, 55, Road),
                (31, 48, 31, 55, Road),
                (22, 49, 23, 52, Homes),
                (29, 49, 30, 52, Homes),
            ] {
                self.city.edit(tile(x, z).unwrap(), tile(u, w).unwrap(), k);
            }
            for _ in 0..70 {
                self.city.step();
            }
            self.camera = Camera {
                target: point(tile(26, 50).unwrap()),
                yaw: 0.29,
                pitch: 0.47,
                radius: 17.,
            };
            self.layer = 0;
            self.tool = Inspect;
            self.refresh();
            return;
        }
        if name.starts_with("vale_") {
            self.capture_vale(name);
            return;
        }
        if name.starts_with("creator_") {
            self.capture_studio(name);
            return;
        }
        if name.starts_with("history_") {
            self.capture("free_surface");
            self.history.page = match name {
                "history_family" => 1,
                "history_realms" => 2,
                _ => 3,
            };
            self.selected = None;
            self.city.project(360 * 40, None);
            self.refresh();
            return;
        }
        if name.starts_with("breach_") {
            self.capture_breach(name);
            return;
        }
        if name.starts_with("lantern_") {
            self.capture_lantern(name);
            return;
        }
        if name.starts_with("free_") {
            self.city = layered_town(self.city.world.seed, self.city.capacity)
                .expect("Free Build district trial");
            self.paused = true;
            self.clock = 0.;
            self.camera = home();
            self.camera.radius = 25.;
            self.zoom = 25.;
            self.camera.yaw = 0.26;
            self.camera.pitch = 0.91;
            self.act(Button::Level(match name {
                "free_mine" | "free_copperdeep" => 1,
                "free_canopy" | "free_boughs" => 2,
                "free_loft" => 3,
                _ => 0,
            }));
            self.camera.target = point(tile(48, 48).unwrap());
            self.flight.y = height(self.layer);
            self.flight.goal = self.flight.y;
            self.selected = Some(self.layer * PLANE + tile(48, 48).unwrap());
            if matches!(name, "free_copperdeep" | "free_boughs") {
                let mine = self.layer == 1;
                let at = |x, z| self.layer * PLANE + tile(x, z).unwrap();
                if mine {
                    self.city.edit(at(46, 45), at(49, 47), Homes);
                } else {
                    self.city.edit(at(41, 45), at(45, 47), Homes);
                    self.city.edit(at(49, 45), at(54, 47), Homes);
                }
                for _ in 0..48 {
                    self.city.step();
                }
                self.access.immersive = true;
                self.selected = None;
                self.camera.target = point(tile(48, 48).unwrap())
                    + if mine {
                        V::new(1.1, 1.29, -1.)
                    } else {
                        V::new(6., 0.93, -0.4)
                    };
                self.camera.yaw = if mine { -0.43 } else { 1.31 };
                self.camera.pitch = if mine { 0.184 } else { 0.245 };
                self.camera.radius = if mine { 11.2 } else { 14.2 };
                self.zoom = self.camera.radius;
                self.refresh();
            }
            self.hover = None;
            return;
        }
        if name.starts_with("tier_") {
            self.district_capture(name);
            return;
        }
        let at = |x, z| tile(x, z).unwrap();
        match name {
            "wilds" => {}
            "blueprint" => {
                for (k, x, z, u, v) in [
                    (Road, 39, 48, 56, 48),
                    (Stone, 48, 41, 48, 53),
                    (Homes, 40, 45, 46, 47),
                    (Homes, 41, 49, 46, 51),
                    (Commerce, 49, 45, 52, 47),
                    (Industry, 53, 45, 56, 47),
                    (Farms, 49, 49, 56, 52),
                    (Clinic, 47, 42, 47, 42),
                    (School, 49, 42, 49, 42),
                ] {
                    self.tool = k;
                    self.commit(at(x, z), at(u, v));
                }
                self.act(Button::Tool(Homes));
            }
            "neighborhood" => {
                self.act(Button::Play);
                self.tick(21.);
                self.camera.pitch = 0.81;
                self.camera.yaw = 0.34;
                self.camera.radius = 26.;
                self.zoom = 26.;
            }
            "farmstead" | "yards" | "campus" => {
                self.act(Button::Tool(Inspect));
                let (x, z, yaw, r) = match name {
                    "farmstead" => (50, 50, 2.74, 15.),
                    "yards" => (43, 46, 0.51, 13.),
                    _ => (48, 43, 0.36, 16.),
                };
                self.camera.target = point(at(x, z));
                self.camera.yaw = yaw;
                self.camera.radius = r;
                self.camera.pitch = 0.84;
                self.zoom = r;
                self.hud = true;
                self.actors = true;
            }
            "scale_view" => {
                self.camera.pitch = 0.33;
                self.camera.radius = 6.;
                self.zoom = 6.;
                self.camera.yaw = 0.;
                self.camera.target = point(at(46, 47)) + V::new(0.42, 0.49, 1.12);
                self.act(Button::Tool(Inspect));
                self.selected = Some(at(46, 47));
            }
            _ => self.review_capture(name),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_builds_a_linked_town_without_leaving_free_build() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        let start = tile(48, 48).unwrap();
        g.act(Button::Tool(Road));
        g.commit(start, start + 6);
        for (level, tool) in [(1, Build::Dig), (2, Build::Deck)] {
            g.act(Button::Level(level));
            g.cursor = (640., 360.);
            assert_eq!(floor(g.hit().unwrap()), level);
            let a = start + PLANE * level;
            g.act(Button::BuildTool(Build::Stairs));
            g.commit(a, a);
            g.act(Button::BuildTool(tool));
            g.commit(a, a + 6 + 2 * SIDE);
            g.act(Button::Tool(Road));
            g.commit(a, a + 6);
            g.act(Button::Policy);
            g.act(Button::Tool(Homes));
            if level == 1 {
                g.act(Button::Zone(zoning::Action::Vertical));
                g.act(Button::Zone(zoning::Action::Vertical));
            }
            g.commit(a + SIDE, a + 6 + 2 * SIDE);
        }
        g.act(Button::Level(0));
        assert_eq!(g.city.world.ticks, 0);
        assert!(!g.in_district);
        g.act(Button::Play);
        g.tick(20.);
        assert!(g.city.total.elves > 0 && g.city.total.dwarves > 0);
        assert_eq!(g.city.total.households, 14);
        assert_eq!(
            g.city.district(start + PLANE + SIDE),
            g.city.district(start + 2 * PLANE + SIDE)
        );
        g.act(Button::BuildTool(Build::Tree));
        g.commit(1, 1);
        g.act(Button::NameTree(1));
        assert!(g.city.rename_tree(1, "Amber Oak"));
        g.act(Button::Undo);
        assert!(!g.city.world.strata.names.contains_key(&1));
        g.act(Button::Redo);
        assert_eq!(g.city.world.strata.names[&1], "Amber Oak");
    }
    #[test]
    fn pick_after_rotation() {
        let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
        g.capture("blueprint");
        g.tick(42.);
        assert_eq!(g.city.world.ticks, 0);
        assert_eq!(g.city.total.people, 0);
        let id = tile(43, 47).unwrap();
        for _ in 0..8 {
            g.act(Button::Turn(1));
            let c = g.camera;
            let (s, r) = c.yaw.sin_cos();
            let (h, v) = c.pitch.sin_cos();
            let vp = glam::Mat4::perspective_rh(0.78, 1280. / 720., 0.08, 175.)
                * glam::Mat4::look_at_rh(
                    c.target + c.radius * V::new(v * s, h, v * r),
                    c.target,
                    V::Y,
                );
            let p = vp.project_point3(point(id));
            g.cursor = (640. + 640. * p.x, 360. - 360. * p.y);
            assert_eq!(g.hit(), Some(id));
            let mut probe=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
            probe
                .city
                .edit(tile(42, 45).unwrap(), tile(42, 50).unwrap(), Road);
            probe.tool = Clinic;
            probe.commit(g.hit().unwrap(), id);
            assert_eq!(probe.city.property(id).len(), 4);
            assert_eq!(probe.city.door(id), tile(42, 47));
        }
    }
}
