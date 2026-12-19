use glam::{Mat4, Vec3};
use observer_content::Terrain;
#[derive(Clone, Copy)]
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
    pub fn detail() -> Self {
        Self {
            target: Vec3::new(0., 2.8, 0.),
            yaw: 0.22,
            pitch: 0.015,
            radius: 6.9,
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
        self.radius = (self.radius * d.exp()).clamp(4., 135.)
    }
    pub fn pan(&mut self, x: f32, y: f32) {
        let (s, c) = self.yaw.sin_cos();
        self.target += Vec3::new(c * x + s * y, 0., -s * x + c * y) * self.radius;
        self.target = self.target.clamp(Vec3::splat(-8192.), Vec3::splat(8192.));
    }
    pub fn ease(&mut self, goal: Self, dt: f32) {
        let k = 1. - (-12. * dt).exp();
        self.yaw += (goal.yaw - self.yaw) * k;
        self.pitch += (goal.pitch - self.pitch) * k;
        self.radius += (goal.radius - self.radius) * k;
        self.target = self.target.lerp(goal.target, k);
    }
    pub fn crossing(z: f32) -> Self {
        Self {
            target: Vec3::new(-1., 2.1, z - 8.),
            radius: 8.,
            yaw: 0.,
            pitch: 0.0,
        }
    }
    #[cfg(test)]
    pub fn view(&self, t: &Terrain, aspect: f32) -> (Vec3, Mat4) {
        self.project(t, aspect, false)
    }
    pub fn project(&self, t: &Terrain, aspect: f32, studio: bool) -> (Vec3, Mat4) {
        let (s, c) = self.yaw.sin_cos();
        let (h, r) = self.pitch.sin_cos();
        let mut focus = self.target;
        if !studio {
            focus.y += ground(t, focus.x, focus.z).max(0.55) - 0.55;
        }
        let mut eye = focus + self.radius * Vec3::new(r * s, h, r * c);
        eye.y = eye.y.max(if studio {
            1.68
        } else {
            ground(t, eye.x, eye.z).max(0.24) + 1.15
        });
        (
            eye,
            Mat4::perspective_rh(0.78, aspect, 0.08, 175.) * Mat4::look_at_rh(eye, focus, Vec3::Y),
        )
    }
}
type Point = [f32; 3];
#[derive(Default)]
pub struct Mesh(pub Vec<[f32; 6]>);
impl Mesh {
    fn tri(&mut self, a: Point, b: Point, c: Point, color: Point) {
        for [x, y, z] in [a, b, c] {
            self.0.push([x, y, z, color[0], color[1], color[2]])
        }
    }
    pub(crate) fn ring(&mut self, p: Point, r: f32, top: f32, h: f32, n: usize, color: Point) {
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
            // Tags 2,3,4 carry stone, wood and clay UV coordinates in the color slot.
            // Integer turns and duplicate seam vertices preserve the wrap at the back.
            if color[0] >= 2. {
                let turns = color[1];
                let u = i as f32 * turns / n as f32;
                let w = (i + 1) as f32 * turns / n as f32;
                let mut emit = |p: Point, u: f32, v: f32| {
                    let (u, v) = if color[2] < 0. { (v, -u) } else { (u, v) };
                    // Interpolate angular U times radius on cones. Divide after interpolation.
                    let u = if top == 0. { u * v } else { u };
                    self.0.push([p[0], p[1], p[2], color[0], u, v]);
                };
                let v = h * color[2].abs();
                emit(a, u, v);
                emit(b, w, v);
                emit(c, if top > 0. { u } else { (u + w) * 0.5 }, 0.);
                if top > 0. {
                    emit(b, w, v);
                    emit(c, u, 0.);
                    emit(d, w, 0.);
                    self.tri(c, d, [x, y + h, z], [0.25, 0.11, 0.04]);
                }
                continue;
            }
            self.tri(a, b, c, color);
            if top > 0. {
                self.tri(b, c, d, color);
                self.tri(c, d, [x, y + h, z], color)
            }
        }
    }
}

pub type Cell = (i32, i32);
pub fn cell(p: Vec3) -> Cell {
    (
        ((p.x + 16.) / 32.).floor() as i32,
        ((p.z + 16.) / 32.).floor() as i32,
    )
}
pub fn river(seed: u32, z: f32) -> f32 {
    let a = seed as f32 * 0.13;
    -8. + 2.1 * (z * 0.23 + a).sin() + 1.7 * (z * 0.09 + a).sin()
}
fn elevation(t: &Terrain, x: f32, z: f32) -> f32 {
    let d = (x - river(t.seed, z)).abs() - t.valley.river_width_m * 0.5;
    let a = (t.seed % 997) as f32;
    let hills =
        (0.6 * (x * 0.23 + a).sin() + 0.48 * (0.35 * z).cos() + 0.23 * ((x + z) * 0.6).sin() + 1.4)
            * (((x.abs() - 3.) * 0.08).max((z.abs() - 13.) * 0.12)).clamp(0., 1.);
    let ridge = ((x.abs() - 12.).max(-z - 16.) * 0.57).clamp(0., 17.);
    let peaks = (0.73
        + 0.29 * (x * 0.22 + z * 0.18 + a).cos()
        + 0.16 * (z * 0.47).sin()
        + 0.11 * (x * 0.65).cos())
        * ridge;
    0.24 + (d * 0.53).clamp(-0.9, 0.31) + (hills + peaks) * (d / 10.).clamp(0., 1.)
}
// Integer world samples give both sides of every boundary identical positions.
fn sample(t: &Terrain, i: i32, j: i32) -> Point {
    let step = 32. / (t.side_samples - 1) as f32;
    let x = i as f32 * step - 16.;
    let z = j as f32 * step - 16.;
    [x, elevation(t, x, z), z]
}
fn ground(t: &Terrain, x: f32, z: f32) -> f32 {
    let scale = (t.side_samples - 1) as f32 / 32.;
    let (u, v) = ((x + 16.) * scale, (z + 16.) * scale);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let (u, v) = (u - i as f32, v - j as f32);
    let b = sample(t, i + 1, j)[1];
    let c = sample(t, i, j + 1)[1];
    if u + v <= 1. {
        sample(t, i, j)[1] * (1. - u - v) + u * b + v * c
    } else {
        sample(t, i + 1, j + 1)[1] * (u + v - 1.) + (1. - v) * b + (1. - u) * c
    }
}
pub fn build(t: &Terrain, (cx, cz): Cell) -> Mesh {
    let mut m = Mesh::default();
    let n = (t.side_samples - 1) as i32;
    let point = |i, j| sample(t, cx * n + i, cz * n + j);
    let mut state =
        t.seed ^ (cx as u32).wrapping_mul(0x9e3779b9) ^ (cz as u32).wrapping_mul(0x85ebca6b);
    let mut rand = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    for j in 0..n {
        for i in 0..n {
            let a = point(i, j);
            let b = point(i + 1, j);
            let c = point(i, j + 1);
            let d = point(i + 1, j + 1);
            let y = (a[1] + b[1] + c[1] + d[1]) * 0.25;
            let k = rand() * 0.055;
            let col = if y > 13. {
                [0.86, 0.88, 0.84]
            } else if y > 6.5 {
                [0.29 + k, 0.32 + k, 0.33 + k]
            } else {
                [0.19 + k, 0.43 + k, 0.095 + k]
            };
            m.tri(a, b, c, col);
            m.tri(c, b, d, col);
        }
    }
    let x0 = (cx * 32 - 16) as f32;
    let z0 = (cz * 32 - 16) as f32;
    if cx == 0 {
        for j in 0..32 {
            let row = |z: f32, side: f32| {
                let center = river(t.seed, z);
                [
                    center + side * (t.valley.river_width_m * 0.5 + 1.3),
                    0.24,
                    z,
                ]
            };
            let z = z0 + j as f32;
            let water = [-1., 0., 0.];
            let (a, b, c, d) = (row(z, -1.), row(z, 1.), row(z + 1., -1.), row(z + 1., 1.));
            m.tri(a, b, c, water);
            m.tri(c, b, d, water);
        }
    }
    for _ in 0..t.valley.tree_attempts {
        let x = x0 + rand() * 32.;
        let z = z0 + rand() * 32.;
        let y = ground(t, x, z);
        if y > 10.
            || (x - river(t.seed, z)).abs() < t.valley.river_width_m * 0.5 + 1.1
            || (x.abs() < 4. && z > -5.)
            || (x > 0. && z > 4. && z < 19. && x < 11.)
        {
            continue;
        }
        let r = 0.42 + rand() * 0.74;
        m.ring([x, y - 0.55, z], 0.13, 0.09, 1.65, 5, [0.28, 0.13, 0.06]);
        let shade = rand();
        for k in 0..3 {
            let f = k as f32;
            m.ring(
                [x, y + 0.37 + f * r * 0.82, z],
                r * (1. - 0.16 * f),
                0.,
                r * 1.95,
                7,
                [
                    0.024 + shade * 0.08,
                    0.12 + 0.12 * shade + f * 0.04,
                    0.085 + 0.045 * f,
                ],
            );
        }
    }
    if cx == 0 && cz >= 0 {
        for i in (if cz == 0 { 34 } else { 0 })..64 {
            let p = |i: i32, w: f32| {
                let z = z0 + i as f32 * 0.5;
                let x = w + 0.9 * (z * 0.69 - 0.69).sin();
                [x, ground(t, x, z) + 0.052, z]
            };
            let sand = [0.88, 0.61, 0.26];
            m.tri(p(i, -0.48), p(i, 0.48), p(i + 1, -0.48), sand);
            m.tri(p(i + 1, 0.48), p(i, 0.48), p(i + 1, -0.48), sand);
        }
    }
    if (cx, cz) != (0, 0) {
        return m;
    }
    let stone = [2., 4., 0.55];
    let roof = [4., 6., 0.65];
    for (x, z, r, h) in [
        (0., 0., 1.35, 4.6),
        (-1.8, 0.2, 0.85, 2.2),
        (1.8, 0.2, 0.85, 2.2),
    ] {
        m.ring(
            [x, 0., z],
            r,
            r,
            h,
            12,
            [2., if r > 1. { 4. } else { 3. }, stone[2]],
        );
        m.ring([x, 0.40, z], r + 0.045, r + 0.045, 0.42, 12, [2., 3., 0.49]);
        m.ring([x, h - 0.28, z], r + 0.1, r + 0.1, 0.3, 12, [3., 3., -0.5]);
        m.ring(
            [x, h, z],
            r * 1.25,
            0.,
            r * 1.64,
            24,
            [4., if r > 1. { 6. } else { 4. }, roof[2]],
        );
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
    // Flat oak gate. Recess the panels between two posts and cap with a lintel.
    for (u, v) in [(0., 0.), (1., 0.), (0., 1.), (1., 0.), (0., 1.), (1., 1.)] {
        m.0.push([
            u * 0.96 - 0.48,
            2.01 - v * 1.5,
            1.39,
            3.,
            u * 0.625,
            v * 0.85,
        ]);
    }
    for x in [-0.49, 0.49] {
        m.ring([x, 0.5, 1.32], 0.14, 0.14, 1.61, 8, [3., 1., 0.55]);
    }
    for (y, h, w, z) in [
        (0.81, 0.067, 0.42, 1.399),
        (1.7, 0.067, 0.42, 1.399),
        (1.99, 0.145, 0.64, 1.47),
    ] {
        let (a, b, c, d) = ([-w, y, z], [w, y, z], [-w, y + h, z], [w, y + h, z]);
        let col = [0.078, 0.048, 0.035];
        m.tri(a, b, c, col);
        m.tri(c, b, d, col);
        if y > 1.9 {
            let e = [-w, y + h, 1.13];
            let f = [w, y + h, 1.13];
            m.tri(c, d, e, col);
            m.tri(e, d, f, col);
            for x in [-w, w] {
                let g = [x, y, z];
                let i = [x, y + h, z];
                let j = [x, y, 1.13];
                let k = [x, y + h, 1.13];
                m.tri(g, i, j, col);
                m.tri(i, j, k, col);
            }
        }
    }
    m.ring([0., 6.6, 0.], 0.047, 0.047, 1.6, 6, [3., 1., 0.5]);
    m.tri(
        [0., 8.2, 0.],
        [0., 7.4, 0.],
        [1.9, 7.9, 0.],
        [1., 0.19, 0.02],
    );
    m
}
#[test]
fn limits() {
    let mut c = Camera::default();
    c.zoom(-100.);
    c.orbit(0., 20.);
    c.pan(50., 10.);
    assert!(c.pitch.is_finite());
    assert_eq!(c.radius, 4.);
}

#[test]
fn deterministic_geometry() {
    let mut t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let first = build(&t, (0, 0));
    assert!(!first.0.is_empty());
    assert!(first.0.iter().flatten().all(|v| v.is_finite()));
    assert_eq!(first.0, build(&t, (0, 0)).0);
    t.seed += 1;
    assert_ne!(first.0, build(&t, (0, 0)).0);
}

#[test]
fn seam_and_collision() {
    let t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    for k in -2..=2 {
        let a = build(&t, (0, k));
        let b = build(&t, (0, k + 1));
        let edge = |m: &Mesh, first: usize, offset: usize| {
            (0..32)
                .map(|i| m.0[first + 6 * i + offset][..3].to_vec())
                .collect::<Vec<_>>()
        };
        assert_eq!(edge(&a, 31 * 32 * 6, 2), edge(&b, 0, 0));
        assert_eq!(edge(&a, 31 * 32 * 6, 5), edge(&b, 0, 1));
        let east = build(&t, (1, k));
        for j in 0..32 {
            for (l, r) in [(1, 0), (5, 2)] {
                assert_eq!(a.0[(32 * j + 31) * 6 + l][..3], east.0[32 * j * 6 + r][..3]);
            }
        }
        assert_eq!(&a.0[32 * 32 * 6 + 31 * 6 + 2][..3], &b.0[32 * 32 * 6][..3]);
        assert_eq!(
            &a.0[32 * 32 * 6 + 31 * 6 + 5][..3],
            &b.0[32 * 32 * 6 + 1][..3]
        );
    }
    for z in [15.99, 16.01, -16.01] {
        let (eye, m) = Camera::crossing(z).view(&t, 1.);
        assert!(m.is_finite());
        assert!(eye.y >= ground(&t, eye.x, eye.z) + 1.);
    }
}
