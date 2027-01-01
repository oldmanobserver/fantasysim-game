//! Transient observation data. Only walkers actually drawn get a hit target.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub(super) struct Walker {
    pub id: u64,
    pub layer: Id,
    pub feet: V,
    pub eyes: f32,
    pub facing: V,
}
#[derive(Default)]
pub(super) struct State {
    pub walkers: RefCell<Vec<Walker>>,
    pub selected: Option<u64>,
    pub hover: Option<u64>,
    click: Option<(u64, std::time::Instant)>,
    chase: Option<Chase>,
    saved: Option<(Camera, f32, f32, f32)>,
}

struct Chase {
    overhead: Camera,
    distance: f32,
    heading: f32,
    offset: f32,
    pitch: f32,
    blend: f32,
}

impl Meadow {
    pub(super) fn close_view(&self) -> bool {
        self.observation.chase.is_some()
    }
    pub(super) fn switch_view(&mut self) {
        if let Some(chase) = self.observation.chase.take() {
            self.camera = chase.overhead;
            self.zoom = self.camera.radius;
        } else if let Some(id) = self.observation.selected {
            if !self.observing() {
                self.start_observing(id)
            }
            if !self.observing() {
                return;
            }
            let mut overhead = self.camera;
            overhead.radius = self.zoom;
            self.observation.chase = Some(Chase {
                overhead,
                distance: 2.15,
                heading: self.camera.yaw,
                offset: 0.,
                pitch: 0.25,
                blend: 1.,
            });
            self.position_chase();
        }
        self.actors = true;
        self.hud = true;
        self.mark = true;
    }
    pub(super) fn turn_chase(&mut self, x: f32, y: f32) {
        let factor = self.sensitivity(false);
        if let Some(chase) = &mut self.observation.chase {
            chase.offset += x * factor * 0.007;
            chase.pitch = (chase.pitch - y * factor * 0.005).clamp(0.04, 1.15);
            self.actors = true;
        }
    }
    pub(super) fn zoom_chase(&mut self, n: f32) {
        if let Some(chase) = &mut self.observation.chase {
            chase.distance = (chase.distance * (-n * 0.14).exp()).clamp(0.85, 5.);
            self.actors = true;
        }
    }
    // Resolve against this frame's final crowd layout, including lane offsets.
    pub(super) fn position_chase(&mut self) {
        let Some(chase) = &mut self.observation.chase else {
            return;
        };
        let walkers = self.observation.walkers.borrow();
        let Some(w) = walkers
            .iter()
            .find(|w| Some(w.id) == self.observation.selected)
        else {
            return;
        };
        let desired = (-w.facing.x).atan2(-w.facing.z);
        let delta = desired - chase.heading;
        chase.heading += delta.sin().atan2(delta.cos()) * chase.blend;
        let yaw = chase.heading + chase.offset;
        let pitch = chase.pitch;
        let (s, c) = yaw.sin_cos();
        let (h, v) = pitch.sin_cos();
        let back = V::new(s * v, h, c * v);
        let target = w.feet + V::Y * w.eyes * 0.85;
        let mut radius = chase.distance;
        for i in 1..=(radius * 20.).ceil() as usize {
            let t = i as f32 * 0.05;
            if self.obstructed(target + back * t, w.layer) {
                radius = (t - 0.16).max(0.24);
                break;
            }
        }
        // Retract immediately at an obstacle, ease back when it clears.
        if radius > self.camera.radius {
            radius = self.camera.radius
                + (radius - self.camera.radius) * self.observation.chase.as_ref().unwrap().blend;
        }
        self.camera = Camera {
            target,
            yaw,
            pitch,
            radius,
        };
        self.zoom = radius;
    }

    pub(super) fn observing(&self) -> bool {
        self.observation.saved.is_some()
    }
    pub(super) fn start_observing(&mut self, id: u64) {
        if !self.city.world.economy.residents.contains_key(&id) {
            return;
        }
        self.release_focus();
        self.observation.saved = Some((self.camera, self.zoom, self.flight.y, self.flight.goal));
        self.observation.click = None;
        self.observation.selected = Some(id);
        self.follow = Some(Focus::Person(id));
        self.zoom = self.zoom.clamp(4., 12.);
        self.camera.pitch = self.camera.pitch.max(0.46);
        self.hud = true;
        self.actors = true;
        self.mark = true;
    }
    pub(super) fn finish_observing(&mut self, restore: bool) {
        if let Some((camera, zoom, y, goal)) = self.observation.saved.take() {
            self.observation.chase = None;
            if restore {
                self.camera = camera;
                self.zoom = zoom;
                self.flight.y = y;
                self.flight.goal = goal;
            }
            self.follow = None;
            self.observation.selected = None;
            self.hud = true;
            self.actors = true;
            self.mark = true;
        }
    }
    pub(super) fn track_walker(&mut self, dt: f32) {
        let Some(id) = self.observation.selected else {
            self.finish_observing(true);
            return;
        };
        if self.follow != Some(Focus::Person(id)) {
            self.finish_observing(false);
            return;
        }
        let Some(r) = self
            .city
            .world
            .economy
            .residents
            .get(&id)
            .filter(|r| r.at < SIZE && r.next < SIZE)
        else {
            self.finish_observing(true);
            self.message = "Resident no longer available".into();
            return;
        };
        let y = height(floor(r.at)) + (height(floor(r.next)) - height(floor(r.at))) * self.clock;
        self.flight.goal = y;
        self.flight.y = y;
        if let Some(chase) = &mut self.observation.chase {
            chase.blend = if self.access.still {
                1.
            } else {
                1. - (-10. * dt).exp()
            };
            return;
        }
        let p = self
            .observation
            .walkers
            .borrow()
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.feet)
            .unwrap_or_else(|| view::travel(self, r.at, r.next, self.clock, false));
        let target =
            p + V::Y * (0.2 - y - self.relief.rise(p) * (1. - y.abs() / 3.7).clamp(0., 1.));
        let blend = if self.access.still || self.camera.target.distance_squared(target) > 100. {
            1.
        } else {
            1. - (-15. * dt).exp()
        };
        self.camera.target = self.camera.target.lerp(target, blend);
        self.mark = true;
    }
    fn inspecting_walkers(&self) -> bool {
        !self.close_view()
            && self.tool == Inspect
            && self.tray == 0
            && !self.guided()
            && !self.in_district
            && ribbon::standard(self)
            && self.build.is_none()
            && self.facility.is_none()
            && self.estate.is_none()
            && !self.menu_open()
    }
    // Walk the sight line through the same lot footprints used for facade picking.
    fn obstructed(&self, p: V, layer: Id) -> bool {
        let coord = |v: f32| ((v + SIDE as f32) * 0.5).floor() as i32;
        let Some(i) = tile(coord(p.x), coord(p.z)) else {
            return false;
        };
        let id = i + layer * PLANE;
        let base = if layer == 0 {
            self.relief.rise(p)
        } else {
            height(layer)
        } + 0.55;
        if p.y < base {
            return true;
        }
        let d = (point(id) - p).abs();
        if self.city.world.strata.trees.contains(&id) && d.x.max(d.z) < 0.48 && p.y < base + 3. {
            return true;
        }
        p.y < base + 2.2
            && d.x.max(d.z) < 0.88
            && !self.hidden.contains(&id)
            && self
                .city
                .world
                .lots
                .get(&id)
                .is_some_and(|lot| lot.built() && !lot.kind.road())
    }
    pub(super) fn pick_walker(&self) -> Option<u64> {
        if !self.inspecting_walkers() || self.pan || self.orbit {
            return None;
        }
        let (eye, ray) = self.pointer_ray()?;
        let ray = ray.normalize();
        let level = self.reading_floor();
        let mut nearest = 55.;
        let mut person = None;
        for w in self
            .observation
            .walkers
            .borrow()
            .iter()
            .filter(|w| w.layer == level)
        {
            let mid = w.feet + V::Y * w.eyes * 0.55 - eye;
            let t = mid.dot(ray);
            if t < 0.08 || t >= nearest {
                continue;
            }
            let radius = (0.28 * w.eyes).max(t * 0.005);
            let d = mid - ray * t;
            if d.length_squared() > (w.eyes + radius).powi(2) {
                continue;
            }
            // Closest point on a vertical capsule, even at steep camera angles.
            let y = (-d.y / (1. - ray.y * ray.y).max(0.0001)).clamp(-0.4 * w.eyes, 0.46 * w.eyes);
            if (d + (V::Y - ray * ray.y) * y).length_squared() <= radius * radius {
                nearest = t;
                person = Some(w.id);
            }
        }
        let id = person?;
        if !self.city.world.economy.residents.contains_key(&id) {
            return None;
        }
        (!(1..(nearest * 6.) as i32).any(|i| self.obstructed(eye + ray * (i as f32 / 6.), level)))
            .then_some(id)
    }
    pub(super) fn update_walker_hover(&mut self) {
        let next = self.pick_walker();
        self.mark |= next != self.observation.hover;
        self.hud |= next != self.observation.hover;
        self.observation.hover = next;
    }
    pub(super) fn select_walker(&mut self, id: u64) {
        let now = std::time::Instant::now();
        if self.observation.selected == Some(id)
            && self
                .observation
                .click
                .is_some_and(|(last, at)| last == id && now.duration_since(at).as_millis() < 450)
        {
            self.start_observing(id);
            return;
        }
        self.finish_observing(false);
        self.observation.click = Some((id, now));
        self.access.immersive = false;
        self.release_focus();
        self.selected = None;
        self.observation.selected = Some(id);
        self.message.clear();
        self.hud = true;
        self.actors = true;
    }
}

pub(super) fn tooltip(c: &mut Canvas<Button>, g: &Meadow) {
    let Some(id) = g
        .observation
        .hover
        .filter(|id| g.city.world.economy.residents.contains_key(id))
    else {
        return;
    };
    let (mx, my) = g.cursor;
    let x = (mx + 16.).clamp(8., 980.);
    let y = if my > 130. { my - 78. } else { my + 22. };
    c.panel([x, y, 288., 68.], BG);
    for (i, line) in [
        g.city.resident_name(id),
        g.city.workplace_label(id),
        g.city.activity(id).into(),
    ]
    .iter()
    .enumerate()
    {
        c.fitted(
            x + 10.,
            y + 5. + i as f32 * 19.,
            268.,
            0,
            line,
            [GOLD, WHITE, SOFT][i],
        );
    }
    for s in [-1., 1.] {
        c.rect([mx + s * 9. - 1., my - 5., 2., 10.], GOLD);
    }
}
pub(super) fn card(c: &mut Canvas<Button>, g: &Meadow) -> bool {
    let city = &g.city;
    let Some((id, r)) = g
        .observation
        .selected
        .filter(|_| g.inspecting_walkers())
        .and_then(|id| Some((id, city.world.economy.residents.get(&id)?)))
    else {
        return false;
    };
    let x = 930.;
    ribbon::frame(c, [x - 14., 86., 338., 320.]);
    let [identity, _, _] = city.resident_profile(id).unwrap();
    let destination = r
        .target
        .map(|t| format!("To  {}", city.street_address(t)))
        .unwrap_or_else(|| "No current destination".into());
    for (i, line) in [
        city.resident_name(id),
        identity,
        city.workplace_label(id),
        city.activity(id).to_string(),
        destination,
        format!("Home  {}", city.street_address(r.home)),
    ]
    .iter()
    .enumerate()
    {
        c.fitted(
            x,
            100. + i as f32 * 24.,
            309.,
            0,
            line,
            match i {
                0 | 3 => GOLD,
                1 | 4 => SOFT,
                _ => WHITE,
            },
        );
    }
    let f = Focus::Person(id);
    c.button(
        [x, 255., 150., 36.],
        if g.follow == Some(f) {
            "Stop following"
        } else {
            "Follow resident"
        },
        Button::Follow(f),
        g.follow == Some(f),
    );
    c.button(
        [x + 158., 255., 150., 36.],
        "Journal",
        Button::Journal(id),
        false,
    );
    c.button([x, 300., 150., 36.], "Home", Button::Locate(r.home), false);
    if let Some(site) = city.workplace_site(id) {
        c.button(
            [x + 158., 300., 150., 36.],
            "Workplace",
            Button::Locate(site),
            false,
        );
    }
    c.button(
        [x, 345., 308., 36.],
        "Third person   F4",
        Button::Observe,
        false,
    );
    true
}

pub(super) fn compact(c: &mut Canvas<Button>, g: &Meadow) {
    let Some(id) = g.observation.selected else {
        return;
    };
    let m = g.city.minute();
    ribbon::frame(c, [178., 624., 924., 74.]);
    c.fitted(194., 635., 290., 0, &g.city.resident_name(id), GOLD);
    c.fitted(194., 661., 290., 0, g.city.activity(id), WHITE);
    c.text(
        501.,
        635.,
        0,
        &format!("Day {}   {:02}:{:02}", g.city.day(), m / 60, m % 60),
        SOFT,
    );
    c.text(501., 661., 0, "Middle drag to orbit", SOFT);
    c.button(
        [690., 642., 100., 36.],
        if g.paused { "Resume" } else { "Pause" },
        Button::Play,
        false,
    );
    c.button(
        [800., 642., 155., 36.],
        "Overhead   F4",
        Button::Observe,
        false,
    );
    c.button(
        [965., 642., 120., 36.],
        "Exit   Esc",
        Button::Follow(Focus::Person(id)),
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn street() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        g.capture("vale_faces");
        g.access.immersive = false;
        g.tool = Inspect;
        g.size = (1280, 720);
        g.cursor = (640., 360.);
        view::world_people(&mut g);
        g
    }
    #[test]
    fn chase_shortens_before_a_tree() {
        let mut g = street();
        let id = g.pick_walker().unwrap();
        let cell = tile(50, 48).unwrap();
        g.city.world.strata.trees.insert(cell);
        let mut feet = point(cell) + V::Z * 1.6;
        feet.y += g.relief.rise(feet);
        *g.observation.walkers.get_mut() = vec![Walker {
            id,
            feet,
            layer: 0,
            eyes: 0.5,
            facing: V::Z,
        }];
        g.select_walker(id);
        g.switch_view();
        assert!(g.camera.radius < 1.4);
        assert!(g.camera.radius >= 0.24);
    }
    #[test]
    fn chase_uses_displayed_pose_and_independent_orbit() {
        let mut g = street();
        let id = g.pick_walker().unwrap();
        g.select_walker(id);
        g.act(Button::Observe);
        assert!(g.close_view());
        let w = *g
            .observation
            .walkers
            .borrow()
            .iter()
            .find(|w| w.id == id)
            .unwrap();
        assert!(g.camera.target.distance(w.feet + V::Y * w.eyes * 0.85) < 0.001);
        let yaw = g.camera.yaw;
        g.orbit = true;
        g.drag_view(50., 0.);
        g.zoom_by(2.);
        g.position_chase();
        assert!(g.camera.radius < 2.15 && (g.camera.yaw - yaw).abs() > 0.01);
        g.switch_view();
        assert!(!g.close_view() && g.observing());
    }
    #[test]
    fn double_click_tracks_and_restores_while_paused() {
        let mut g = street();
        g.paused = true;
        let before = g.camera;
        let ticks = g.city.world.ticks;
        g.left_button(true);
        let id = g.observation.selected.unwrap();
        g.left_button(false);
        g.left_button(true);
        assert!(g.observing() && g.follow == Some(Focus::Person(id)));
        for _ in 0..20 {
            g.tick(0.05);
        }
        assert_eq!(ticks, g.city.world.ticks);
        assert!(g.camera.radius > 3.9);
        g.act(Button::Follow(Focus::Person(id)));
        assert!(!g.observing() && g.follow.is_none());
        assert_eq!(g.camera.target, before.target);
        assert_eq!(g.camera.radius, before.radius);
    }
    #[test]
    fn pick_visible_walker_before_road_and_respect_ui() {
        let mut g = street();
        let id = g.pick_walker().expect("street portrait");
        g.left_button(true);
        assert_eq!(g.observation.selected, Some(id));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| *b == Button::Journal(id)));
        g.cursor = (950., 270.);
        assert!(g.pick_walker().is_none());
        g.act(Button::Tool(Road));
        assert!(g.observation.selected.is_none());
        assert!(g.pick_walker().is_none());
    }
}
