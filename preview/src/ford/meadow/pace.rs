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

/// Session observations only. Neither performance samples nor the player's
/// reading time enter the saved simulation or affect its event order.
#[derive(Clone, Debug, Default)]
pub(super) struct Meter {
    pub(super) ticks: u64,
    active: f64,
    requested: u32,
    pub(super) rate: f64,
    periods: [f64; 4],
    recorded: [bool; 5],
}
impl Meadow {
    pub(super) fn measure_time(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. || self.access.help {
            return;
        }
        let running = self.running();
        let blocked = self
            .city
            .world
            .works
            .as_ref()
            .is_some_and(|w| !w.sites.is_empty() && w.sites.values().all(|p| p.paused));
        let activity = if !running || self.stroke.is_some() {
            0
        } else if self.observing() {
            1
        } else if blocked {
            2
        } else {
            3
        };
        let m = &mut self.timing;
        m.periods[activity] += f64::from(dt);
        if !running {
            return;
        }
        if m.requested != self.speed {
            m.requested = self.speed;
            m.ticks = 0;
            m.active = 0.;
            m.rate = 0.;
        }
        if m.active >= 2. {
            m.rate = m.ticks as f64 / m.active;
            m.ticks = 0;
            m.active = 0.;
            self.hud = true;
        }
        m.active += f64::from(dt);
    }
    pub(super) fn measure_milestones(&mut self) {
        let c = &self.city;
        let camp = c.world.camp.as_ref();
        let states = [
            ("road plan", !c.world.lots.is_empty()),
            (
                "shelter",
                camp.is_some_and(|p| !p.people.is_empty() && p.exposed() == 0)
                    || c.total.households > 0,
            ),
            ("home", c.total.households > 0),
            ("sale", c.world.economy.production.sales > 0),
            ("winter", (c.day() - 1) % 360 >= 270),
        ];
        let m = &mut self.timing;
        for (i, (name, hit)) in states.into_iter().enumerate() {
            if hit && !m.recorded[i] {
                m.recorded[i] = true;
                log_event(format_args!("pace {name} tick={} requested={} actual={:.2} seconds planning/observing/suspended/waiting={:?}",c.world.ticks,self.speed,m.rate,m.periods));
            }
        }
    }
}
#[test]
fn phase421_meter_keeps_planning_out_of_throughput() {
    for speed in [1, 12] {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.paused = true;
        g.measure_time(10.);
        g.paused = false;
        g.speed = speed;
        for _ in 0..9 {
            g.tick(0.25);
        }
        assert_eq!(g.timing.periods[0], 10.);
        assert_eq!(g.timing.rate, f64::from(speed));
        assert_eq!(720. / g.timing.rate, if speed == 1 { 720. } else { 60. });
    }
}
