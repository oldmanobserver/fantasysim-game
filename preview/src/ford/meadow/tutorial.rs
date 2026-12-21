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
        Paint(44, 46, 58, 46),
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
        Paint(44, 47, 50, 48),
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
        "Watch for market deliveries. Time pauses after this short run.",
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
        "Dwarves dig mines. Elves grow canopy homes. See Land to manage.",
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
        self.camera = home();
        self.camera.target = point(tile(51, 47).unwrap());
        self.camera.pitch = 1.03;
        self.camera.radius = 34.;
        self.zoom = self.camera.radius;
        self.refresh();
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
        if self.lesson.is_some_and(|i| matches!(STEPS[i].0, Wait))
            && (self.city.world.economy.received > 0 || self.city.world.ticks >= 180)
        {
            self.paused = true;
            self.speed = 1;
            self.advance();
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
                if let Some(b) = self.button() {
                    self.lesson_action(b)
                } else if let Some(id) = self.hit() {
                    self.lesson_place(id)
                }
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
        let cam = g.surface_camera();
        let (h, r) = cam.pitch.sin_cos();
        let vp = glam::Mat4::perspective_rh(0.78, g.size.0 as f32 / g.size.1 as f32, 0.08, 175.)
            * glam::Mat4::look_at_rh(cam.target + cam.radius * V::new(0., h, r), cam.target, V::Y);
        let project = |mut p: V| {
            p.y += g.relief.rise(p);
            let q = vp.project_point3(p);
            (
                640. + q.x * g.size.0 as f32 / (2. * g.scale()),
                360. - q.y * g.size.1 as f32 / (2. * g.scale()),
            )
        };
        for id in area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect) {
            let p = point(id);
            let (a, b) = project(p - V::new(0.81, 0., 0.81));
            let (e, f) = project(p + V::new(0.81, 0., 0.81));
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
    c.center(640., 609., 0, "Follow gold or press Enter", WHITE);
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
