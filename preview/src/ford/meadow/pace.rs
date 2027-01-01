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
