//! Short camera exercises share the normal flight, zoom and inspection controls.
use super::*;
use ViewStep::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ford::meadow) enum ViewStep {
    Move,
    Closer,
    Wider,
    Rotate,
    Return,
    Focus,
    Growing,
    CloseUp,
}

const PROMPTS: [(&str, &str); 8] = [
    (
        "Move around the valley",
        "Drag with the right mouse button or press W, A, S or D.",
    ),
    (
        "Zoom in",
        "Roll the mouse wheel forward or press the plus key.",
    ),
    (
        "Zoom out",
        "Roll the mouse wheel back or press the minus key.",
    ),
    (
        "Rotate the view",
        "Press Q or E, or drag sideways with the middle mouse button.",
    ),
    (
        "Return to the building site",
        "Click Reset or press G to restore the starting view.",
    ),
    (
        "Meet the neighbors",
        "Double-click the gold cottage or press Enter to focus on it.",
    ),
    (
        "Watch your neighborhood grow",
        "Time will pause automatically for camera practice.",
    ),
    (
        "Your cottage up close",
        "You can now return to the street to plan a school.",
    ),
];

// The canopy can obscure the second cottage once all three peoples settle.
fn focus_cottage() -> Id {
    tile(43, 47).unwrap()
}
impl Meadow {
    pub(in crate::ford::meadow) fn view_step(&self) -> Option<ViewStep> {
        if !self.settlement() {
            return None;
        }
        self.training.view.filter(|_| self.lesson == Some(25))
    }
    pub(super) fn growth_tick(&mut self) {
        if self.view_step() == Some(Growing)
            && self
                .city
                .world
                .ticks
                .saturating_sub(self.training.start_tick)
                >= 36
        {
            self.speed = 1;
            self.clock = 0.;
            self.paused = true;
            self.next_view(Some(Move));
        }
    }
    pub(super) fn practice_view(&mut self) {
        self.practice_to_focus();
        self.view_key(KeyCode::Enter);
        self.tick(0.15);
        assert_eq!(self.view_step(), Some(CloseUp));
        self.lesson_action(ContinueSchool);
    }
    pub(in crate::ford::meadow) fn practice_to_focus(&mut self) {
        for _ in 0..6 {
            self.tick(1.);
        }
        assert_eq!(self.view_step(), Some(Move));
        for k in [
            KeyCode::KeyD,
            KeyCode::Equal,
            KeyCode::Minus,
            KeyCode::KeyE,
            KeyCode::KeyG,
        ] {
            self.view_key(k);
            self.tick(0.15);
            self.fly_key(k, false);
            if self.training.practiced {
                self.view_key(KeyCode::Enter);
            }
        }
        assert_eq!(self.view_step(), Some(Focus));
    }
    fn next_view(&mut self, next: Option<ViewStep>) {
        self.training.practiced = false;
        self.training.view = next;
        self.hud = true;
        self.mark = true;
        self.pulse = 0.;
    }
    pub(super) fn restore_site(&mut self) {
        self.flight = Default::default();
        self.pan = false;
        self.orbit = false;
        self.stroke = None;
        self.lesson_camera();
        self.refresh();
    }
    pub(super) fn view_action(&mut self, b: Button) {
        match b {
            CameraNext if self.training.practiced => {
                let next = match self.view_step() {
                    Some(Move) => Closer,
                    Some(Closer) => Wider,
                    Some(Wider) => Rotate,
                    Some(Rotate) => Return,
                    _ => return,
                };
                self.flight = Default::default();
                self.pan = false;
                self.orbit = false;
                self.next_view(Some(next));
            }
            Play if self.view_step() == Some(Growing) && self.paused => {
                self.paused = false;
                self.hud = true;
            }
            ContinueSchool if self.view_step() == Some(CloseUp) => {
                self.restore_site();
                self.next_view(None);
                self.act(Tray(3));
                self.buttons.clear();
            }
            Turn(_) | Reset => self.lesson_camera_button(b),
            _ => {}
        }
    }
    pub(super) fn lesson_camera_button(&mut self, b: Button) {
        match b {
            Reset if self.road_view() => self.frame_road(),
            Reset => {
                self.release_focus();
                self.restore_site();
                if self.view_step() == Some(Return) {
                    self.next_view(Some(Focus));
                }
            }
            Turn(d) => {
                self.camera.yaw += d as f32 * std::f32::consts::FRAC_PI_4;
                self.actors = true;
                self.hud = true;
                if self.view_step() == Some(Rotate) {
                    self.training.practiced = true;
                }
            }
            _ => {}
        }
    }
    pub(super) fn view_key(&mut self, key: KeyCode) {
        use KeyCode::*;
        match key {
            KeyW | KeyA | KeyS | KeyD => {
                if self.fly_key(key, true) {
                    // Also move on a tap that begins and ends between redraws.
                    let before = self.camera.target;
                    self.fly(0.04);
                    self.view_moved(before, 0.);
                }
            }
            Equal | NumpadAdd => self.view_zoom(1.),
            Minus | NumpadSubtract => self.view_zoom(-1.),
            KeyQ => self.view_action(Turn(-1)),
            KeyE => self.view_action(Turn(1)),
            KeyG => self.view_action(Reset),
            Enter if self.training.practiced => self.view_action(CameraNext),
            Enter if self.view_step() == Some(CloseUp) => self.view_action(ContinueSchool),
            Enter | Space if self.view_step() == Some(Growing) => self.view_action(Play),
            Enter if self.view_step() == Some(Focus) => self.cottage_focus(true),
            _ => {}
        }
    }
    pub(super) fn view_zoom(&mut self, n: f32) {
        if n == 0. {
            return;
        }
        let before = self.zoom;
        self.zoom_by(n.clamp(-2., 2.));
        // A player can undo a zoom without losing credit for the exercise.
        if (self.view_step() == Some(Closer) && self.zoom < before)
            || (self.view_step() == Some(Wider) && self.zoom > before)
        {
            self.training.practiced = true;
            self.hud = true;
        }
    }
    pub(in crate::ford::meadow) fn view_moved(&mut self, before: V, dx: f32) {
        if (self.view_step() == Some(Move) && !self.orbit && self.camera.target != before)
            || (self.view_step() == Some(Rotate) && self.orbit && dx != 0.)
        {
            self.training.practiced = true;
            self.hud = true;
        }
    }
    // Camera controls stay available while guidance restricts town edits.
    pub(super) fn lesson_camera_event(&mut self, event: &WindowEvent) -> Option<bool> {
        use KeyCode::*;
        match event {
            WindowEvent::MouseWheel { delta, .. } => {
                let n = match delta {
                    MouseScrollDelta::LineDelta(_, n) => *n,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.,
                };
                self.view_zoom(n * self.sensitivity(true));
                Some(true)
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right | MouseButton::Middle,
                ..
            } => Some(false),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                let PhysicalKey::Code(k) = event.physical_key else {
                    return None;
                };
                let key = self.menu.translate(k)?;
                if matches!(
                    key,
                    KeyW | KeyA
                        | KeyS
                        | KeyD
                        | Equal
                        | NumpadAdd
                        | Minus
                        | NumpadSubtract
                        | KeyQ
                        | KeyE
                        | KeyG
                ) {
                    if !event.repeat {
                        self.view_key(key);
                    }
                    Some(true)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    pub(super) fn view_event(&mut self, event: &WindowEvent) -> bool {
        if let Some(handled) = self.lesson_camera_event(event) {
            return handled;
        }
        match event {
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                ..
            }
            | WindowEvent::Focused(_)
            | WindowEvent::CursorMoved { .. } => return false,
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                if let PhysicalKey::Code(k) = event.physical_key {
                    match k {
                        KeyCode::Escape => self.lesson_action(LeaveLesson),
                        KeyCode::F6 => self.coach_action(Coach::Replay),
                        _ => {
                            if let Some(key) = self.menu.translate(k) {
                                self.view_key(key);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        true
    }
    pub(in crate::ford::meadow) fn cottage_focus(&mut self, keyboard: bool) {
        if self.view_step() != Some(Focus) {
            return;
        }
        let id = self.city.root(focus_cottage());
        if !keyboard {
            let hit = self
                .facade()
                .or_else(|| self.hit().map(|i| self.city.surface_owner(i).unwrap_or(i)));
            if !hit.is_some_and(|i| self.city.root(i) == id) {
                return;
            }
            self.inspect_click(id);
            if self.flight.destination.is_none() {
                return;
            }
        } else {
            self.selected = Some(id);
            self.focus_property(id, false);
        }
        self.next_view(Some(CloseUp));
    }
}

pub(super) fn draw(g: &Meadow, c: &mut Canvas<Button>, step: ViewStep) {
    let pulse = if g.access.still {
        0.65
    } else {
        0.5 + 0.5 * (g.pulse * std::f32::consts::TAU).cos()
    };
    let mut active = Vec::new();
    let mut muted = Vec::new();
    for (r, b) in &mut c.buttons {
        if matches!((*b, step), (Turn(_), Rotate) | (Reset, Return)) {
            active.push(*r);
        } else if !matches!(*b, Button::Menu | Ignore | Turn(_) | Reset) {
            muted.push(*r);
            *b = Ignore;
        }
    }
    presentation::mute(g, c, &muted);
    for r in active {
        outline(c, r, pulse);
    }
    if step == Focus {
        let (x, y) = project(g, point(focus_cottage()));
        outline(c, [x - 19., y - 26., 38., 44.], pulse);
    }
    let i = step as usize;
    let (title, detail) = PROMPTS[i];
    let progress = match step {
        Growing => "LOCAL CARE    /    CLINIC".to_owned(),
        CloseUp => "CAMERA PRACTICE COMPLETE".to_owned(),
        _ => format!("EXPLORE YOUR SETTLEMENT    /    {} OF 6", i + 1),
    };
    c.panel([290., 64., 700., 112.], BG);
    c.rect([290., 64., 700. * (i + 1).min(6) as f32 / 6., 3.], GOLD);
    c.text(304., 78., 0, &progress, GOLD);
    c.text(304., 104., 2, title, WHITE);
    c.text(304., 143., 0, detail, GOLD);
    if g.training.practiced {
        c.button([808., 75., 168., 36.], "Continue   Enter", CameraNext, true);
        c.panel([460., 176., 360., 30.], BG);
        let tip = if matches!(step, Closer | Wider) {
            "Zoom either way until you are ready."
        } else {
            "Keep practicing until you are ready."
        };
        c.center(640., 185., 0, tip, WHITE);
    } else if step == CloseUp {
        c.button(
            [808., 75., 168., 36.],
            "Continue to school",
            ContinueSchool,
            true,
        );
    } else if step == Growing && g.paused {
        c.button([808., 75., 168., 36.], "Resume", Play, true);
    } else {
        let control = match step {
            Move => "W   A   S   D",
            Closer => "Wheel up or +",
            Wider => "Wheel down or -",
            Rotate => "Q or E",
            Return => "Reset or G",
            Focus => "Double-click",
            _ => "",
        };
        c.panel([808., 75., 168., 32.], BG);
        c.center(892., 84., 0, control, GOLD);
    }
    c.button(
        [808., 116., 168., 36.],
        "Exit tutorial   Esc",
        LeaveLesson,
        false,
    );
}
