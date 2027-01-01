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
    log_open: bool,
    events: std::collections::VecDeque<(u64, u16, &'static str)>,
    blockers: Vec<[V; 3]>,
    chase: Option<Chase>,
    saved: Option<(Camera, f32, f32, f32)>,
}

// Ray against both faces of each visible triangle. Hidden decks cannot
// shorten the orbit. Ignore a small skin around the subject's shoulders.
fn room_distance(faces: &[[V; 3]], eye: V, ray: V, mut limit: f32) -> f32 {
    for &[a, b, c] in faces {
        let u = b - a;
        let v = c - a;
        let h = ray.cross(v);
        let det = u.dot(h);
        if det.abs() < 1e-7 {
            continue;
        }
        let s = eye - a;
        let x = s.dot(h) / det;
        if !(0.0..=1.).contains(&x) {
            continue;
        }
        let q = s.cross(u);
        let y = ray.dot(q) / det;
        if y < 0. || x + y > 1. {
            continue;
        }
        let t = v.dot(q) / det;
        if t > 0.075 && t < limit + 0.07 {
            limit = (t - 0.07).max(0.115).min(limit);
        }
    }
    limit
}
#[test]
fn camera_retracts_at_indoor_walls_but_can_see_through_a_door() {
    let wall = [[
        V::new(-1., -1., 0.6),
        V::new(1., -1., 0.6),
        V::new(0., 1., 0.6),
    ]];
    assert!((room_distance(&wall, V::ZERO, V::Z, 1.) - 0.53).abs() < 0.001);
    assert_eq!(room_distance(&wall, V::X, V::Z, 1.), 1.);
    assert_eq!(room_distance(&wall, V::ZERO, -V::Z, 1.), 1.);
}
struct Chase {
    overhead: Camera,
    first: bool,
    hidden: bool,
    bob: bool,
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
    pub(super) fn first_person(&self) -> bool {
        self.observation.chase.as_ref().is_some_and(|c| c.first)
    }
    pub(super) fn toggle_camera_option(&mut self, key: KeyCode) -> bool {
        let Some(c) = &mut self.observation.chase else {
            return false;
        };
        match key {
            KeyCode::KeyL if !self.tour.active() => {
                self.observation.log_open = !self.observation.log_open
            }
            KeyCode::KeyV => c.hidden = !c.hidden,
            KeyCode::KeyB if c.first && !self.access.still => c.bob = !c.bob,
            _ => return false,
        }
        self.hud = true;
        true
    }
    pub(super) fn recenter_chase(&mut self) {
        if let Some(chase) = &mut self.observation.chase {
            chase.offset = 0.;
            chase.pitch = if chase.first { 0. } else { 0.25 };
            self.actors = true;
        }
    }
    pub(super) fn frame_tour(&mut self, angle: f32, pitch: f32, distance: f32) {
        if let Some(c) = &mut self.observation.chase {
            c.offset = angle;
            c.pitch = pitch;
            c.distance = distance;
        }
    }
    pub(super) fn switch_view(&mut self) {
        self.world = true;
        self.tour.stop();
        if let Some(chase) = self.observation.chase.as_mut().filter(|c| !c.first) {
            chase.first = true;
            self.recenter_chase();
            self.position_chase();
        } else if let Some(chase) = self.observation.chase.take() {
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
                first: false,
                hidden: false,
                bob: false,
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
        self.tour.manual();
        let factor = self.sensitivity(false);
        if let Some(chase) = &mut self.observation.chase {
            chase.offset += x * factor * 0.007;
            chase.pitch = (chase.pitch - y * factor * 0.005)
                .clamp(if chase.first { -1.2 } else { 0.04 }, 1.15);
            self.actors = true;
        }
    }
    pub(super) fn zoom_chase(&mut self, n: f32) {
        self.tour.manual();
        if let Some(chase) = &mut self.observation.chase {
            if chase.first {
                return;
            }
            chase.distance = (chase.distance * (-n * 0.14).exp()).clamp(0.85, 5.);
            self.actors = true;
        }
    }
    // Resolve against this frame's final crowd layout, including lane offsets.
    // Only keep triangles near the open building while a chase is active.
    // Reuse them until the shell, facing or selected floor changes.
    pub(super) fn cache_room(&mut self, m: &Mesh) {
        self.observation.blockers.clear();
        let Some(visit) = self
            .visit
            .filter(|_| self.close_view() && !self.first_person())
        else {
            return;
        };
        let origin = point(visit.site);
        let radius = if let Some(plot) = self.city.world.plots.get(&visit.site) {
            2. * f32::from(plot.width.max(plot.depth)) + 1.
        } else {
            8.
        };
        for t in m.0.as_chunks::<3>().0 {
            if (t[0][0] - origin.x).abs() < radius && (t[0][2] - origin.z).abs() < radius {
                self.observation
                    .blockers
                    .push(t.map(|v| V::new(v[0], v[1], v[2])));
            }
        }
    }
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
        let inside = self.visit.map_or(0., |v| v.progress);
        let pitch = chase.pitch + inside * if chase.first { 0.12 } else { 0.26 };
        let (s, c) = yaw.sin_cos();
        let (h, v) = pitch.sin_cos();
        let back = V::new(s * v, h, c * v);
        if chase.first {
            // The engine orbits a target. Put that target one unit down the sightline.
            let lift = if chase.bob
                && !self.access.still
                && self
                    .city
                    .world
                    .economy
                    .residents
                    .get(&w.id)
                    .is_some_and(|r| r.at != r.next)
            {
                0.008 * (self.time() * 1.24 * std::f32::consts::TAU * 2.).cos()
            } else {
                0.
            };
            let mut eye = w.feet + V::Y * (w.eyes + lift);
            if self.visit.is_some_and(|v| v.action == "Sleeping") {
                eye -= w.facing * 0.31 * inside;
            }
            self.camera = Camera {
                target: eye - back,
                yaw,
                pitch,
                radius: 1.,
            };
            self.zoom = 1.;
            return;
        }
        let target = w.feet + V::Y * w.eyes * 0.85;
        let blend = chase.blend;
        let mut radius = chase.distance.min(2.15 - inside * 0.92);
        for i in 1..=(radius * 20.).ceil() as usize {
            let t = i as f32 * 0.05;
            if inside == 0. && self.obstructed(target + back * t, w.layer) {
                radius = (t - 0.16).max(0.24);
                break;
            }
        }
        if inside > 0. {
            radius = room_distance(&self.observation.blockers, target, back, radius);
        }
        // Retract immediately at an obstacle, ease back when it clears.
        if radius > self.camera.radius {
            radius = self.camera.radius + (radius - self.camera.radius) * blend;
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
        self.access.immersive = false;
        self.release_focus();
        self.observation.events.clear();
        self.observation.saved = Some((self.camera, self.zoom, self.flight.y, self.flight.goal));
        self.flight.held = [false; 6];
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
            if self.close_view() {
                self.orbit = false;
                self.pan = false;
            }
            self.visit = None;
            self.checkout = None;
            self.tour.stop();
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
        self.update_visit(id, dt);
        let day = self.city.day();
        let action = self.city.daily_action(id);
        let events = &mut self.observation.events;
        if events
            .back()
            .is_none_or(|&(d, _, a)| d != day || a != action)
        {
            if events.len() == 8 {
                events.pop_front();
            }
            events.push_back((day, self.city.minute(), action));
            self.hud = true;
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
        g.city.daily_action(id).into(),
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
    ribbon::frame(c, [x - 14., 86., 338., 368.]);
    let [identity, _, _] = city.resident_profile(id).unwrap();
    let destination = if let Some(t) = r.target {
        let prefix = if r.blocked {
            "No route"
        } else if r.at == r.next && city.door(t).or_else(|| city.service_road(t)) == Some(r.at) {
            "At"
        } else {
            "To"
        };
        format!("{prefix}  {}", city.street_address(t))
    } else if let Some(hours) = city.working_hours(id) {
        format!(
            "Shift  {:02}:{:02} - {:02}:{:02}",
            hours.start / 60,
            hours.start % 60,
            hours.end / 60,
            hours.end % 60
        )
    } else if city.door(r.home) == Some(r.at) {
        let bed = city
            .world
            .economy
            .residents
            .range(..=id)
            .filter(|(_, other)| other.home == r.home)
            .count();
        if bed > city.household_room(r.home) as usize {
            "Home  /  Needs a permanent bed".into()
        } else {
            format!("Home  /  Bed {bed}")
        }
    } else {
        "No current destination".into()
    };
    for (i, line) in [
        city.resident_name(id),
        identity,
        city.workplace_label(id),
        city.daily_action(id).to_string(),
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
        [x, 345., 150., 36.],
        "Third person   F4",
        Button::Observe,
        false,
    );
    c.button(
        [x + 158., 345., 150., 36.],
        "First person",
        Button::Eyes,
        false,
    );
    let starred = city.world.journals.favorites.contains(&id);
    c.button(
        [x, 390., 150., 36.],
        if starred { "Favorited" } else { "Favorite" },
        Button::People(people::Action::Star(id)),
        starred,
    );
    c.button(
        [x + 158., 390., 150., 36.],
        "Family",
        Button::People(people::Action::Kin(id)),
        false,
    );
    true
}

pub(super) fn compact(c: &mut Canvas<Button>, g: &Meadow) {
    let Some(id) = g.observation.selected else {
        return;
    };
    let hidden = g.observation.chase.as_ref().is_some_and(|c| c.hidden);
    if g.tour.active() {
        return cinema::controls(c, g, id, hidden);
    }
    if hidden {
        return;
    }
    let m = g.city.minute();
    ribbon::frame(c, [178., 624., 924., 74.]);
    c.fitted(194., 635., 290., 0, &g.city.resident_name(id), GOLD);
    c.fitted(
        194.,
        661.,
        290.,
        0,
        g.visit
            .map_or_else(|| g.city.daily_action(id), |v| v.action),
        WHITE,
    );
    c.text(
        501.,
        635.,
        0,
        &format!("Day {}   {:02}:{:02}", g.city.day(), m / 60, m % 60),
        SOFT,
    );
    c.text(501., 661., 0, "Drag look   L Log", SOFT);
    if g.observation.log_open {
        let rows = &g.observation.events;
        let top = 569. - rows.len() as f32 * 24.;
        ribbon::frame(c, [18., top, 332., 43. + rows.len() as f32 * 24.]);
        c.text(34., top + 12., 0, "Recent activity    L close", GOLD);
        for (index, &(day, minute, action)) in rows.iter().rev().enumerate() {
            let y = top + 37. + index as f32 * 24.;
            let when = if day == g.city.day() {
                format!("{:02}:{:02}", minute / 60, minute % 60)
            } else {
                format!("D{day}")
            };
            c.fitted(34., y, 60., 0, &when, SOFT);
            c.fitted(
                98.,
                y,
                239.,
                0,
                action,
                if index == 0 { GOLD } else { WHITE },
            );
        }
    }
    c.button(
        [690., 642., 100., 36.],
        if g.paused { "Resume" } else { "Pause" },
        Button::Play,
        false,
    );
    c.button(
        [800., 642., 155., 36.],
        if g.first_person() {
            "Overhead   F4"
        } else {
            "First person   F4"
        },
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
mod tests;
