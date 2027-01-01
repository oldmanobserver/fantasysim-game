//! Live activity in local coordinates. The four lane colours stay with their entrants.
use super::*;
use crate::actors::rod;
use services::Kind;

const SILKS: [Color; 4] = [BERRY, [0.05, 0.55, 0.86], [0.31, 0.08, 0.56], COPPER];

fn athlete(m: &mut Mesh, p: V, c: Color, face: V, stride: f32, hands: [V; 2]) {
    let side = face.cross(V::Y);
    for (i, sign) in [-1., 1.].into_iter().enumerate() {
        let hip = p + V::Y * 0.229 + side * sign * 0.052;
        let heel = p + side * sign * 0.053 + face * sign * stride * 0.103 + V::Y * 0.034;
        let knee = hip.lerp(heel, 0.5) + face * (0.022 + 0.044 * (1. - stride.abs()));
        rod(m, hip, knee, 0.049, 0.035, DARK);
        rod(m, knee, heel, 0.036, 0.027, WOOD);
        block(
            m,
            heel + face * 0.023 - V::Y * 0.034,
            0.071 + face.x.abs() * 0.035,
            0.046,
            0.071 + face.z.abs() * 0.035,
            DARK,
        );
        let shoulder = p + side * (sign * 0.084) + V::Y * 0.425;
        let elbow = shoulder.lerp(hands[i], 0.49) + side * (sign * 0.038) - V::Y * 0.051;
        rod(m, shoulder, elbow, 0.043, 0.032, c);
        rod(m, elbow, hands[i], 0.028, 0.021, CREAM);
    }
    m.ring((p + V::Y * 0.194).to_array(), 0.114, 0.089, 0.273, 7, c);
    m.ring((p + V::Y * 0.285).to_array(), 0.112, 0.109, 0.031, 7, DARK);
    m.ring((p + V::Y * 0.467).to_array(), 0.063, 0.084, 0.121, 7, CREAM);
    m.ring((p + V::Y * 0.588).to_array(), 0.099, 0.058, 0.057, 7, c);
    for sign in [-1., 1.] {
        block(
            m,
            p + V::Y * 0.541 + face * 0.069 + side * 0.028 * sign,
            0.019,
            0.022,
            0.019,
            DARK,
        );
    }
}

// Two keepers and four wings. Travel along staggered lanes so a
// change of possession can never place opponents in the same spot.
pub(super) fn formation(t: f32) -> [V; 6] {
    std::array::from_fn(|i| {
        let s = if i % 2 == 0 { -1. } else { 1. };
        let wave = (t * 0.78).sin();
        let (x, z) = match i / 2 {
            0 => (
                s * (1.29 + 0.08 * (t * 1.3).sin()),
                0.245 * (t * 1.1 + s).sin(),
            ),
            1 => (s * 0.45 + 0.52 * wave, -0.89 + 0.14 * (t + s).cos()),
            _ => (s * 0.44 + 0.58 * wave, 0.89 + 0.14 * (t * 1.4 + s).sin()),
        };
        V::new(x, 0.936 + 0.08 * (t * 3. + i as f32).sin().abs(), z)
    })
}
pub(super) fn skyball(m: &mut Mesh, t: f32) {
    let players = formation(t);
    let path = [0, 2, 4, 6, 1, 5, 3, 7];
    let beat = t * 0.72;
    let at = |k: usize| match path[k % 8] {
        6 => V::new(1.77, 1.72, 0.),
        7 => V::new(-1.77, 1.72, 0.),
        i => players[i] + V::Y * 0.58 + V::X * if i % 2 == 0 { 0.22 } else { -0.22 },
    };
    let u = beat.fract();
    let ball = at(beat as usize).lerp(at(beat as usize + 1), u) + V::Y * (1.72 * u * (1. - u));
    draw_sides(m, t, players, ball);
}

// Two backs, two wide midfielders, two attacking wings and a keeper.
// Both sides move upfield together and retreat as possession turns.
pub(super) fn stadium_positions(t: f32) -> [V; 14] {
    std::array::from_fn(|i| {
        let s = if i % 2 == 0 { -1. } else { 1. };
        let role = i / 2;
        let lane = if role % 2 == 0 { 1. } else { -1. };
        let push = (t * 0.46).sin();
        let run = (t * 1.1 + i as f32 * 0.7).sin();
        let (x, z) = match role {
            0 => (s * (5.06 + 0.18 * run), 0.68 * (t * 0.77 + s).sin()),
            1 | 2 => (
                s * 3.84 + 0.65 * push + 0.18 * run,
                lane * (1.75 + 0.26 * run),
            ),
            3 | 4 => (
                s * 1.48 + 1.5 * push + 0.37 * run,
                lane * (2.94 + 0.30 * run),
            ),
            _ => (
                -s * 1.32 + 1.45 * push + 0.3 * run,
                lane * (0.65 + 0.21 * run),
            ),
        };
        V::new(x, 0.14 + 0.19 * (t * 1.77 + i as f32).sin().abs(), z - 2.)
    })
}
pub(super) fn professional(m: &mut Mesh, t: f32) {
    let players = stadium_positions(t);
    let path = [0, 2, 6, 8, 12, 10, 14, 1, 5, 9, 7, 11, 13, 15];
    let beat = t * 1.03;
    let at = |k: usize| match path[k % path.len()] {
        14 => V::new(5.8, 1.30, -2.),
        15 => V::new(-5.8, 1.30, -2.),
        i => players[i] + V::Y * 0.57 + V::X * if i % 2 == 0 { 0.21 } else { -0.21 },
    };
    let u = beat.fract();
    let ball = at(beat as usize).lerp(at(beat as usize + 1), u) + V::Y * (3.7 * u * (1. - u));
    draw_sides(m, t, players, ball);
}
#[test]
fn full_teams_stay_clear_of_each_other_and_the_terraces() {
    for tick in 0..2000 {
        let players = stadium_positions(tick as f32 / 10.);
        for (i, a) in players.iter().enumerate() {
            assert!(a.x.abs() < 5.45 && (a.z + 2.).abs() < 3.55);
            for b in &players[..i] {
                assert!((a.x - b.x).hypot(a.z - b.z) > 0.55, "{tick} {a:?} {b:?}");
            }
        }
    }
}
fn draw_sides<const N: usize>(m: &mut Mesh, t: f32, players: [V; N], ball: V) {
    for (i, p) in players.into_iter().enumerate() {
        let color = if i % 2 == 0 {
            [0.91, 0.035, 0.11]
        } else {
            [0.025, 0.28, 0.84]
        };
        let aim = ball - p;
        let face = V::new(aim.x, 0., aim.z).normalize_or_zero();
        let lateral = face.cross(V::Y);
        let hands = [-1., 1.].map(|s| {
            p + V::Y * 0.39
                + face * 0.19
                + lateral * s * 0.107
                + V::Y * if aim.length() < 0.86 { 0.15 } else { 0. }
        });
        athlete(m, p, color, face, (t * 4. + i as f32).sin(), hands);
        for s in [-1., 1.] {
            let root = p + V::Y * 0.4 - face * 0.075;
            let tip = root + lateral * s * 0.245 - face * 0.157
                + V::Y * (0.042 * (t * 6. + i as f32).sin());
            m.tri(
                root.to_array(),
                tip.to_array(),
                (root - V::Y * 0.135 - face * 0.072).to_array(),
                if i < 2 { COPPER } else { CREAM },
            );
        }
    }
    m.ring(ball.to_array(), 0.087, 0., 0.091, 8, CREAM);
    m.ring(
        (ball - V::Y * 0.091).to_array(),
        0.,
        0.087,
        0.091,
        8,
        COPPER,
    );
}

#[test]
fn skyball_teams_keep_separation() {
    for tick in 0..2400 {
        let p = formation(tick as f32 / 10.);
        for (i, a) in p.iter().enumerate() {
            assert!(a.x.hypot(a.z) < 1.68);
            for b in &p[..i] {
                assert!((a.x - b.x).hypot(a.z - b.z) > 0.48);
            }
        }
    }
}

fn drake(m: &mut Mesh, angle: f32, t: f32, lane: usize) {
    let (x, z) = angle.sin_cos();
    let orbit = 0.675 + lane as f32 * 0.08;
    let p = V::new(
        x * 2.85 * orbit,
        0.43 + 0.06 * (t * 5.).sin(),
        z * 1.88 * orbit,
    );
    let ahead = V::new(2.85 * z, 0., -1.88 * x).normalize();
    let side = V::Y.cross(ahead);
    let ink = SILKS[lane];
    let nose = p + ahead * 0.29 + V::Y * 0.16;
    rod(m, p - ahead * 0.36, p, 0.016, 0.105, ink);
    rod(m, p, nose, 0.104, 0.054, ink);
    rod(m, nose, nose + ahead * 0.095, 0.075, 0.048, CREAM);
    for sign in [-1., 1.] {
        let wing = p + side * (sign * 0.27) + V::Y * (0.14 + 0.14 * (t * 6.).sin());
        let tip = wing + side * sign * 0.096 - ahead * 0.125;
        quad(m, [p + ahead * 0.13, wing, tip, p - ahead * 0.18], ink);
        rod(m, p, wing, 0.024, 0.013, CREAM);
    }
    m.ring((p + V::Y * 0.08).to_array(), 0.07, 0.04, 0.15, 6, DARK);
    m.ring((p + V::Y * 0.23).to_array(), 0.066, 0., 0.1, 6, CREAM);
}

pub(super) fn draw(
    m: &mut Mesh,
    k: Kind,
    t: f32,
    progress: f32,
    (marks, out): ([u16; 4], [u16; 4]),
) {
    for (i, c) in SILKS.into_iter().enumerate() {
        let phase = t + i as f32 * 0.83;
        let side = if i % 2 == 0 { -1. } else { 1. };
        let sign = if i < 2 { -1. } else { 1. };
        match k {
            Kind::RaceTrack => {
                // Five laps over the fixture. Recorded time separates the riders.
                let lag = marks[i] - marks.into_iter().min().unwrap();
                let a = std::f32::consts::TAU * (5. * progress - f32::from(lag) / 60.);
                drake(m, a, phase, i);
            }
            Kind::Archery if out[i] == 0 => {
                let x = (i as f32 - 1.5) * 0.59;
                let grip = V::new(x, 0.59, 1.19);
                let u = (phase * 0.62).fract();
                let nock = grip + V::new(0., 0., 0.11 + 0.177 * u);
                athlete(m, V::new(x, 0.12, 1.43), c, -V::Z, 0.32, [grip, nock]);
                for y in [-0.25, 0.25] {
                    let tip = grip + V::new(0., y, 0.09);
                    rod(m, grip, tip, 0.022, 0.012, CREAM);
                    rod(m, tip, nock, 0.004, 0.004, PLASTER);
                }

                let arrow = grip + V::new(0., 0.44 * u + 1.4 * u * (1. - u), -2.5 * u);
                let path = V::new(0., 1.84 - 2.8 * u, -2.5).normalize();
                rod(m, arrow - path * 0.32, arrow, 0.019, 0.012, CREAM);
                rod(m, arrow - path * 0.08, arrow, 0.038, 0., c);
            }
            Kind::RuneField => {
                let runner = V::new(side * (0.91 + 0.85 * phase.cos()), 0.16, sign * 0.36);
                let heading = V::X * (-side * phase.sin()).signum();
                let stride = (4. * phase.cos()).sin();
                let hands = [-1., 1.].map(|sign| {
                    runner
                        + V::Y * 0.347
                        + heading.cross(V::Y) * (sign * 0.11)
                        + heading * (0.061 - sign * stride * 0.122)
                });
                athlete(
                    m,
                    runner,
                    if side < 0. { SILKS[2] } else { EMERALD },
                    heading,
                    stride,
                    hands,
                );
                if i == 0 {
                    let y = 0.84 + 0.14 * (t * 2.).sin();
                    m.ring([0., y, 0.], 0., 0.135, 0.16, 5, CREAM);
                    m.ring([0., y + 0.16, 0.], 0.135, 0., 0.16, 5, COPPER);
                }
            }
            Kind::Pavilion => {
                let p = V::new(side * 1.59, 0.08, sign * 1.56);
                let hand = p + V::new(0.16, 0.44, -sign * 0.14);
                let angle = 0.74 + 0.47 * (phase * 4.).sin();
                let tool = hand + V::new(0., 0.376 * angle.sin(), -sign * 0.376 * angle.cos());
                let rest = p + V::new(-0.122, 0.43, -sign * 0.185);
                athlete(
                    m,
                    p,
                    c,
                    -V::Z * sign,
                    0.15,
                    if sign > 0. {
                        [rest, hand]
                    } else {
                        [hand, rest]
                    },
                );
                rod(m, hand, tool, 0.024, 0.021, WOOD);
                block(m, tool, 0.16, 0.08, 0.08, CREAM);
            }
            _ => {}
        }
    }
}

#[test]
fn athletes_fit_their_ground_throughout_the_fixture() {
    for k in [
        Kind::Archery,
        Kind::RaceTrack,
        Kind::RuneField,
        Kind::Pavilion,
    ] {
        for step in 0..64 {
            let mut m = Mesh::default();
            draw(
                &mut m,
                k,
                step as f32 * 0.25,
                step as f32 / 64.,
                ([12, 20, 17, 23], [0, 0, 5, 10]),
            );
            assert!(!m.0.is_empty());
            assert!(
                m.0.iter()
                    .all(|v| v[0].abs().max(v[2].abs()) <= k.size() as f32
                        && v.iter().all(|x| x.is_finite())),
                "{k:?} {step}"
            );
        }
    }
}
