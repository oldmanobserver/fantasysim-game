mod ui;
mod valley;
use super::{
    gpu::Gpu,
    scene::{Camera, Mesh},
};
use glam::{Mat4, Vec3 as V};
use observer_content::Terrain;
use observer_sim::founding::*;
use std::path::PathBuf;
use winit::{
    event::{MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};
#[derive(Debug, PartialEq, Clone, Copy)]
enum Page {
    Review,
    Arrival,
    Map,
    Families,
    Ledger,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Start,
    Skip,
    Dirt,
    Stone,
    Close,
    Gate,
    Send,
    Families,
    Ledger,
    Pause,
    Speed,
    Save,
    Load,
    Back,
    Reset,
    Plan(Kind),
    Inspect,
    Issue(Order),
    Track(u8),
    Member(u8),
    View(bool),
    Ignore,
}
pub struct Game {
    pub active: bool,
    pub camera: Camera,
    pub town: Town,
    scene: Mesh,
    people: Mesh,
    page: Page,
    return_to: Page,
    tool: Action,
    lot: Option<u8>,
    family: Option<u8>,
    member: u8,
    anchor: Option<u8>,
    hover: Option<u8>,
    cursor: (f32, f32),
    notice: String,
    progress: f32,
    clock: f32,
    speed: u32,
    paused: bool,
    drag: bool,
    width: u32,
    height: u32,
    dirty: bool,
    redraw: bool,
    buttons: Vec<([f32; 4], Action)>,
    last_scout: Option<u8>,
}
fn home() -> Camera {
    Camera {
        yaw: 0.,
        pitch: 1.026,
        radius: 36.,
        target: V::new(0., 0.55, 0.),
    }
}
fn saves() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("FantasyObserver")
        .join("EastFord-v1")
}
impl Game {
    pub fn new(t: &Terrain) -> Self {
        let mut game = Self {
            active: true,
            camera: home(),
            town: Town::new(t.seed, &t.founding),
            scene: valley::landscape(),
            people: Mesh::default(),
            page: Page::Review,
            return_to: Page::Review,
            tool: Action::Dirt,
            lot: None,
            family: None,
            member: 0,
            anchor: None,
            hover: None,
            cursor: (0., 0.),
            notice: String::new(),
            progress: 0.,
            clock: 0.,
            speed: 1,
            paused: false,
            drag: false,
            width: 1280,
            height: 720,
            dirty: true,
            redraw: true,
            buttons: vec![],
            last_scout: None,
        };
        game.camera.target = V::new(-20., 0.77, 0.);
        game.camera.yaw = -0.53;
        game.camera.pitch = 0.48;
        game.camera.radius = 22.;
        game
    }
    fn scale(&self) -> f32 {
        (self.width as f32 / 1280.).min(self.height as f32 / 720.)
    }
    fn vp(&self) -> Mat4 {
        let c = self.camera;
        let eye = c.target + c.radius * V::new(0., c.pitch.sin(), c.pitch.cos());
        Mat4::perspective_rh(0.78, self.width as f32 / self.height as f32, 0.08, 175.)
            * Mat4::look_at_rh(eye, c.target, V::Y)
    }
    fn project(&self, id: u8) -> (f32, f32) {
        let p = self.vp().project_point3(valley::point(id));
        (
            640. + p.x * self.width as f32 / (2. * self.scale()),
            360. - p.y * self.height as f32 / (2. * self.scale()),
        )
    }
    fn hit(&self) -> Option<u8> {
        let (x, y) = self.cursor;
        if !(86.0..610.).contains(&y) {
            return None;
        }
        let inv = self.vp().inverse();
        let p = |z| {
            inv.project_point3(V::new(
                (x - 640.) * 2. * self.scale() / self.width as f32,
                (360. - y) * 2. * self.scale() / self.height as f32,
                z,
            ))
        };
        let a = p(0.);
        let r = p(0.95) - a;
        let q = a + r * ((0.55 - a.y) / r.y);
        let (i, j) = ((q.x / 2.).round() as i32 + 6, (q.z / 2.).round() as i32 + 4);
        if !(0..13).contains(&i) || !(0..9).contains(&j) {
            return None;
        }
        let id = (j * 13 + i) as u8;
        allowed(id).then_some(id)
    }
    fn path(&self) -> Vec<u8> {
        match (self.anchor, self.hover) {
            (Some(a), Some(b)) => line(a, b).unwrap_or_default(),
            (Some(a), _) => vec![a],
            _ => vec![],
        }
    }
    fn submit(&mut self, o: Order) {
        self.notice = match self.town.queue(o) {
            Ok(()) => {
                if self.paused {
                    "Order queued. Press Space to resume.".into()
                } else {
                    format!("{} queued for next tick", o.label())
                }
            }
            Err(e) => e,
        };
        self.redraw = true;
    }
    fn build(&mut self, id: u8) {
        if let Action::Plan(k) = self.tool {
            self.lot = Some(id);
            self.submit(Order::Zone(id, k))
        } else if self.tool == Action::Inspect {
            self.family = None;
            self.lot = Some(id);
            self.notice.clear()
        } else if self.tool == Action::Close {
            self.submit(Order::Close(id))
        } else if let Some(a) = self.anchor.take() {
            self.submit(Order::Lay(
                a,
                id,
                if self.tool == Action::Stone {
                    Surface::Cobble
                } else {
                    Surface::Dirt
                },
            ))
        } else {
            self.anchor = Some(id);
            self.notice.clear()
        }
        self.dirty = true;
        self.redraw = true;
    }
    fn arrive(&mut self) {
        self.page = Page::Map;
        self.hover = None;
        self.progress = 1.;
        self.last_scout = self.town.scout;
        self.camera = home();
        self.dirty = true;
        self.redraw = true;
        self.people.0.clear();
        self.notice.clear()
    }
    fn act(&mut self, a: Action) {
        use Action::*;
        self.redraw = true;
        self.dirty = true;
        match a {
            Start => {
                self.page = Page::Arrival;
                self.camera = home();
                self.camera.target.x = -15.;
                self.camera.radius = 35.;
                self.progress = 0.;
                self.notice.clear();
            }
            Skip => self.arrive(),
            Back => {
                self.page = self.return_to;
            }
            Families | Ledger => {
                if matches!(self.page, Page::Families | Page::Ledger) {
                    self.page = self.return_to
                } else {
                    self.return_to = self.page;
                    self.page = if a == Families {
                        Page::Families
                    } else {
                        Page::Ledger
                    }
                }
            }
            Ignore => {}
            Issue(o) => self.submit(o),
            Track(i) => {
                self.page = Page::Map;
                self.family = Some(i);
                self.member = 1;
                self.act(View(false))
            }
            Member(j) => {
                self.member = j;
                self.act(View(self.camera.pitch < 0.3))
            }
            View(street) => {
                if let Some(i) = self.family {
                    let p = valley::resident_point(&self.town, (i * 3 + self.member) as usize);
                    self.camera = Camera {
                        target: p + V::Y * 0.7,
                        radius: if street { 6.8 } else { 15. },
                        pitch: if street { 0.14 } else { 0.96 },
                        yaw: 0.,
                    };
                    self.tool = Inspect;
                    self.anchor = None;
                    self.lot = None;
                    self.notice.clear();
                }
            }
            Dirt | Stone | Close | Plan(_) | Inspect => {
                self.family = None;
                self.lot = None;
                if self.camera.pitch < 0.3 {
                    self.camera = home()
                }
                self.tool = a;
                self.anchor = None;
                self.notice.clear()
            }
            Gate => self.submit(Order::Gate),
            Send => self.submit(Order::Dispatch),
            Pause => {
                self.paused = !self.paused;
                self.notice.clear()
            }
            Speed => {
                self.speed = match self.speed {
                    1 => 4,
                    4 => 12,
                    _ => 1,
                };
                self.paused = false;
                self.notice.clear()
            }
            Reset => {
                self.family = None;
                self.lot = None;
                self.tool = Dirt;
                self.camera = home();
                self.anchor = None;
                self.hover = None;
                self.notice.clear()
            }
            Save => {
                self.notice = match self.town.save(&saves()) {
                    Ok(_) => "Saved East Ford   /   F9 to restore".into(),
                    Err(e) => format!("Save failed  {e}"),
                }
            }
            Load => match self.town.load(&saves()) {
                Ok(t) if t.city.families.len() != 8 => self.notice = "Synthetic trial save".into(),
                Ok(t) => {
                    self.town = t;
                    self.act(Reset);
                    self.arrive();
                    self.paused = true;
                    self.anchor = None;
                    self.clock = 0.;
                    self.notice = "Restored and paused. Space resumes.".into()
                }
                Err(e) => self.notice = e,
            },
        }
    }
    pub fn event(&mut self, event: &WindowEvent) {
        use Action::*;
        use KeyCode::*;
        match event {
            WindowEvent::Focused(false) => {
                self.drag = false;
                if self.page == Page::Map {
                    self.paused = true;
                    self.redraw = true
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let old = self.cursor;
                self.cursor = (
                    640. + (position.x as f32 - self.width as f32 * 0.5) / self.scale(),
                    360. + (position.y as f32 - self.height as f32 * 0.5) / self.scale(),
                );
                if self.page == Page::Map {
                    if self.drag {
                        self.camera.target.x = (self.camera.target.x
                            + (old.0 - self.cursor.0) * 0.038)
                            .clamp(-16., 16.);
                        self.camera.target.z = (self.camera.target.z
                            + (old.1 - self.cursor.1) * 0.044)
                            .clamp(-10., 10.);
                        self.redraw = true;
                    }
                    let h = self.hit();
                    if h != self.hover {
                        self.dirty = true;
                        self.redraw = true;
                        self.hover = h
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } if self.page == Page::Map => {
                let n = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.,
                };
                self.camera.radius = (self.camera.radius - n * 2.).clamp(19., 52.);
                self.hover = self.hit();
                self.dirty = true;
                self.redraw = true;
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } => {
                self.drag = state.is_pressed();
                if self.drag {
                    self.anchor = None;
                    self.notice.clear();
                    self.dirty = true;
                    self.redraw = true;
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => {
                let (x, y) = self.cursor;
                if let Some((_, action)) = self
                    .buttons
                    .iter()
                    .rev()
                    .find(|([a, b, w, h], _)| x >= *a && x < a + w && y >= *b && y < b + h)
                {
                    self.act(*action)
                } else if self.page == Page::Map {
                    if let Some(id) = self.hit() {
                        self.build(id)
                    } else {
                        self.notice = "Choose a marked tile inside the meadow".into();
                        self.redraw = true
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                if let PhysicalKey::Code(k) = event.physical_key {
                    let action = match (self.page, k) {
                        (Page::Review, Enter) => Start,
                        (Page::Review, KeyS) | (Page::Arrival, Space | Enter | Escape) => Skip,
                        (Page::Review | Page::Map, F9) => Load,
                        (Page::Review | Page::Map, KeyF) => Families,
                        (Page::Families | Page::Ledger, Escape | Enter | KeyF | KeyL) => Back,
                        (Page::Map, Digit1) => Dirt,
                        (Page::Map, Digit2) => Stone,
                        (Page::Map, Digit4) => Plan(Kind::Home),
                        (Page::Map, Digit5) => Plan(Kind::Farm),
                        (Page::Map, Digit6) => Plan(Kind::Market),
                        (Page::Map, Digit7) => Plan(Kind::Pave),
                        (Page::Map, KeyI) => Inspect,
                        (Page::Map, Digit3) => Close,
                        (Page::Map, KeyG) => Gate,
                        (Page::Map, KeyC) => Send,
                        (Page::Map, KeyL) => Ledger,
                        (Page::Map, Space) => Action::Pause,
                        (Page::Map, KeyT) => Speed,
                        (Page::Map, F5) => Save,
                        (Page::Map, KeyR | Escape) => Reset,
                        _ => return,
                    };
                    self.act(action)
                }
            }
            _ => {}
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.page == Page::Arrival {
            self.progress += dt / 6.;
            self.camera.target.x = -15. * (1. - self.progress.powi(3));
            self.dirty = true;
            self.redraw = true;
            if self.progress >= 1. {
                self.arrive()
            }
        } else if self.page == Page::Map && !self.paused {
            self.clock += dt * self.speed as f32;
            while self.clock >= 1. {
                self.clock -= 1.;
                if !self.town.pending.is_empty() {
                    self.dirty = true;
                    self.notice.clear()
                }
                let changed = !self.town.pending.is_empty();
                let cart = self.town.city.shipment.is_some();
                self.town.step();
                if let Some(i) = self.family {
                    self.camera.target =
                        valley::resident_point(&self.town, (i * 3 + self.member) as usize)
                            + V::Y * 0.7;
                }
                if changed || self.town.city.shipment.is_some() || cart {
                    self.dirty = true;
                    self.people.0.clear();
                }

                self.redraw = true;
                if self.town.scout != self.last_scout {
                    self.last_scout = self.town.scout;
                    self.people.0.clear();
                    self.dirty = true
                }
            }
        }
    }
    pub fn hour(&self) -> f32 {
        let h = (8. + (self.town.tick % DAY) as f32 / 5.) % 24.;
        if h < 5. {
            22.
        } else {
            h
        }
    }
    pub fn render(&mut self, g: &mut Gpu, w: u32, h: u32) {
        if (w, h) != (self.width, self.height) {
            self.width = w;
            self.height = h;
            self.redraw = true;
        }
        if self.dirty {
            let mut m = Mesh(self.scene.0.clone());
            if self.progress >= 1. {
                valley::roads(&mut m, &self.town, &self.path(), self.hover);
            }
            if self.progress > 0. {
                if self.people.0.is_empty() || self.progress < 1. {
                    self.people.0.clear();
                    valley::people(&mut self.people, &self.town, self.progress)
                }
                m.0.extend_from_slice(&self.people.0);
            }
            g.board(&m);
            self.dirty = false
        }
        if self.redraw {
            g.overlay(&ui::draw(self));
            self.redraw = false
        }
    }
    pub fn refresh(&mut self) {
        self.dirty = true;
        self.redraw = true
    }
    pub fn capture(&mut self, name: &str) {
        match name {
            "expedition" => {}
            "families" => self.act(Action::Families),
            "arrival" => {
                self.act(Action::Start);
                self.tick(2.5);
            }
            "camp" => {
                self.arrive();
            }
            "junction" => {
                self.build(CAMP);
                self.build(STORE);
                self.act(Action::Stone);
                self.build(JUNCTION);
                self.build(WELL);
                self.tick(1.);
            }
            "connected" => {
                self.act(Action::Gate);
                self.tick(1.);
                self.act(Action::Send);
                self.tick(3.)
            }
            "closed" => {
                self.act(Action::Close);
                self.build(JUNCTION);
                self.tick(1.)
            }
            "works" => {
                self.build(JUNCTION);
                self.tick(1.);
                for (id, k) in [(42, Kind::Home), (44, Kind::Farm), (47, Kind::Market)] {
                    self.act(Action::Plan(k));
                    self.build(id);
                    self.tick(1.);
                    self.act(Action::Issue(Order::Approve(id)));
                    self.tick(1.);
                    if k != Kind::Market {
                        self.act(Action::Issue(Order::Approve(id)));
                        self.tick(1.);
                    }
                }
                self.camera.radius = 22.;
                self.camera.target = valley::point(45);
            }
            "disruption" => {
                self.submit(Order::Approve(47));
                self.tick(3.);
                self.submit(Order::Close(62));
                self.tick(1.);
                self.camera = home();
            }
            "market_day" => {
                self.submit(Order::Close(62));
                self.tick(8.);
                self.camera.radius = 19.;
                self.camera.pitch = 0.62;
                self.camera.target = valley::point(45);
            }
            "household_view" => {
                let f = self.town.city.sites[&42].family.unwrap();
                self.act(Action::Track(f));
                self.submit(Order::Favorite(f));
                self.tick(1.);
                self.act(Action::View(true));
            }
            _ => {}
        }
        self.refresh()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn start() -> Game {
        Game::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap())
    }
    #[test]
    fn arrival_skip() {
        let mut a = start();
        let mut b = start();
        a.act(Action::Start);
        a.tick(6.);
        b.act(Action::Skip);
        assert_eq!(a.town, b.town);
        assert_eq!(a.page, b.page)
    }
    #[test]
    fn projected_tiles_and_controls() {
        let mut g = start();
        g.arrive();
        for id in [CAMP, WELL, STORE, JUNCTION] {
            g.cursor = g.project(id);
            assert_eq!(g.hit(), Some(id))
        }
        for name in ["junction", "connected"] {
            g.capture(name)
        }
        assert!(g.town.connected());
        g.capture("closed");
        assert!(!g.town.connected())
    }

    #[test]
    fn camera_and_frame_schedule_independence() {
        fn replay(rate: u32, offset: f32) -> Town {
            let mut g = start();
            g.arrive();
            g.camera.target.x += offset;
            for order in [
                Order::Lay(CAMP, STORE, Surface::Dirt),
                Order::Zone(42, Kind::Home),
                Order::Approve(42),
                Order::Approve(42),
                Order::Zone(47, Kind::Market),
                Order::Approve(47),
                Order::Approve(47),
            ] {
                g.town.queue(order).unwrap();
                for _ in 0..rate {
                    g.tick(1. / rate as f32);
                    std::hint::black_box(g.project(42));
                }
            }
            g.tick(120.);
            g.town
        }
        let expected = replay(16, 0.);
        std::thread::scope(|scope| {
            let jobs = [(32, -5.), (64, 3.), (128, 7.), (8, -9.)]
                .map(|(rate, x)| scope.spawn(move || replay(rate, x)));
            for job in jobs {
                assert_eq!(job.join().unwrap(), expected);
            }
        });
    }
}
