//! The construction floor stays independent of the continuously moving camera.
use super::*;

pub(super) fn height(level: Id) -> f32 {
    match level {
        1 => -8.,
        2 => view::HEIGHT,
        3 => 3.7,
        _ => 0.,
    }
}
#[derive(Default)]
pub(super) struct Flight {
    pub(super) y: f32,
    pub(super) goal: f32,
    pub(super) destination: Option<V>,
    pub(super) held: [bool; 6],
    click: Option<(Id, std::time::Instant)>,
    pub(super) anchor: Option<(V, f32)>,
    pub(super) interior: Option<(Id, i32)>,
}
impl Meadow {
    pub(super) fn elevation(&self) -> f32 {
        self.flight.y + self.climb * (view::HEIGHT + 1.25 - self.camera.target.y - self.flight.y)
    }
    pub(super) fn reading_floor(&self) -> Id {
        if self.in_district {
            return 0;
        }
        if self.tool != Inspect
            || self.build.is_some()
            || self.facility.is_some()
            || self.estate.is_some()
            || self.tray != 0
            || self.guided()
        {
            return self.layer;
        }
        match self.elevation() {
            y if y < -1. => 1,
            y if y >= 5.7 => 2,
            y if y >= 2.6 => 3,
            _ => 0,
        }
    }
    pub(super) fn release_focus(&mut self) {
        self.finder.clear_focus();
        self.region.tracking = false;
        self.region.freight = None;
        self.region.household = None;
        self.follow = None;
        self.flight.destination = None;
        self.flight.anchor = None;
        self.flight.click = None;
        if self.climb > 0. {
            self.flight.y = self.elevation();
            self.flight.goal = self.flight.y;
            self.climb = 0.;
        }
        self.treetop = None;
        self.center_tree = false;
    }
    pub(super) fn change_height(&mut self, step: i8) {
        self.release_focus();
        let old = self.flight.goal;
        self.flight.goal = if step == 0 {
            0.
        } else {
            (old + 2. * f32::from(step)).clamp(-8., 14.)
        };
        self.hud = true;
    }
    /// A deep garden can extend well beyond the rear wall. Aim at the
    /// actual dwelling, including on elevated and underground plots.
    pub(super) fn room_center(&self, root: Id, lot_center: V) -> V {
        let Some(plot) = self.city.world.plots.get(&root).filter(|_| {
            self.city
                .world
                .lots
                .get(&root)
                .is_some_and(|l| l.kind == Homes)
        }) else {
            return lot_center;
        };
        let front = (point(plot.front) - point(root)) * 0.5;
        let space = view::interior::home::footprint(plot.width as f32, plot.depth as f32);
        lot_center + front * (plot.depth as f32 - 1. + space.center)
    }
    pub(super) fn home_zoom_extra(&self, root: Id) -> f32 {
        self.city
            .world
            .plots
            .get(&root)
            .filter(|_| {
                self.city
                    .world
                    .lots
                    .get(&root)
                    .is_some_and(|l| l.kind == Homes)
            })
            .map_or(0., |p| {
                f32::from(p.width.min(p.depth).saturating_sub(3).min(2)) * 1.65
            })
    }
    pub(super) fn focus_property(&mut self, id: Id, visit: bool) {
        self.floors = Default::default();
        self.release_focus();
        let layer = floor(id);
        let root = self
            .city
            .service_at(id)
            .or_else(|| self.city.estate_at(id))
            .unwrap_or_else(|| self.city.root(id));
        let cells = if let Some(s) = self.city.world.services.sites.get(&root) {
            s.kind.cells(root).unwrap_or_default()
        } else {
            self.city.property(root)
        };
        let mut center = if cells.is_empty() {
            point(root)
        } else {
            cells.iter().map(|&i| point(i)).sum::<V>() / cells.len() as f32
        };
        if !visit {
            center = self.room_center(root, center);
        }
        self.flight.destination = Some(center + V::Y * 0.53);
        self.flight.goal = height(layer);
        self.zoom = if visit {
            10. + cells.len().min(10) as f32 * 0.65
        } else if cells.len() <= 4 {
            5.2
        } else {
            6.8 + self.home_zoom_extra(root)
        };

        self.actors = true;
        self.mark = true;
        self.hud = true;
    }
    pub(super) fn visit_site(&mut self, level: Id) {
        if level == 0 {
            self.change_height(0);
            return;
        }
        let near = self.camera.target;
        let target = self
            .city
            .organic_focus(level)
            .and_then(|landing| {
                self.city
                    .world
                    .plots
                    .iter()
                    .find(|(_, p)| p.front == landing)
                    .map(|(&id, _)| id)
                    .or(Some(landing))
            })
            .or_else(|| {
                self.city
                    .world
                    .strata
                    .terrain
                    .range(level * PLANE..(level + 1) * PLANE)
                    .min_by(|&&a, &&b| {
                        point(a)
                            .distance_squared(near)
                            .total_cmp(&point(b).distance_squared(near))
                    })
                    .copied()
            });
        if let Some(id) = target {
            self.act(Button::Tool(Inspect));
            self.focus_property(id, true);
            self.selected = None;
        } else {
            self.release_focus();
            self.flight.goal = height(level);
            self.message = "No sites yet at this elevation.".into();
        }
        self.hud = true;
    }
    // Only pick facades on a click. A construction stroke always uses its plane.
    pub(super) fn facade(&self) -> Option<Id> {
        let (eye, ray) = self.pointer_ray()?;
        let level = self.reading_floor();
        let mut nearest = f32::INFINITY;
        let mut hit = None;
        for (&id, lot) in &self.city.world.lots {
            if !(floor(id) == level || (level >= 2 && floor(id) == 0))
                || !lot.built()
                || lot.kind.road()
            {
                continue;
            }
            let base = point(id);
            let rise = if floor(id) == 0 {
                self.relief.rise(base)
            } else {
                height(level)
            };
            let center = base + V::Y * (rise + 1.1);
            let half = V::new(0.85, 1.1, 0.85);
            let a = (center - half - eye) / ray;
            let b = (center + half - eye) / ray;
            let t = a.min(b).max_element();
            if t >= 0. && t <= a.max(b).min_element() && t < nearest {
                nearest = t;
                hit = Some(id);
            }
        }
        hit
    }
    pub(super) fn inspect_click(&mut self, id: Id) {
        let root = self
            .city
            .service_at(id)
            .or_else(|| self.city.estate_at(id))
            .unwrap_or_else(|| self.city.root(id));
        let now = std::time::Instant::now();
        let double = self
            .flight
            .click
            .is_some_and(|(last, at)| last == root && now.duration_since(at).as_millis() < 450);
        self.follow = None;
        self.resident_index = 0;
        self.selected = Some(root);
        if double {
            self.focus_property(root, false)
        } else {
            self.flight.click = Some((root, now))
        }
    }
    pub(super) fn fly_key(&mut self, k: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        let Some(i) = [KeyW, KeyS, KeyA, KeyD, KeyR, KeyF]
            .iter()
            .position(|&a| a == k)
        else {
            return false;
        };
        self.flight.held[i] = down;
        if down {
            self.release_focus();
            // A single tap should work even when both events arrive between frames.
            if i >= 4 {
                self.flight.goal =
                    (self.flight.goal + if i == 4 { 0.35 } else { -0.35 }).clamp(-8., 14.)
            }
        }
        true
    }
    pub(super) fn fly(&mut self, dt: f32) -> bool {
        let t = 1. - (-10. * dt).exp();
        let held = self.flight.held;
        let axis = |a: usize, b: usize| f32::from(held[a] as u8) - f32::from(held[b] as u8);
        let (s, c) = self.camera.yaw.sin_cos();
        let mut moving = false;
        if held.iter().any(|&v| v) {
            let right = V::new(c, 0., -s);
            let forward = V::new(-s, 0., -c);
            self.camera.target += (forward * axis(0, 1) + right * axis(3, 2)).normalize_or_zero()
                * dt
                * (self.camera.radius * 0.76).clamp(5., 54.);
            self.flight.goal = (self.flight.goal + axis(4, 5) * dt * 7.).clamp(-8., 14.);
            if held[..4].iter().any(|&v| v) {
                self.cross_ward();
            }
            moving = true
        }
        if let Some(dest) = self.flight.destination {
            let pitch = self.camera.pitch.clamp(0.5, 0.97) - self.camera.pitch;
            self.camera.pitch += pitch * t;
            let delta = dest - self.camera.target;
            self.camera.target += delta * t;
            if delta.length_squared() < 0.00001 && pitch.abs() < 0.001 {
                self.camera.target = dest;
                self.flight.destination = None;
            }
            moving = true;
        }
        let d = self.flight.goal - self.flight.y;
        if d.abs() > 0.0001 {
            self.flight.y += d * t;
            moving = true
        } else {
            self.flight.y = self.flight.goal
        }
        self.camera.target.x = self.camera.target.x.clamp(-228., 228.);
        self.camera.target.z = self.camera.target.z.clamp(-158., 124.);
        if moving {
            self.hud = true
        }
        moving
    }
    pub(super) fn zoom_anchor(&mut self, old: f32) {
        if let Some((p, remaining)) = self.flight.anchor {
            let factor = ((old - self.camera.radius) / remaining).clamp(0., 1.);
            self.camera.target += (p - self.camera.target) * V::new(1., 0., 1.) * factor;
            let left = remaining - (old - self.camera.radius);
            self.flight.anchor = (left.abs() > 0.01).then_some((p, left));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Meadow {
        Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]))
    }

    #[test]
    fn free_flight_crosses_ground_without_moving_the_build_plane() {
        let mut g = town();
        let before = g.city.encode().unwrap();
        g.act(Button::Level(2));
        g.act(Button::Tool(Homes));
        g.fly_key(KeyCode::KeyF, true);
        let mut intermediate = false;
        for _ in 0..160 {
            g.fly(0.02);
            intermediate |= (-6.0..-2.0).contains(&g.elevation());
        }
        g.fly_key(KeyCode::KeyF, false);
        assert!(intermediate && g.elevation() < -7.99);
        g.fly_key(KeyCode::KeyR, true);
        for _ in 0..220 {
            g.fly(0.02);
        }
        g.fly_key(KeyCode::KeyR, false);
        assert!(g.elevation() > 13.99);
        assert_eq!(g.reading_floor(), 2);
        g.change_height(0);
        g.fly(1.);
        assert!(g.elevation().abs() < 0.01);
        assert_eq!(g.layer, 2);
        assert_eq!(g.city.encode().unwrap(), before);
    }

    #[test]
    fn wheel_focus_hands_off_to_manual_flight_without_a_jump() {
        let mut g = town();
        g.climb = 1.;
        let prior = g.surface_camera().target;
        g.fly_key(KeyCode::KeyF, true);
        assert!(prior.distance(g.surface_camera().target) < 0.001);
        g.fly(0.016);
        let drop = prior.y - g.surface_camera().target.y;
        assert!(drop > 0. && drop < 0.2);
        g.fly_key(KeyCode::KeyF, false);
        let p = tile(45, 46).unwrap();
        g.inspect_click(p);
        assert!(g.flight.destination.is_none());
        g.inspect_click(p);
        assert!(g.flight.destination.is_some());
        g.fly_key(KeyCode::KeyW, true);
        assert!(g.flight.destination.is_none());
    }
}
