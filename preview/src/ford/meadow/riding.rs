//! Follow actual surface roads, without editing the city or advancing its clock.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Ride {
    original: Camera,
    elevation: f32,
    from: Id,
    to: Id,
    progress: f32,
    yaw: f32,
    stopped: bool,
    turn: i8,
    pub(super) stride: f32,
}
fn road(city: &City, id: Id) -> bool {
    id < PLANE && city.world.lots.get(&id).is_some_and(|l| l.kind.road())
}
fn exit(city: &City, at: Id, want: V, exclude: Option<Id>) -> Option<Id> {
    let score = |id| (point(id) - point(at)).dot(want);
    adjacent(at)
        .filter(|&n| {
            Some(n) != exclude && road(city, n) && point(n).distance_squared(point(at)) < 4.1
        })
        .max_by(|&a, &b| score(a).total_cmp(&score(b)))
}
impl Ride {
    pub(super) fn velocity(&self, city: &City) -> V {
        if self.stopped {
            V::ZERO
        } else {
            (roads::center(city, self.to) - roads::center(city, self.from)) * 0.7
        }
    }
    pub(super) fn position(&self, city: &City) -> (V, V) {
        let f = V::new(-self.yaw.sin(), 0., -self.yaw.cos());
        let p = roads::center(city, self.from).lerp(roads::center(city, self.to), self.progress);
        (
            p + V::Y * (1.22 + 0.019 * (self.stride * std::f32::consts::TAU).sin()),
            f,
        )
    }
    fn camera(&self, city: &City) -> Camera {
        let (eye, f) = self.position(city);
        Camera {
            target: eye + f * 0.10_f32.cos() - V::Y * 0.10_f32.sin(),
            yaw: self.yaw,
            pitch: 0.10,
            radius: 1.,
        }
    }
    fn advance(&mut self, city: &City, dt: f32) {
        if self.stopped {
            return;
        }
        let delta = roads::center(city, self.to) - roads::center(city, self.from);
        let angle = (-delta.x).atan2(-delta.z) - self.yaw;
        let turn = angle.sin().atan2(angle.cos());
        self.yaw += turn.clamp(-dt * 2.8, dt * 2.8);
        if turn.abs() > 0.1 {
            return;
        }
        self.progress += dt * 0.7;
        self.stride = (self.stride + dt * 1.4).fract();
        if self.progress >= 1. {
            let back = self.from;
            self.from = self.to;
            let side = V::new(-delta.z, 0., delta.x);
            let want = delta + side * self.turn as f32 * 2.;
            self.to = exit(city, self.from, want, Some(back)).unwrap_or(back);
            if (point(self.to) - point(self.from)).dot(side) * self.turn as f32 > 0. {
                self.turn = 0;
            }
            self.progress = 0.;
        }
    }
}
impl Meadow {
    pub(super) fn mount(&mut self) {
        let preferred = self
            .hover
            .filter(|&id| road(&self.city, id))
            .map(point)
            .unwrap_or(self.camera.target);
        let distance = |id| point(id).distance_squared(preferred);
        let ahead = V::new(-self.camera.yaw.sin(), 0., -self.camera.yaw.cos());
        let first = self
            .city
            .world
            .lots
            .range(..PLANE)
            .filter(|(_, l)| l.kind.road())
            .filter_map(|(&id, _)| exit(&self.city, id, ahead, None).map(|next| (id, next)))
            .min_by(|a, b| distance(a.0).total_cmp(&distance(b.0)));
        self.hud = true;
        let Some((from, to)) = first else {
            self.message = "Connect at least two surface road tiles to ride.".into();
            return;
        };
        let f = point(to) - point(from);
        let ride = Ride {
            original: self.camera,
            elevation: self.elevation(),
            from,
            to,
            progress: 0.,
            yaw: (-f.x).atan2(-f.z),
            stopped: false,
            turn: 0,
            stride: 0.,
        };
        self.act(Button::Tool(Inspect));
        self.follow = None;
        self.stroke = None;
        self.selected = None;
        self.hover = None;
        self.access.immersive = true;
        self.flight = Default::default();
        self.ride = Some(ride);
        self.camera = ride.camera(&self.city);
        self.zoom = self.camera.radius;
        self.refresh();
    }
    pub(super) fn ride_event(&mut self, event: &WindowEvent) -> bool {
        use KeyCode::*;
        let Some(ride) = self.ride.as_mut() else {
            return false;
        };
        match event {
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(Escape | KeyN | KeyV) => {}
                    PhysicalKey::Code(Space) => {
                        ride.stopped = !ride.stopped;
                        self.hud = true;
                        return true;
                    }
                    PhysicalKey::Code(ArrowLeft) => {
                        ride.turn = -1;
                        return true;
                    }
                    PhysicalKey::Code(ArrowRight) => {
                        ride.turn = 1;
                        return true;
                    }
                    PhysicalKey::Code(ArrowUp) => {
                        ride.turn = 0;
                        return true;
                    }
                    _ => return true,
                }
            }
            WindowEvent::MouseInput { state, .. } if state.is_pressed() => {}
            WindowEvent::Focused(false) => self.paused = true,
            WindowEvent::ModifiersChanged(_) => return false,
            _ => return true,
        }
        self.dismount();
        true
    }
    fn dismount(&mut self) {
        if let Some(ride) = self.ride.take() {
            self.access.immersive = false;
            self.camera = ride.original;
            self.flight.goal = ride.elevation;
            self.flight.y = ride.elevation;
            self.zoom = self.camera.radius;
            self.message.clear();
            self.control = false;
            self.shift = false;
            self.refresh();
        }
    }
    pub(super) fn ride_tick(&mut self, dt: f32) {
        if let Some(ride) = &mut self.ride {
            if !road(&self.city, ride.from) || !road(&self.city, ride.to) {
                self.dismount();
                return;
            }
            ride.advance(&self.city, dt.min(0.1));
            self.camera = ride.camera(&self.city);
            self.actors = true;
        }
    }
}
#[test]
fn mounted_route_turns_and_returns_without_editing() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.mount();
    assert!(g.ride.is_none());
    let a = tile(42, 48).unwrap();
    g.city.edit(a, a + 4, Stone);
    g.city.edit(a + 2, a + 2 + 2 * SIDE, Stone);
    g.hover = Some(a);
    let start = g.camera;
    let count = g.city.world.lots.len();
    g.mount();
    g.ride.as_mut().unwrap().turn = 1;
    let mut south = false;
    for _ in 0..250 {
        g.ride_tick(0.05);
        let r = g.ride.unwrap();
        south |= r.to == a + 2 + 2 * SIDE;
        assert!(road(&g.city, r.to) && road(&g.city, r.from));
    }
    assert!(south);
    g.dismount();
    assert_eq!(g.camera.target, start.target);
    assert_eq!(g.city.world.lots.len(), count);
    assert_eq!(g.city.world.ticks, 0);
}
