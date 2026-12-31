//! Live activity in local coordinates. The four lane colours stay with their entrants.
use super::*;
use crate::actors::rod;
use services::Kind;

const SILKS: [Color; 4] = [BERRY, [0.05, 0.55, 0.86], [0.31, 0.08, 0.56], COPPER];

fn athlete(m: &mut Mesh, p: V, c: Color) {
    for sign in [-1., 1.] {
        block(m, p + V::X * (sign * 0.045), 0.067, 0.22, 0.079, DARK);
    }
    m.ring((p + V::Y * 0.19).to_array(), 0.12, 0.084, 0.29, 7, c);
    m.ring((p + V::Y * 0.48).to_array(), 0.07, 0.092, 0.12, 7, CREAM);
    m.ring((p + V::Y * 0.60).to_array(), 0.11, 0., 0.08, 7, c);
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
                athlete(m, V::new(x, 0.12, 1.43), c);
                let grip = V::new(x, 0.59, 1.19);
                for y in [-0.25, 0.25] {
                    rod(m, grip, grip + V::new(0., y, 0.09), 0.022, 0.012, CREAM);
                }
                let u = (phase * 0.62).fract();
                let arrow = grip + V::new(0., 0.44 * u + 1.4 * u * (1. - u), -2.5 * u);
                let path = V::new(0., 1.84 - 2.8 * u, -2.5).normalize();
                rod(m, arrow - path * 0.32, arrow, 0.019, 0.012, CREAM);
                rod(m, arrow - path * 0.08, arrow, 0.038, 0., c);
            }
            Kind::RuneField => {
                let runner = V::new(side * (0.91 + 0.85 * phase.cos()), 0.16, sign * 0.36);
                athlete(m, runner, if side < 0. { SILKS[2] } else { EMERALD });
                if i == 0 {
                    let y = 0.84 + 0.14 * (t * 2.).sin();
                    m.ring([0., y, 0.], 0., 0.135, 0.16, 5, CREAM);
                    m.ring([0., y + 0.16, 0.], 0.135, 0., 0.16, 5, COPPER);
                }
            }
            Kind::Pavilion => {
                let p = V::new(side * 1.59, 0.08, sign * 1.56);
                athlete(m, p, c);
                let hand = p + V::new(0.16, 0.44, -sign * 0.14);
                let tool = hand + V::new(0., 0.29 + 0.17 * (phase * 4.).sin(), -sign * 0.19);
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
