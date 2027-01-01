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
}
#[derive(Default)]
pub(super) struct State {
    pub walkers: RefCell<Vec<Walker>>,
    pub selected: Option<u64>,
    pub hover: Option<u64>,
}

impl Meadow {
    fn inspecting_walkers(&self) -> bool {
        self.tool == Inspect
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
    ribbon::frame(c, [x - 14., 86., 338., 270.]);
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
    true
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
