use glam::{Mat4, Vec3};
use observer_content::Terrain;
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
    pub target: Vec3,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.47,
            pitch: 0.57,
            radius: 24.,
            target: Vec3::new(0., 1., 0.),
        }
    }
}
impl Camera {
    pub fn overhead() -> Self {
        Self {
            pitch: 1.48,
            radius: 39.,
            yaw: 0.,
            ..Self::default()
        }
    }
    pub fn street() -> Self {
        Self {
            pitch: -0.14,
            radius: 13.,
            yaw: 0.05,
            target: Vec3::new(0., 4.25, 0.),
        }
    }
    pub fn orbit(&mut self, x: f32, y: f32) {
        self.yaw += x;
        self.pitch = (self.pitch + y).clamp(-0.14, 1.51)
    }
    pub fn zoom(&mut self, d: f32) {
        self.radius = (self.radius * d.exp()).clamp(4., 60.)
    }
    pub fn pan(&mut self, x: f32, y: f32) {
        let (s, c) = self.yaw.sin_cos();
        self.target += Vec3::new(c * x + s * y, 0., -s * x + c * y) * self.radius;
        self.target = self.target.clamp(Vec3::splat(-14.), Vec3::splat(14.))
    }
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let (s, c) = self.yaw.sin_cos();
        let (h, r) = self
            .pitch
            .max(((1.0 - self.target.y) / self.radius).asin())
            .sin_cos();
        Mat4::perspective_rh(0.78, aspect, 0.1, 160.)
            * Mat4::look_at_rh(
                self.target + self.radius * Vec3::new(r * s, h, r * c),
                self.target,
                Vec3::Y,
            )
    }
}
type Point = [f32; 3];
#[derive(Default)]
pub struct Mesh(pub Vec<[f32; 6]>);
impl Mesh {
    fn tri(&mut self, a: Point, b: Point, c: Point, color: Point) {
        let n = (Vec3::from(b) - Vec3::from(a))
            .cross(Vec3::from(c) - Vec3::from(a))
            .normalize_or_zero();
        let l = 0.57 + 0.47 * n.dot(Vec3::new(-0.55, 0.78, 0.3)).abs();
        for [x, y, z] in [a, b, c] {
            self.0
                .push([x, y, z, color[0] * l, color[1] * l, color[2] * l])
        }
    }
    fn ring(&mut self, p: Point, r: f32, top: f32, h: f32, n: usize, color: Point) {
        let [x, y, z] = p;
        let pt = |i: usize, r: f32, h: f32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
            [x + s * r, y + h, z + c * r]
        };
        for i in 0..n {
            let a = pt(i, r, 0.);
            let b = pt(i + 1, r, 0.);
            let c = pt(i, top, h);
            let d = pt(i + 1, top, h);
            self.tri(a, b, c, color);
            if top > 0. {
                self.tri(b, c, d, color);
                self.tri(c, d, [x, y + h, z], color)
            }
        }
    }
}
pub fn build(t: &Terrain) -> Mesh {
    let mut m = Mesh::default();
    let n = t.side_samples - 1;
    let step = t.spacing_cm as f32 / 100.;
    let span = step * n as f32;
    let scale = 32. / span;
    let mut state = t.seed;
    let mut rand = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    let phase = rand() * std::f32::consts::TAU;
    let river = |z: f32| -5. + (z * 0.32 + phase).sin() * 2.;
    let height = |x: f32, z: f32| {
        let bank = ((x - river(z)).abs() - 0.75).clamp(-0.5, 1.);
        bank * 0.55
            + (x.abs() * 0.13 + z.abs() * 0.14 - 1.3).max(0.)
                * (1.3 + 0.5 * (x * 0.65 + phase).cos() + 0.42 * (z * 0.8).sin())
                * bank.max(0.)
    };
    let point = |i, j| {
        let x = i as f32 * step * scale - 16.;
        let z = j as f32 * step * scale - 16.;
        [x, height(x, z), z]
    };
    for j in 0..n {
        for i in 0..n {
            let a = point(i, j);
            let b = point(i + 1, j);
            let c = point(i, j + 1);
            let d = point(i + 1, j + 1);
            let y = a[1];
            let v = rand();
            let col = if y > 3. {
                [0.39, 0.43, 0.34]
            } else {
                [0.24 + v * 0.08, 0.48 + v * 0.12, 0.14]
            };
            m.tri(a, b, c, col);
            m.tri(c, b, d, col);
        }
    }
    let water = [0.055, 0.41, 0.52];
    m.tri(
        [-16., 0.24, -16.],
        [16., 0.24, -16.],
        [-16., 0.24, 16.],
        water,
    );
    m.tri(
        [16., 0.24, 16.],
        [16., 0.24, -16.],
        [-16., 0.24, 16.],
        water,
    );
    for _ in 0..340 {
        let x = rand() * 30. - 15.;
        let z = rand() * 30. - 15.;
        let y = height(x, z);
        if (x - river(z)).abs() < 2. || (x.abs() < 4. && z > -4.) || (x > 0. && z > 5. && x < 9.) {
            continue;
        }
        let r = 0.3 + rand() * 0.48;
        m.ring([x, y - 0.6, z], 0.1, 0.09, 1.3, 5, [0.3, 0.15, 0.07]);
        for k in 0..2 {
            m.ring(
                [x, y + 0.26 + k as f32 * r, z],
                r,
                0.,
                r * 2.7,
                7,
                [0.035, 0.18 + rand() * 0.13, 0.11],
            )
        }
    }
    let stone = [0.92, 0.71, 0.38];
    let roof = [0.76, 0.135, 0.04];
    for (x, z, r, h) in [
        (0., 0., 1.35, 4.6),
        (-1.8, 0.2, 0.85, 2.2),
        (1.8, 0.2, 0.85, 2.2),
    ] {
        m.ring([x, 0., z], r, r, h, 12, stone);
        m.ring(
            [x, h - 0.28, z],
            r + 0.1,
            r + 0.1,
            0.3,
            12,
            [0.49, 0.27, 0.12],
        );
        m.ring([x, h, z], r * 1.25, 0., r * 1.64, 12, roof);
        for i in 0..8 {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            m.ring(
                [x + s * r * 0.97, h - 1.18, z + c * r * 0.97],
                0.14,
                0.14,
                0.62,
                6,
                [0.06, 0.075, 0.06],
            );
        }
    }
    m.ring([0., 0.52, 1.27], 0.42, 0.42, 1.37, 8, [0.17, 0.075, 0.035]);
    m.ring([0., 6.6, 0.], 0.047, 0.047, 1.6, 6, stone);
    m.tri(
        [0., 8.2, 0.],
        [0., 7.4, 0.],
        [1.9, 7.9, 0.],
        [1., 0.19, 0.02],
    );
    for i in 0..22 {
        let p = |i: i32, w: f32| {
            let z = 1. + i as f32 * 0.5;
            let x = w + 0.9 * (z * 0.69 - 0.69).sin();
            [x, height(x, z) + 0.058, z]
        };
        let sand = [0.88, 0.61, 0.26];
        m.tri(p(i, -0.48), p(i, 0.48), p(i + 1, -0.48), sand);
        m.tri(p(i + 1, 0.48), p(i, 0.48), p(i + 1, -0.48), sand);
    }
    m
}
#[test]
fn limits() {
    let mut c = Camera::default();
    c.zoom(-100.);
    c.orbit(0., 20.);
    c.pan(50., 10.);
    assert!(c.matrix(1.).is_finite());
    assert_eq!(c.radius, 4.);
}

#[test]
fn deterministic_geometry() {
    let mut t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let first = build(&t);
    assert!(!first.0.is_empty());
    assert!(first.0.iter().flatten().all(|v| v.is_finite()));
    assert_eq!(first.0, build(&t).0);
    t.seed += 1;
    assert_ne!(first.0, build(&t).0);
}
