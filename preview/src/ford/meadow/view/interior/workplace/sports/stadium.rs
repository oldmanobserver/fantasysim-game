//! Skyball grounds. One ticket identifies a terrace, stair landing and
//! individually coloured standing place. Dimensions are in the site frame.
use super::*;

const PITCH: V = V::new(0., 0., -2.);
const GOLD_TRIM: Color = [0.949, 0.544, 0.104];
const LIMESTONE: Color = [0.694, 0.567, 0.392];
const INDIGO: Color = [0.034, 0.065, 0.117];
const RUBY: Color = [0.717, 0.037, 0.069];
const TEAL: Color = [0.012, 0.385, 0.408];
const TURF: Color = [0.039, 0.253, 0.104];
const RUN: f32 = 0.53;
const RISE: f32 = 0.195;
const TREAD: f32 = 0.31;
const WALK: f32 = 0.09;

#[derive(Clone, Copy)]
struct Terrace {
    // The local horizontal coordinate runs along a row. Depth increases away
    // from the playing surface on each side.
    end: bool,
    sign: f32,
    center: f32,
}

impl Terrace {
    fn bank(i: u32) -> Self {
        match i {
            0..=7 => Self {
                end: false,
                sign: if i < 4 { -1. } else { 1. },
                center: [-4.88, -1.78, 1.78, 4.88][i as usize % 4],
            },
            _ => Self {
                end: true,
                sign: if i < 10 { -1. } else { 1. },
                center: if i.is_multiple_of(2) { -1.55 } else { 1.55 },
            },
        }
    }
    fn first(self) -> f32 {
        if self.end {
            7.14
        } else {
            4.94
        }
    }
    fn aisle(self) -> f32 {
        if self.end {
            0.
        } else {
            3.33 * self.center.signum()
        }
    }
    fn pos(self, x: f32, y: f32, z: f32) -> V {
        PITCH
            + if self.end {
                V::new(self.sign * z, y, x)
            } else {
                V::new(x, y, self.sign * z)
            }
    }
    fn color(self) -> Color {
        if (if self.end { self.sign } else { self.center }) < 0. {
            RUBY
        } else {
            TEAL
        }
    }
    fn place(self, row: u32, column: u32) -> V {
        self.pos(
            self.center + (column as f32 - 2.) * 0.45,
            TREAD + row as f32 * RISE,
            self.first() + row as f32 * RUN,
        )
    }
    fn stair(self, step: u32) -> V {
        let y = if step == 0 {
            (TREAD + WALK) * 0.5
        } else {
            TREAD + 0.5 * (step - 1) as f32 * RISE
        };
        self.pos(
            self.aisle(),
            y,
            self.first() + (step as f32 - 1.) * RUN * 0.5,
        )
    }
}

// Each dozen arrivals fills one place in every bank. Seven and twenty
// are coprime, so walking the rows in this order never reuses a position.
fn ticket_place(n: u32) -> Option<(Terrace, u32, u32)> {
    if n >= 240 {
        return None;
    }
    let bank = n % 12;
    let index = (n / 12 * 7 + bank * 3 + 2) % 20;
    Some((Terrace::bank(bank), index / 5, index % 5))
}

pub(super) fn seat(n: u32) -> Option<V> {
    let (bank, row, column) = ticket_place(n)?;
    Some(bank.place(row, column))
}

pub(super) fn approach(n: u32) -> Option<Vec<V>> {
    let (bank, row, column) = ticket_place(n)?;
    let mut path = vec![V::new(0., WALK, 5.8), V::new(0., WALK, 2.46)];
    if bank.end || bank.sign < 0. {
        let side = if bank.end {
            bank.sign
        } else {
            bank.center.signum()
        };
        path.push(V::new(side * 6.60, WALK, 2.46));
        path.push(V::new(
            side * 6.60,
            WALK,
            if bank.end { -2. } else { -6.46 },
        ));
    }
    if !bank.end {
        path.push(bank.pos(bank.aisle(), WALK, 4.46));
    }
    for step in 0..=row * 2 + 1 {
        path.push(bank.stair(step));
    }
    path.push(bank.place(row, column));
    Some(path)
}

// Emit annuli directly. A capped cylinder would cover the play area.
fn circle(m: &mut Mesh, p: V, r: f32, width: f32, color: Color) {
    let rim = |i: usize, r: f32| {
        let (s, c) = (std::f32::consts::TAU * (i % 48) as f32 / 48.).sin_cos();
        p + V::new(s * r, 0., c * r)
    };
    for i in 0..48 {
        quad(
            m,
            [
                rim(i, r),
                rim(i + 1, r),
                rim(i + 1, r - width),
                rim(i, r - width),
            ],
            color,
        );
    }
}

fn pitch(m: &mut Mesh) {
    block(m, PITCH + V::Y * 0.08, 12.54, 0.044, 8.14, TURF);
    let top = PITCH + V::Y * 0.13;
    for i in 0..16 {
        let green = if i % 2 == 0 {
            TURF
        } else {
            [0.052, 0.303, 0.133]
        };
        rect(m, top + V::X * ((i as f32 - 7.5) * 0.775), 0.775, 8., green);
    }
    let chalk = top + V::Y * 0.006;
    for sign in [-1., 1.] {
        rect(m, chalk + V::X * (6.16 * sign), 0.054, 7.946, IVORY);
        rect(m, chalk + V::Z * (3.96 * sign), 12.277, 0.054, IVORY);
        rect(m, chalk + V::Z * (2.613 * sign), 0.05, 2.61, IVORY);
        let goal = chalk + V::X * (5.8 * sign);
        let c = if sign < 0. { RUBY } else { TEAL };
        m.ring(
            (goal - V::Y * 0.005).to_array(),
            0.306,
            0.233,
            0.119,
            10,
            INDIGO,
        );
        m.ring(
            (goal + V::Y * 0.114).to_array(),
            0.234,
            0.098,
            0.172,
            10,
            GOLD_TRIM,
        );
        m.ring((goal + V::Y * 0.282).to_array(), 0.079, 0.051, 0.444, 10, c);
        let hoop = V::new(5.8 * sign, 1.3, -2.);
        institutions::landmarks::halo(m, hoop, 0.47, V::Z, GOLD_TRIM);
        institutions::landmarks::halo(m, hoop + V::X * (0.033 * sign), 0.523, V::Z, c);
        for z in [-1., 1.] {
            let arm = goal + V::Z * (z * 0.28);
            m.ring(arm.to_array(), 0.055, 0.033, 0.424, 6, c);
            m.ring(
                (arm + V::Y * 0.424).to_array(),
                0.064,
                0.,
                0.143,
                6,
                GOLD_TRIM,
            );
            rect(
                m,
                chalk + V::new(5.057 * sign, 0., z * 1.85),
                2.15,
                0.05,
                IVORY,
            );
        }
        rect(m, chalk + V::X * (3.96 * sign), 0.05, 3.75, IVORY);
        for tick in -4..=4 {
            if tick != 0 {
                rect(
                    m,
                    chalk + V::new(2.38 * sign, 0., tick as f32 * 0.821),
                    0.042,
                    0.326,
                    IVORY,
                );
            }
        }
        circle(m, chalk + V::X * (4.93 * sign), 0.29, 0.04, GOLD_TRIM);
    }
    circle(m, chalk, 1.30, 0.052, IVORY);
    circle(m, chalk, 1.165, 0.018, IVORY);
    // The centre mark echoes the winged ball, inlaid in the turf.
    for s in [-1., 1.] {
        for i in 0..3 {
            let a = chalk + V::new(s * 0.294, 0., i as f32 * 0.133 - 0.138);
            let b = a + V::new(s * (0.667 - i as f32 * 0.138), 0., -0.222);
            quad(m, [a, a + V::Z * 0.101, b + V::Z * 0.092, b], IVORY);
        }
    }
    circle(m, chalk, 0.266, 0.087, GOLD_TRIM);
    circle(m, chalk, 0.143, 0.083, IVORY);
}

fn pennant(m: &mut Mesh, foot: V, c: Color, height: f32) {
    block(m, foot, 0.043, height, 0.043, INDIGO);
    let p = foot + V::Y * height;
    m.ring(p.to_array(), 0.081, 0., 0.14, 6, GOLD_TRIM);
    let at = |x: f32| p + V::new(x, -0.05 - x * 0.14, 0.096 * (x * 6.).sin());
    for i in 0..4 {
        let a = i as f32 * 0.225;
        let b = a + 0.225;
        let depth = |x: f32| V::Y * (0.325 - 0.3 * x);
        quad(
            m,
            [at(a), at(b), at(b) - depth(b), at(a) - depth(a)],
            if i == 1 { IVORY } else { c },
        );
    }
}

fn lamp_tower(m: &mut Mesh, sign: f32, z: f32) {
    let foot = V::new(sign * 8.32, WALK, z);
    let tint = if sign < 0. { RUBY } else { TEAL };
    let inward = V::new(-foot.x, 0., PITCH.z - foot.z).normalize();
    let side = V::Y.cross(inward);
    for (y, r, upper, h, c) in [
        (0., 0.61, 0.61, 0.18, INDIGO),
        (0.18, 0.528, 0.405, 0.59, LIMESTONE),
        (0.77, 0.47, 0.47, 0.126, GOLD_TRIM),
        (0.896, 0.288, 0.191, 1.78, INDIGO),
        (2.676, 0.257, 0.39, 0.353, tint),
        (3.029, 0.42, 0.441, 0.115, GOLD_TRIM),
    ] {
        m.ring((foot + V::Y * y).to_array(), r, upper, h, 8, c);
    }
    let base = foot + V::Y * 3.145;
    let start = m.0.len();
    block(m, V::ZERO, 1.28, 0.598, 0.145, INDIGO);
    for i in [-1., 0., 1.] {
        for j in [0., 1.] {
            let q = V::new(i * 0.388, 0.051 + j * 0.267, 0.077);
            block(m, q, 0.337, 0.213, 0.038, GOLD_TRIM);
            block(m, q + V::new(0., 0.022, 0.039), 0.291, 0.165, 0.024, GLOW);
        }
    }
    for x in [-0.625, 0.625] {
        block(m, V::new(x, 0., 0.), 0.074, 0.742, 0.181, GOLD_TRIM);
        m.ring([x, 0.742, 0.], 0.098, 0., 0.284, 6, tint);
    }
    block(m, V::Y * 0.606, 1.39, 0.093, 0.205, WOOD);
    for v in &mut m.0[start..] {
        let q = base + side * v[0] + V::Y * (v[1] - v[2] * 0.232) + inward * (v[2] + v[1] * 0.232);
        v[..3].copy_from_slice(&q.to_array());
    }
}

// Each bank is built once in its own frame, then placed facing the grass.
fn bank_mesh(m: &mut Mesh, t: Terrace) {
    let start = m.0.len();
    let team = t.color();
    for row in 0..4 {
        let y = TREAD + row as f32 * RISE;
        let z = row as f32 * RUN;
        let p = V::new(0., y, z);
        block(m, V::new(0., 0.081, z), 2.28, y - 0.143, RUN, SLATE);
        block(m, p - V::Y * 0.062, 2.28, 0.046, RUN, OAK);
        block(
            m,
            p - V::Y * 0.049 - V::Z * 0.266,
            2.28,
            0.024,
            0.023,
            GOLD_TRIM,
        );
        for col in -2i32..=2 {
            let q = p + V::X * (col as f32 * 0.45);
            let trim = if col.abs() == row - 1 || col.abs() == 3 - row {
                IVORY
            } else {
                team
            };
            block(
                m,
                q - V::Y * 0.016,
                0.431,
                0.016,
                0.497,
                if row % 2 == 0 { WOOD } else { OAK },
            );
            block(m, q + V::Z * 0.208, 0.39, 0.169, 0.065, trim);
        }
    }
    let rear = RUN * 3. + 0.32;
    block(m, V::new(0., 0.08, rear), 2.28, 1.09, 0.14, INDIGO);
    block(m, V::new(0., 1.17, rear), 2.34, 0.061, 0.173, GOLD_TRIM);
    for s in [-1., 1.] {
        let post = V::new(1.082 * s, 0.08, rear);
        block(m, post, 0.152, 1.232, 0.213, LIMESTONE);
        block(m, post + V::Y * 1.23, 0.186, 0.096, 0.239, INDIGO);
        m.ring(
            (post + V::Y * 1.326).to_array(),
            0.085,
            0.,
            0.148,
            6,
            GOLD_TRIM,
        );
    }
    // Gold-edged swallowtail banners face the public walk. Low walls on
    // the street side keep the play visible from the approach.
    for x in [-0.612, 0., 0.612] {
        let b = V::new(x, 1.122, rear + 0.074);
        let corner = |u: f32, v: f32| (b + V::new(u, -v, 0.012 * v)).to_array();
        for (a, bx) in [(-0.249, 0.), (0., 0.249)] {
            let c = if a == 0. { team } else { team.map(|x| x * 0.8) };
            m.tri(corner(a, 0.), corner(bx, 0.), corner(a, 0.52), c);
            m.tri(corner(a, 0.52), corner(bx, 0.), corner(bx, 0.52), c);
            let end = if a == 0. { bx } else { a };
            m.tri(corner(a, 0.52), corner(bx, 0.52), corner(end, 0.727), c);
        }
        block(
            m,
            b + V::new(0., -0.33, 0.014),
            0.282,
            0.043,
            0.012,
            GOLD_TRIM,
        );
        block(m, b + V::new(0., -0.419, 0.014), 0.057, 0.217, 0.012, IVORY);
    }
    if t.end || t.sign < 0. {
        // Cantilevered striped shade over the rear promenade only.
        for s in [-1., 1.] {
            let column = V::new(s * 0.997, 1.23, rear);
            block(m, column, 0.054, 0.782, 0.054, WOOD);
            block(m, column + V::Y * 0.752, 0.102, 0.112, 0.127, GOLD_TRIM);
        }
        for i in -3..=3 {
            let tone = if i % 2 == 0 { IVORY } else { team };
            let q = V::new(i as f32 * 0.334, 2.087, rear);
            let x = V::X * 0.167;
            for s in [-1., 1.] {
                let far = q + V::new(0., -0.156, s * 0.387);
                quad(m, [q - x, q + x, far + x, far - x], tone);
                block(m, far - V::Y * 0.084, 0.334, 0.086, 0.025, tone);
            }
        }
        block(m, V::new(0., 2.078, rear), 2.4, 0.047, 0.052, GOLD_TRIM);
    }
    for v in &mut m.0[start..] {
        let p = t.pos(t.center + v[0], v[1], t.first() + v[2]);
        v[..3].copy_from_slice(&p.to_array());
    }
}

fn stairs(m: &mut Mesh, t: Terrace) {
    let dims = |w: f32, d: f32| if t.end { (d, w) } else { (w, d) };
    let (w, d) = dims(0.818, RUN * 0.5);
    let out = if t.end { V::X } else { V::Z };
    let (a, b) = dims(0.746, 0.022);
    for i in 0..8 {
        let p = t.stair(i);
        block(
            m,
            V::new(p.x, 0.08, p.z),
            w,
            p.y - 0.08,
            d,
            if i % 2 == 1 { LIMESTONE } else { ROCK },
        );
        block(m, p - out * (t.sign * 0.112), a, 0.006, b, IVORY);
    }
    let post = t.stair(7) + out * (t.sign * 0.26);
    let (w, d) = dims(0.818, 0.267);
    block(m, V::new(post.x, 0.08, post.z), w, post.y - 0.08, d, ROCK);
    block(m, post, w, 0.19, d * 0.95, INDIGO);
    pennant(
        m,
        post + V::Y * 0.19,
        t.color(),
        if t.sign > 0. && !t.end { 0.71 } else { 1.06 },
    );
}

fn trophy_box(m: &mut Mesh) {
    let p = V::new(0., 0.083, -8.46);
    block(m, p, 1.254, 1.055, 2.42, INDIGO);
    block(m, p + V::Y * 1.055, 1.31, 0.071, 2.44, LIMESTONE);
    for x in [-0.545, 0.545] {
        for z in [-0.85, 0.772] {
            let post = p + V::new(x, 1.124, z);
            block(m, post, 0.097, 1.213, 0.096, WOOD);
            for y in [0., 1.053] {
                block(m, post + V::Y * y, 0.143, 0.138, 0.134, GOLD_TRIM);
            }
        }
        pennant(
            m,
            p + V::new(x, 2.43, 0.75),
            if x < 0. { RUBY } else { TEAL },
            0.967,
        );
    }
    block(m, p + V::Y * 2.332, 1.486, 0.102, 2.163, GOLD_TRIM);
    roof(m, p + V::Y * 2.433, 1.579, 2.272, 0.62, INDIGO);
    let base = p + V::new(0., 1.125, 0.5);
    m.ring(base.to_array(), 0.247, 0.172, 0.228, 8, SLATE);
    m.ring(
        (base + V::Y * 0.228).to_array(),
        0.11,
        0.068,
        0.268,
        8,
        GOLD_TRIM,
    );
    m.ring(
        (base + V::Y * 0.496).to_array(),
        0.068,
        0.316,
        0.327,
        12,
        GOLD_TRIM,
    );
    m.ring(
        (base + V::Y * 0.823).to_array(),
        0.338,
        0.338,
        0.044,
        12,
        IVORY,
    );
}

pub(super) fn draw(m: &mut Mesh) {
    block(m, PITCH + V::Y * 0.081, 13.731, 0.009, 9.359, LIMESTONE);
    rect(m, PITCH + V::Y * 0.087, 13.368, 8.993, ROCK);
    pitch(m);
    for i in 0..12 {
        let t = Terrace::bank(i);
        bank_mesh(m, t);
        if i.is_multiple_of(2) {
            stairs(m, t);
        }
    }
    for sign in [-1., 1.] {
        for z in [-7.19, 3.19] {
            lamp_tower(m, sign, z);
        }
    }
    trophy_box(m);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickets_have_clear_routes_and_cover_the_bowl() {
        let mut occupied = Vec::<V>::new();
        let mut counts = [0usize; 12];
        for n in 0..240 {
            let point = seat(n).unwrap();
            let route = approach(n).unwrap();
            assert!(occupied.iter().all(|p| p.distance(point) > 0.44));
            occupied.push(point);
            if n < 100 {
                counts[(n % 12) as usize] += 1;
            }
            assert_eq!(*route.last().unwrap(), point);
            for pair in route.windows(2) {
                let rise = pair[1].y - pair[0].y;
                assert!((0.0..=0.111).contains(&rise));
                for step in 0..=50 {
                    let p = pair[0].lerp(pair[1], step as f32 / 50.) - PITCH;
                    assert!(p.x.abs() >= 6.5 || p.z.abs() >= 4.39);
                }
            }
        }
        assert!(counts.iter().all(|&n| (8..=9).contains(&n)));
        assert!(seat(240).is_none() && approach(u32::MAX).is_none());
    }

    #[test]
    fn all_platforms_support_their_ticket_and_leave_the_forecourt_clear() {
        let mut m = Mesh::default();
        draw(&mut m);
        for v in &m.0 {
            assert!(
                v.iter().all(|x| x.is_finite())
                    && v[0].abs() <= 9.96
                    && v[2] >= -9.96
                    && v[2] < 5.8,
                "{v:?}"
            );
            if v[0].abs() < 5.1 && (v[2] + 2.).abs() < 4. {
                assert!(v[1] < 0.15, "{v:?}");
            }
        }
        for n in 0..240 {
            let p = seat(n).unwrap();
            assert!(
                m.0.as_chunks::<3>().0.iter().any(|tri| {
                    tri.iter().all(|v| (v[1] - p.y).abs() < 0.001)
                        && [(0, p.x), (2, p.z)].iter().all(|&(axis, x)| {
                            tri.iter().any(|v| v[axis] <= x) && tri.iter().any(|v| v[axis] >= x)
                        })
                }),
                "{n} {p:?}"
            );
        }
    }
}
