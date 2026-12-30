//! Mill tower sits on the plot mesh. Only the axle and sails move each tick.
use super::*;
use crate::actors::rod;
use std::f32::consts::{FRAC_PI_2, TAU};

const WALNUT: Color = [0.129, 0.044, 0.014];
const OAK: Color = [0.377, 0.154, 0.038];
const BRASS: Color = [0.86, 0.415, 0.071];
const HUB: V = V::new(0., 2.34, 1.018);

pub(super) fn seat(width: f32) -> V {
    V::new(width - 1.85, 0., -0.436)
}
pub(super) fn hosts(id: Id, width: f32) -> bool {
    width >= 3. && hash(id.into()).is_multiple_of(2)
}

pub(super) fn tower(m: &mut Mesh, p: V) {
    for (y, r, top, h, c) in [
        (0., 0.909, 0.851, 0.38, ROCK),
        (0.38, 0.85, 0.572, 1.76, [0.57, 0.51, 0.40]),
        (2.14, 0.60, 0.592, 0.182, WALNUT),
        (2.32, 0.738, 0.552, 0.331, OAK),
        (2.637, 0.841, 0.786, 0.095, WALNUT),
        (2.714, 0.841, 0.372, 0.448, [0.59, 0.096, 0.028]),
        (3.16, 0.393, 0.263, 0.207, BRICK),
        (3.366, 0.29, 0.056, 0.161, [0.74, 0.168, 0.039]),
        (3.52, 0.057, 0.012, 0.179, BRASS),
    ] {
        m.ring((p + V::Y * y).to_array(), r, top, h, 16, c);
    }
    for i in 0..16 {
        let (s, c) = (i as f32 * TAU / 16.).sin_cos();
        let dir = V::new(s, 0., c);
        rod(
            m,
            p + dir * 0.842 + V::Y * 2.72,
            p + dir * 0.355 + V::Y * 3.17,
            0.021,
            0.018,
            if i % 4 == 0 { WALNUT } else { BRICK },
        );
        let a = p + dir * 0.585 + V::Y * 2.15;
        rod(
            m,
            a - V::Y * 0.15,
            a + dir * 0.258 + V::Y * 0.103,
            0.047,
            0.041,
            WOOD,
        );
        if i % 4 == 0 {
            let slope = p + dir * 0.677 + V::Y * 1.39;
            rod(
                m,
                slope - dir * 0.061,
                slope + dir * 0.059,
                0.192,
                0.171,
                WALNUT,
            );
            rod(
                m,
                slope + dir * 0.058,
                slope + dir * 0.076,
                0.137,
                0.125,
                [0.035, 0.12, 0.145],
            );
            let side = V::new(dir.z, 0., -dir.x) * 0.136;
            let pane = slope + dir * 0.078;
            rod(m, pane - side, pane + side, 0.014, 0.014, WOOD);
            rod(
                m,
                pane - V::Y * 0.126,
                pane + V::Y * 0.126,
                0.014,
                0.014,
                WOOD,
            );
        }
    }
    m.ring((p + V::Y * 2.226).to_array(), 0.846, 0.846, 0.074, 16, WOOD);
    let door = p + V::Z * 0.85;
    block(m, door, 0.54, 0.733, 0.145, WALNUT);
    for n in -2..=2 {
        block(
            m,
            door + V::new(n as f32 * 0.088, 0., 0.084),
            0.079,
            0.669,
            0.055,
            if n % 2 == 0 { OAK } else { WOOD },
        );
    }
    for h in [0.139, 0.571] {
        block(m, door + V::new(0., h, 0.121), 0.44, 0.046, 0.042, WALNUT);
    }
    for i in -4..=4 {
        let (s, c) = (i as f32 * 0.345).sin_cos();
        block(
            m,
            door + V::new(0.33 * s, 0.65 + 0.252 * c, 0.),
            0.129,
            0.113,
            0.19,
            if i % 2 == 0 {
                ROCK
            } else {
                [0.62, 0.495, 0.358]
            },
        );
    }
    for side in [-1., 1.] {
        for j in 0..5 {
            block(
                m,
                door + V::new(0.324 * side, j as f32 * 0.133, 0.),
                0.128,
                0.126,
                0.18,
                ROCK,
            );
        }
        let sack = p + V::new(side, 0., 0.25);
        m.ring(sack.to_array(), 0.128, 0.167, 0.362, 8, PLASTER);
        m.ring(
            (sack + V::Y * 0.36).to_array(),
            0.169,
            0.041,
            0.089,
            8,
            [0.68, 0.43, 0.22],
        );
        m.ring(
            (sack + V::Y * 0.448).to_array(),
            0.042,
            0.09,
            0.047,
            8,
            PLASTER,
        );
    }
    rod(m, p + V::Y * HUB.y, p + HUB, 0.161, 0.109, WALNUT);
}
fn wheel(m: &mut Mesh, p: V, side: V, out: V, theta: f32) {
    let center = p + V::Y * HUB.y + out * HUB.z;
    for i in 0..4 {
        let (s, c) = (theta + FRAC_PI_2 * i as f32).sin_cos();
        let u = side * s + V::Y * c;
        let v = -side * c + V::Y * s;
        let at = |t: f32, l: f32| {
            center
                + u * (0.361 + 1.315 * t)
                + v * (0.175 + 0.294 * t) * l
                + out * (0.026 * l + 0.025 * (l * std::f32::consts::PI).sin())
        };
        rod(m, center, at(1., 0.), 0.062, 0.032, WALNUT);
        rod(m, at(0., 1.), at(1., 1.), 0.022, 0.034, WOOD);
        for j in 0..7 {
            let t = j as f32 / 6.;
            rod(
                m,
                at(t, -0.081) + out * 0.019,
                at(t, 1.08) + out * 0.019,
                0.024,
                0.019,
                WOOD,
            );
            if j == 6 {
                continue;
            }
            for (low, high, k) in [
                (0., 0.44, [0.97, 0.736, 0.396]),
                (0.44, 0.9, [1., 0.89, 0.62]),
                (0.9, 1., [0.88, 0.489, 0.136]),
            ] {
                let r = t + 1. / 6.;
                quad(m, [at(t, low), at(r, low), at(r, high), at(t, high)], k);
            }
        }
        rod(m, at(1., 0.), at(1., 1.), 0.043, 0.037, WALNUT);
    }
    rod(
        m,
        center - out * 0.077,
        center + out * 0.1,
        0.19,
        0.19,
        WALNUT,
    );
    rod(
        m,
        center + out * 0.099,
        center + out * 0.145,
        0.172,
        0.072,
        BRASS,
    );
    rod(
        m,
        center + out * 0.145,
        center + out * 0.161,
        0.072,
        0.001,
        WOOD,
    );
}
fn mills(g: &Meadow) -> impl Iterator<Item = (Id, V, V)> + '_ {
    g.city.world.plots.iter().filter_map(|(&id, plot)| {
        let lot = g.city.world.lots.get(&id)?;
        let w = plot.width as f32;
        if floor(id) != g.layer
            || lot.kind != Farms
            || !lot.built()
            || !hosts(id, w)
            || matches!(floor(id), 1 | 2)
            || matches!(g.city.operator(id), 1 | 2)
        {
            return None;
        }
        let out = (point(plot.front) - point(id)) * 0.5;
        let pts = plot.cells(id);
        let p = (point(pts[0]) + point(*pts.last()?)) * 0.5 + out * (plot.depth as f32 - 1.);
        let right = V::new(out.z, 0., -out.x);
        let side = if (point(id) - p).dot(right) > 0. {
            -right
        } else {
            right
        };
        let q = seat(w);
        Some((id, p + side * q.x + out * q.z, out))
    })
}
pub(in crate::ford::meadow::view) fn sails(
    g: &Meadow,
    m: &mut Mesh,
    visible: impl Fn(V) -> Option<f32>,
) {
    for (id, p, out) in mills(g) {
        if g.hidden.binary_search(&id).is_ok() {
            continue;
        }
        let side = V::new(out.z, 0., -out.x);
        let offset = noise(id.into());
        let theta = g.time() * (0.056 + 0.014 * offset) + offset * TAU;
        let hub = p + V::Y * HUB.y + out * HUB.z;
        let Some(range) = visible(hub) else { continue };
        if range < 24. {
            wheel(m, p, side, out, theta);
        } else {
            for i in 0..4 {
                let (s, c) = (theta + FRAC_PI_2 * i as f32).sin_cos();
                let along = side * s + V::Y * c;
                let across = -side * c + V::Y * s;
                let tip = hub + along * 1.676;
                let base = hub + along * 0.361;
                quad(
                    m,
                    [hub, tip, tip + across * 0.055, hub + across * 0.055],
                    WALNUT,
                );
                quad(
                    m,
                    [base, tip, tip + across * 0.469, base + across * 0.175],
                    [1., 0.89, 0.62],
                );
            }
        }
    }
}
pub(in crate::ford::meadow::view) fn mill_view(g: &Meadow) -> Option<Camera> {
    let (_, p, out) = mills(g).min_by(|(_, a, _), (_, b, _)| {
        a.distance_squared(g.camera.target)
            .total_cmp(&b.distance_squared(g.camera.target))
    })?;
    let side = V::new(out.z, 0., -out.x);
    let eye = out * 0.934 + side * 0.357;
    Some(Camera {
        target: p + side * 1.38 + out * 0.74 + V::Y * 1.26,
        yaw: eye.x.atan2(eye.z),
        pitch: 0.192,
        radius: 8.6,
    })
}
#[test]
fn sail_clearance_for_full_revolution() {
    for frame in 0..24 {
        let mut m = Mesh::default();
        wheel(&mut m, seat(3.), V::X, V::Z, TAU * frame as f32 / 24.);
        assert!(m
            .0
            .iter()
            .all(|v| v[0].abs() < 3. && v[1] > 0.46 && v[2] < 1. && v[2] > 0.45));
    }
}
