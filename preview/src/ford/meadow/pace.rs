//! Desktop scheduling. Rendering and the next simulation edge have separate
//! deadlines. Only one owner advances the city, including under a low FPS cap.
use super::*;
use std::time::{Duration, Instant};
impl Meadow {
    pub(crate) fn step_due(&self, base: Instant) -> Option<Instant> {
        if self.paused
            || self.menu_open()
            || self.in_district
            || self.regional_selection.is_some()
            || self.speed == 0
        {
            return None;
        }
        Some(base + Duration::from_secs_f32(((1. - self.clock) / self.speed as f32).max(0.000001)))
    }
}
#[test]
fn capped_view_advances_the_same_city() {
    let mut m = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    m.paused = false;
    m.speed = 4;
    let now = Instant::now();
    let mut reference = m.city.clone();
    for _ in 0..4 {
        let delta = m.step_due(now).unwrap() - now;
        assert_eq!(delta, Duration::from_millis(250));
        m.tick(delta.as_secs_f32());
        reference.step();
        assert_eq!(m.city.encode().unwrap(), reference.encode().unwrap());
    }
    m.paused = true;
    assert!(m.step_due(now).is_none());
}
impl Meadow {
    pub(crate) fn frame_state(&self) -> (Camera, f32, f32) {
        (self.surface_camera(), self.hour(), self.time())
    }
}
#[test]
fn snapshot_survives_another_step() {
    let mut m = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let (camera, _, tick) = m.frame_state();
    m.city.step();
    m.camera.radius += 2.;
    assert_eq!(tick + 1., m.time());
    assert_ne!(camera.radius, m.surface_camera().radius);
}
impl Meadow {
    pub(super) fn flush_pick(&mut self) {
        if !std::mem::take(&mut self.pick_pending) {
            return;
        }
        let h = self.hit();
        if let Some(id) = h {
            self.road_sample(id);
        }
        if h != self.hover {
            self.mark = true;
            self.hover = h;
            self.hud |= self.stroke.is_some() || matches!(self.tray, 3 | 7);
        }
    }
}
#[test]
fn final_drag_pick_uses_last_camera() {
    let mut m = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    m.pick_pending = true;
    m.pan = true;
    m.drag_view(12., 23.);
    m.drag_view(20., 9.);
    let hit = m.hit();
    m.flush_pick();
    assert!(!m.pick_pending);
    assert_eq!(m.hover, hit);
}
impl Meadow {
    // A newly resumed clock cannot charge time spent in the paused UI.
    pub(crate) fn running(&self) -> bool {
        !self.paused && !self.access.help && !self.menu_open() && self.regional_selection.is_none()
    }
}
#[test]
fn menu_holds_the_simulation_deadline() {
    let mut m = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    m.paused = false;
    assert!(m.running());
    m.start_home();
    assert!(!m.running());
    assert!(m.step_due(Instant::now()).is_none());
}
#[test]
fn field_guide_holds_the_clock_and_restores_play() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.paused = false;
    let start = g.city.world.ticks;
    g.open_field_topic(4);
    g.tick(2.);
    assert_eq!(g.city.world.ticks, start);
    assert!(!g.running());
    g.access_key(KeyCode::F1);
    assert!(g.running());
    g.tick(2.);
    assert!(g.city.world.ticks > start);
}
