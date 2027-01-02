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
    wait: Option<Stop>,
    pub(super) sketch: Vec<Id>,
    pub(super) paused_for_first: bool,
    pub(super) retries: u32,
    last_step: f64,
    pub(super) last_work: Option<(u64, u64)>,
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

#[derive(Clone, Copy, Debug)]
enum Event {
    Dawn,
    Completion(Id, Use),
    Delivery(u64),
    Arrival(usize),
    Harvest(u64, u32),
}
#[derive(Clone, Copy, Debug)]
struct Stop {
    target: Event,
    deadline: u64,
    missed: u32,
    speed: u32,
    paused: bool,
}
impl Meadow {
    pub(super) fn wait_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if key == Digit0 {
            self.timing.sketch.clear();
            self.message = "Draft cleared".into();
            self.mark = true;
            self.hud = true;
            return true;
        }
        if !matches!(key, Digit1 | Digit2 | Digit3 | Digit4 | Digit5) {
            return false;
        }
        if self.cancel_wait() {
            return true;
        }
        let c = &self.city;
        let e = &c.world.economy;
        let (target, label) = match key {
            Digit1 => (Event::Dawn, "dawn"),
            Digit2 => {
                let id = self
                    .selected
                    .map(|i| c.root(i))
                    .or_else(|| c.world.works.as_ref()?.sites.keys().next().copied());
                let Some((id, l)) = id
                    .and_then(|id| Some((id, c.world.lots.get(&id)?)))
                    .filter(|(_, l)| !l.built())
                else {
                    self.message = "Select an unfinished site first".into();
                    self.hud = true;
                    return true;
                };
                (Event::Completion(id, l.kind), "completion")
            }
            Digit3 => (Event::Delivery(e.received), "delivery"),
            Digit4 => (
                Event::Arrival(
                    e.residents.len() + c.world.camp.as_ref().map_or(0, |p| p.people.len()),
                ),
                "arrival",
            ),
            Digit5 => (
                Event::Harvest(
                    e.shift_harvest,
                    c.world.camp.as_ref().map_or(0, |p| p.home.harvest),
                ),
                "harvest",
            ),
            _ => unreachable!(),
        };
        self.timing.wait = Some(Stop {
            target,
            deadline: c.world.ticks + 720,
            missed: e.relief.missed,
            speed: self.speed,
            paused: self.paused,
        });
        self.message = format!("Until {label} / review after one day / Space cancels");
        self.speed = 12;
        self.paused = false;
        self.clock = 0.;
        self.hud = true;
        self.check_wait();
        true
    }
    pub(super) fn cancel_wait(&mut self) -> bool {
        let Some(s) = self.timing.wait.take() else {
            return false;
        };
        self.speed = s.speed;
        self.paused = s.paused;
        self.clock = 0.;
        self.hud = true;
        self.message = "Event wait canceled".into();
        true
    }
    pub(super) fn check_wait(&mut self) {
        let Some(s) = self.timing.wait else { return };
        let c = &self.city;
        let e = &c.world.economy;
        let reason = if e.relief.missed > s.missed
            || c.world
                .camp
                .as_ref()
                .is_some_and(|p| !p.people.is_empty() && p.stores.food == 0 && p.cargo.food == 0)
        {
            Some("Food shortage / review supplies")
        } else {
            match s.target {
                Event::Dawn if c.minute() == 360 => Some("Dawn"),
                Event::Delivery(n) if e.received > n => Some("Delivery received"),
                Event::Arrival(n)
                    if e.residents.len() + c.world.camp.as_ref().map_or(0, |p| p.people.len())
                        > n =>
                {
                    Some("People arrived")
                }
                Event::Harvest(n, m)
                    if e.shift_harvest > n
                        || c.world.camp.as_ref().is_some_and(|p| p.home.harvest > m) =>
                {
                    Some("Harvest collected")
                }
                Event::Completion(id, k) => match c.world.lots.get(&id) {
                    None => Some("Project removed"),
                    Some(l) if l.kind != k => Some("Plan changed"),
                    Some(l) if l.built() => Some("Construction complete"),
                    _ if c
                        .world
                        .works
                        .as_ref()
                        .and_then(|w| w.sites.get(&id))
                        .is_some_and(|p| p.paused) =>
                    {
                        Some("Work suspended / resume the site")
                    }
                    _ if !k.road()
                        && c.district(id).is_none()
                        && !c.world.lots.values().any(|l| l.kind.road() && !l.built()) =>
                    {
                        Some("Connect the site to a road")
                    }
                    _ => None,
                },
                _ => None,
            }
        };
        if let Some(note) = reason
            .or_else(|| (c.world.ticks >= s.deadline).then_some("One day passed / check progress"))
        {
            self.cancel_wait();
            self.paused = true;
            self.message = note.into();
        }
    }
}
#[test]
fn phase422_wait_cancels_or_stops_on_a_tick() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.speed = 4;
    g.paused = true;
    g.wait_key(KeyCode::Digit1);
    assert!(!g.paused && g.speed == 12);
    g.act(Button::Play);
    assert!(g.paused && g.speed == 4);
    let i = tile(43, 46).unwrap();
    g.city.enable_works();
    g.city.edit(i, i, Road);
    g.selected = Some(i);
    g.wait_key(KeyCode::Digit2);
    g.city.world.lots.remove(&i);
    g.check_wait();
    assert!(g.paused && g.speed == 4 && g.message.contains("removed"));
    g.wait_key(KeyCode::Digit1);
    for _ in 0..62 {
        g.tick(1.);
    }
    assert!(g.paused && g.speed == 4);
    assert_eq!(g.city.minute(), 360);
}

impl Meadow {
    pub(super) fn rate_label(&self) -> String {
        let rate = self.timing.rate;
        if self.running()
            && self.timing.requested == self.speed
            && rate > 0.
            && rate + 0.5 < self.speed as f64
        {
            format!("{:.0}/{}x", rate, self.speed)
        } else {
            format!("{}x", self.speed)
        }
    }
}
#[test]
fn phase423_candidates_keep_event_order() -> Result<(), String> {
    let mut source = City::new_game(46, [36, 12, 16, 30, 24]);
    source.begin_frontier(0)?;
    source.edit(tile(43, 46).unwrap(), tile(58, 46).unwrap(), Road);
    source.edit(tile(43, 47).unwrap(), tile(44, 49).unwrap(), Homes);
    let mut expected = source.clone();
    for _ in 0..720 {
        expected.step();
    }
    let bytes = expected.encode()?;
    for speed in [1, 4, 12, 24, 48] {
        let mut g = Meadow::from_city(source.clone());
        g.speed = speed;
        g.paused = false;
        let mut slowest = Duration::ZERO;
        let start = Instant::now();
        // Sixteen input polls per simulated wall second. At most three ticks per poll.
        for _ in 0..720 * 16 / speed {
            let poll = Instant::now();
            g.tick(1. / 16.);
            slowest = slowest.max(poll.elapsed());
        }
        eprintln!(
            "{speed}x   CPU {:?}   worst poll {slowest:?}",
            start.elapsed()
        );
        assert_eq!(g.city.world.ticks, 720);
        assert!(g.city.encode()? == bytes, "diverged at {speed}x");
        g.timing.rate = speed as f64 / 2.;
        if speed >= 4 {
            assert!(g.rate_label().contains('/'));
        }
    }
    Ok(())
}

impl Meadow {
    pub(super) fn sketch(&mut self, a: Id, b: Id) {
        let cells = if self.shaped() {
            let plan = self.city.road_plan(&self.knots(b), self.tool);
            self.path.clear();
            plan.path
        } else {
            area(a, b, self.tool)
        };
        self.message = format!(
            "Draft only   {} tiles / Ctrl+0 clears / drag normally to build",
            cells.len()
        );
        self.timing.sketch = cells;
        self.hud = true;
        self.mark = true;
    }
}
#[test]
fn phase424_sketch_stays_out_of_the_world() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    let mut control = g.city.clone();
    for kind in [Road, Homes, Farms] {
        g.tool = kind;
        g.sketch(tile(43, 46).unwrap(), tile(48, 46).unwrap());
        assert_eq!(g.timing.sketch.len(), 6);
        assert!(g.city.encode()? == control.encode()?);
        g.wait_key(KeyCode::Digit0);
        assert!(g.timing.sketch.is_empty());
    }
    g.paused = false;
    g.tick(1.);
    control.step();
    assert!(g.city.encode()? == control.encode()?);
    Ok(())
}

impl Meadow {
    pub(super) fn review_step(&mut self, event: &str) {
        if !self.founding_lesson() {
            return;
        }
        let t = &mut self.timing;
        let elapsed = t.periods.iter().sum::<f64>();
        log_event(format_args!(
            "pacing review {event} step={} tick={} seconds={:.1} total={elapsed:.1} retries={}",
            self.lesson.unwrap_or_default() + 1,
            self.city.world.ticks,
            elapsed - t.last_step,
            t.retries
        ));
        t.last_step = elapsed;
        t.retries = 0;
    }
}
