//! A guided opening uses the normal city, tools, prices and clock.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use Button::*;
#[derive(Clone, Copy)]
enum Task {
    Choose(Button),
    Paint(i32, i32, i32, i32),
    Wait,
}
use Task::*;
const STEPS: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road on the bottom bar",
        "A road gives families, farms and shops a shared route.",
    ),
    (
        Choose(Tool(Road)),
        "Choose Dirt on the left",
        "Dirt roads cost two crowns per tile. Water crossings form bridges.",
    ),
    (
        Paint(43, 46, 58, 46),
        "Click the gold strip to lay a road",
        "This lesson fills each outline. In free play, drag from end to end.",
    ),
    (
        Choose(Tray(2)),
        "Open Zone",
        "Mark land and let residents build. Keep the river clear for boats.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "Private homes need a road. Leave space nearby for jobs and food.",
    ),
    (
        Paint(43, 47, 50, 48),
        "Click the outlined housing plots",
        "Every household needs food. Grow it close to your first homes.",
    ),
    (
        Choose(Tool(Farms)),
        "Choose Farms",
        "Farmers grow meals and ship them to market by road.",
    ),
    (
        Paint(51, 47, 54, 50),
        "Click the outlined farmland",
        "Broad plots give crops and animals room to grow.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose Commerce",
        "Shops collect farm deliveries and sell meals to families.",
    ),
    (
        Paint(55, 47, 56, 48),
        "Click the market site",
        "Keep homes and shops connected so people can walk to market.",
    ),
    (
        Choose(Tool(Industry)),
        "Choose Industry",
        "Workshops provide jobs and tools for local repairs.",
    ),
    (
        Paint(57, 47, 58, 48),
        "Click the workshop site",
        "Leave both sides of the road accessible for future growth.",
    ),
    (
        Choose(Tray(3)),
        "Open Civic",
        "Cities pay for public services. Inspect staff and need as you grow.",
    ),
    (
        Choose(Tool(Clinic)),
        "Choose Clinic",
        "Build a clinic for 300 crowns. A school trains skilled workers.",
    ),
    (
        Paint(44, 45, 45, 44),
        "Click the clinic site",
        "In free play, place clinics and schools over unbuilt zones.",
    ),
    (
        Choose(Play),
        "Press Resume",
        "Watch the first families arrive and fill local jobs.",
    ),
    (
        Wait,
        "Watch your village take shape",
        "Watch families build. The clock pauses when both sites are ready.",
    ),
    (
        Choose(Tool(Inspect)),
        "Choose Inspect",
        "A home shows its residents, occupations and food supply.",
    ),
    (
        Paint(44, 47, 44, 47),
        "Click the marked home",
        "Check its local services. Need shows how many more sites to plan.",
    ),
    (
        Choose(Level(1)),
        "Visit the Mine",
        "Dwarf families dug below the road. A star marks a family site.",
    ),
    (
        Choose(Level(2)),
        "Visit the Canopy",
        "Stairs carry people and lifts carry goods. Elves build in trees.",
    ),
    (
        Choose(Level(0)),
        "Return to the Surface",
        "Land lets you pause new projects. Each pair costs two crowns.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Compare income and upkeep. Leave room for wages and emergencies.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "Keep people fed and solvent. Pursue research, honors and wonders.",
    ),
    (
        Choose(Tray(36)),
        "Open Living goals",
        "Track progress here. Expand only as fast as supplies can keep up.",
    ),
    (
        Choose(Graduate),
        "Continue in your own town",
        "Resume to grow. Watch food and cash as you add more homes.",
    ),
];
impl Meadow {
    pub fn guided(&self) -> bool {
        self.lesson.is_some()
    }
    pub fn start_tutorial(&mut self) {
        self.city.world.organic.enabled = true;
        self.lesson = Some(0);
        self.tray = 0;
        self.layer = 0;
        self.selected = None;
        self.tool = Inspect;
        self.paused = true;
        self.speed = 1;
        self.clock = 0.;
        self.lesson_camera();
        self.refresh();
    }
    fn lesson_camera(&mut self) {
        self.camera = home();
        self.camera.target = point(tile(50, 47).unwrap());
        self.camera.pitch = 1.03;
        self.camera.radius = 34.;
        self.zoom = self.camera.radius;
    }
    fn lesson_end(&mut self) {
        self.lesson = None;
        self.stroke = None;
        self.speed = 1;
        self.paused = true;
        self.message.clear();
        self.act(Tool(Inspect));
        self.refresh();
    }
    fn advance(&mut self) {
        if let Some(i) = self.lesson {
            self.lesson = Some(i + 1);
            if matches!(STEPS[i + 1].0, Wait) {
                self.speed = 12;
            }
            self.hud = true;
            self.mark = true;
            self.buttons.clear();
        }
    }
    pub(super) fn lesson_action(&mut self, b: Button) {
        if b == LeaveLesson {
            self.lesson_end();
            return;
        }
        let Some(i) = self.lesson else { return };
        match STEPS[i].0 {
            Choose(expected) if expected == b => {
                if b == Graduate {
                    self.lesson_end();
                    return;
                }
                self.act(b);
                if matches!(b, Level(_)) {
                    self.selected = None;
                    if self.layer == 0 {
                        self.lesson_camera();
                    } else {
                        // Show both homes beside each other below the prompt.
                        self.camera.yaw = 1.25;
                        self.camera.pitch = 0.86;
                        self.camera.radius = 14.;
                        self.zoom = 14.;
                    }
                }
                self.advance();
            }
            Wait if b == Play && self.paused => self.act(Play),
            _ => {}
        }
    }
    pub(super) fn lesson_place(&mut self, id: Id) {
        let Some(i) = self.lesson else { return };
        if let Paint(x, z, u, v) = STEPS[i].0 {
            let a = tile(x, z).unwrap();
            let b = tile(u, v).unwrap();
            if !area(a, b, Inspect).contains(&id) {
                return;
            }
            self.commit(a, b);
            if self.tool == Inspect && self.selected.is_some()
                || self
                    .city
                    .world
                    .lots
                    .get(&a)
                    .is_some_and(|l| l.kind == self.tool)
            {
                self.advance();
            }
        }
    }
    pub(super) fn lesson_tick(&mut self) {
        if self.lesson.is_some_and(|i| matches!(STEPS[i].0, Wait)) && (self.city.world.ticks >= 144)
        {
            self.paused = true;
            self.speed = 1;
            self.advance();
        }
    }
    fn lesson_click(&mut self) {
        if let Some(b) = self.button() {
            self.lesson_action(b)
        } else if let Some(id) = self.hit() {
            self.lesson_place(id)
        }
    }
    pub(super) fn lesson_event(&mut self, event: &WindowEvent) -> bool {
        let Some(i) = self.lesson else { return false };
        match event {
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => self.lesson_end(),
                    PhysicalKey::Code(KeyCode::Enter) => match STEPS[i].0 {
                        Choose(b) => self.lesson_action(b),
                        Paint(x, z, ..) => self.lesson_place(tile(x, z).unwrap()),
                        Wait => self.lesson_action(Play),
                    },
                    PhysicalKey::Code(KeyCode::Space) => self.lesson_action(Play),
                    _ => {}
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => {
                self.lesson_click();
            }
            WindowEvent::Focused(_) | WindowEvent::CursorMoved { .. } => return false,
            WindowEvent::DroppedFile(_) => {
                self.lesson_end();
                return false;
            }
            _ => {}
        }
        true
    }
}
fn project(g: &Meadow, mut p: V) -> (f32, f32) {
    let cam = g.surface_camera();
    let (h, r) = cam.pitch.sin_cos();
    let vp = glam::Mat4::perspective_rh(0.78, g.size.0 as f32 / g.size.1 as f32, 0.08, 175.)
        * glam::Mat4::look_at_rh(cam.target + cam.radius * V::new(0., h, r), cam.target, V::Y);

    p.y += g.relief.rise(p);
    let q = vp.project_point3(p);
    (
        640. + q.x * g.size.0 as f32 / (2. * g.scale()),
        360. - q.y * g.size.1 as f32 / (2. * g.scale()),
    )
}
fn outline(c: &mut Canvas<Button>, [x, y, w, h]: [f32; 4]) {
    for (d, t, color) in [(4., 4., BG), (3., 3., GOLD)] {
        c.rect([x - d, y - d, w + 2. * d, t], color);
        c.rect([x - d, y + h, w + 2. * d, t], color);
        c.rect([x - d, y - d, t, h + 2. * d], color);
        c.rect([x + w, y - d, t, h + 2. * d], color);
    }
}
pub(super) fn draw(g: &Meadow, c: &mut Canvas<Button>, i: usize) {
    let (task, title, detail) = STEPS[i];
    let target = match task {
        Choose(b) => Some(b),
        Wait if g.paused => Some(Play),
        _ => None,
    };
    let mut rings = Vec::new();
    let mut disabled = Vec::new();
    for (r, b) in &mut c.buttons {
        if Some(*b) == target {
            rings.push(*r);
        } else if matches!(task, Wait) && matches!(*b, Level(1 | 2)) {
            // Keep the stars visible as the two landings open.
            *b = Ignore;
        } else if *b != Ignore {
            disabled.push(*r);
            *b = Ignore;
        }
    }
    for [x, y, w, h] in disabled {
        c.rect([x + 1., y + 1., w - 2., h - 2.], [0.021, 0.032, 0.041]);
        c.rect(
            [x + w * 0.5 - 5., y + h * 0.5 - 1., 10., 2.],
            [0.10, 0.14, 0.16],
        );
    }
    for r in rings {
        outline(c, r);
    }
    if let Paint(x, z, u, v) = task {
        for id in area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect) {
            let p = point(id);
            let (a, b) = project(g, p - V::new(0.81, 0., 0.81));
            let (e, f) = project(g, p + V::new(0.81, 0., 0.81));
            outline(c, [a, b, e - a, f - b]);
        }
    }
    c.panel([232., 64., 658., 113.], BG);
    c.rect(
        [232., 64., 658. * (i + 1) as f32 / STEPS.len() as f32, 3.],
        GOLD,
    );
    c.text(
        250.,
        79.,
        0,
        &format!("FIRST SETTLEMENT     /     {} OF {}", i + 1, STEPS.len()),
        GOLD,
    );
    c.text(
        250.,
        105.,
        2,
        if matches!(task, Wait) && g.paused {
            "Resume to continue"
        } else {
            title
        },
        WHITE,
    );
    c.text(250., 142., 0, detail, SOFT);
    c.buttons.push(([232., 64., 658., 113.], Ignore));
    c.button([748., 73., 130., 28.], "Skip   Esc", LeaveLesson, false);
    if target == Some(Graduate) {
        c.button([516., 539., 248., 42.], "Keep playing", Graduate, true);
    }
    c.panel([458., 604., 364., 26.], BG);
    let hint = if matches!(task, Wait) && !g.paused {
        match g.city.world.ticks {
            0..60 => "Families are moving in",
            60..120 => "Look for the Mine star",
            _ => "Look for the Canopy star",
        }
    } else {
        "Follow gold or press Enter"
    };
    c.center(640., 609., 0, hint, WHITE);
}
#[test]
fn funded_tutorial_follows_enabled_buttons() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.start_tutorial();
    for (i, (action, _, _)) in STEPS.iter().enumerate() {
        assert_eq!(g.lesson, Some(i));
        panel::draw(&mut g);
        g.lesson_action(Undo);
        g.lesson_place(tile(2, 2).unwrap());
        assert_eq!(g.lesson, Some(i));
        match *action {
            Choose(b) => {
                assert!(g.buttons.iter().any(|(_, v)| *v == b), "step {i}");
                g.lesson_action(b);
            }
            Paint(x, z, ..) => g.lesson_place(tile(x, z).unwrap()),
            Wait => {
                for _ in 0..18 {
                    g.tick(1.);
                }
                assert!(g.paused && g.city.total.households > 0);
            }
        }
    }
    assert!(
        g.lesson.is_none() && !g.city.world.finance.unlimited && g.city.world.finance.cash < 20000
    );
}

impl Meadow {
    pub(super) fn walk_lesson(&mut self, end: usize) {
        self.start_tutorial();
        for (i, (action, _, _)) in STEPS.iter().take(end).enumerate() {
            assert_eq!(self.lesson, Some(i));
            panel::draw(self);
            match *action {
                Choose(b) => {
                    let ([x, y, w, h], _) = self.buttons.iter().find(|(_, v)| *v == b).unwrap();
                    self.cursor = (*x + *w / 2., *y + *h / 2.);
                    assert!(self.button() == Some(b), "blocked control step {}", i + 1);
                }
                Paint(x, z, u, v) => {
                    for id in area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect) {
                        self.cursor = project(self, point(id));
                        assert_eq!(self.hit(), Some(id), "blocked plot step {}", i + 1);
                    }
                }
                Wait => {
                    for _ in 0..18 {
                        self.tick(1.);
                    }
                    assert!(self.paused && self.city.world.economy.received > 0);
                    continue;
                }
            }
            self.lesson_click();
        }
    }
}
#[test]
fn funded_mouse_graduation() {
    for size in [(1280, 720), (3840, 2054), (1024, 768)] {
        let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
        g.size = size;
        g.walk_lesson(STEPS.len());
        assert!(!g.guided() && g.paused);
        let c = &mut g.city;
        assert_eq!(g.layer, 0);
        assert!(!c.world.finance.unlimited && c.world.finance.cash < 20_000);
        for level in [1, 2] {
            let door = c.organic_focus(level).unwrap();
            assert_eq!(c.links(door, false), [door % PLANE]);
            assert_eq!(c.links(door, true), [door % PLANE]);
            assert!(c
                .world
                .economy
                .residents
                .values()
                .any(|r| floor(r.home) == level && r.ancestry & (1 << level) != 0));
        }
        let save = c.encode().unwrap();
        c.restore(&save).unwrap();
        let start = c.day();
        for _ in 0..30 * 720 {
            c.step();
            assert_eq!(c.world.finance.arrears, 0);
            assert_eq!(c.world.economy.relief.shortage_tick, 0);
        }
        assert_eq!(c.day(), start + 30);
        assert!(c.world.finance.cash > 500 && !c.world.finance.unlimited);
        assert!(c.organic_focus(1).is_some() && c.organic_focus(2).is_some());
    }
}

#[test]
fn interrupted_lesson_can_resume_or_skip() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.walk_lesson(16);
    g.tick(1.);
    g.event(&WindowEvent::Focused(false));
    let before = g.city.world.ticks;
    g.tick(1.);
    assert_eq!(g.city.world.ticks, before);
    g.lesson_action(Play);
    g.tick(1.);
    assert!(g.city.world.ticks > before);
    let saved = g.city.encode().unwrap();
    g.lesson_action(LeaveLesson);
    assert!(!g.guided() && g.paused && g.speed == 1 && g.city.world.organic.enabled);
    assert_eq!(g.city.encode().unwrap(), saved);
}
