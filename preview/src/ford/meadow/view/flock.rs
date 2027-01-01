//! Meadow animals in local +X. The head pivots at the shoulder while
//! the feet stay on the pasture. Each pose is evaluated from simulation time.
use super::*;
use crate::actors::rod;
use std::f32::consts::{PI, TAU};

const MILK: Color = [0.97, 0.89, 0.71];
const CHESTNUT: Color = [0.32, 0.077, 0.021];
const INK: Color = [0.026, 0.013, 0.011];
const ROSE: Color = [0.78, 0.325, 0.221];

fn oval(m: &mut Mesh, p: V, r: V, c: Color) {
    let first = m.0.len();
    let point = |i: usize, j: usize| {
        let (s, t) = (TAU * i as f32 / 7.).sin_cos();
        let (y, x) = (PI * (j as f32 / 4. - 0.5)).sin_cos();
        p + r * V::new(x * t, y, x * s)
    };
    for i in 0..7 {
        for j in 0..4 {
            let (a, b, d, e) = (
                point(i, j),
                point(i + 1, j),
                point(i, j + 1),
                point(i + 1, j + 1),
            );
            if j > 0 {
                m.tri(a.to_array(), d.to_array(), b.to_array(), c);
            }
            if j < 3 {
                m.tri(b.to_array(), d.to_array(), e.to_array(), c);
            }
        }
    }
    smooth::round(m, first, p, r);
}

pub(super) fn animal(m: &mut Mesh, p: V, yaw: f32, sheep: bool, phase: f32) {
    let first = m.0.len();
    let breath = (phase * 2.5).sin() * 0.005;
    let belly = V::new(-0.043, 0.278 + breath, 0.);
    let coat = if sheep { MILK } else { CHESTNUT };
    let face = if sheep {
        [0.085, 0.042, 0.021]
    } else {
        CHESTNUT
    };
    oval(m, belly, V::new(0.298, 0.145, 0.143 + breath), MILK);
    if sheep {
        for i in 0..10 {
            let (s, c) = (i as f32 * TAU / 10.).sin_cos();
            oval(
                m,
                belly + V::new(0.214 * s, 0.017, 0.09 * c),
                V::new(0.117, 0.139, 0.094),
                MILK,
            );
        }
        for x in [-0.156, 0., 0.15] {
            oval(
                m,
                belly + V::new(x, 0.093, 0.),
                V::new(0.124, 0.094, 0.12),
                MILK,
            );
        }
        oval(m, belly - V::X * 0.343, V::splat(0.058), MILK);
    } else {
        // The rump and shoulder form irregular chestnut saddles across the back.
        oval(
            m,
            belly + V::new(-0.164, 0.018, 0.),
            V::new(0.151, 0.136, 0.137),
            coat,
        );
        oval(
            m,
            belly + V::new(0.142, 0.021, 0.),
            V::new(0.113, 0.131, 0.143),
            coat,
        );
        oval(
            m,
            belly + V::new(-0.106, -0.116, 0.),
            V::new(0.077, 0.054, 0.086),
            ROSE,
        );
        let tail = V::new(-0.376, 0.132, 0.107 * (phase * 1.8).sin());
        rod(
            m,
            belly + V::new(-0.272, 0.083, 0.),
            tail,
            0.015,
            0.009,
            MILK,
        );
        oval(m, tail, V::new(0.025, 0.049, 0.023), coat);
    }
    let grazing = (0.5 + 0.61 * phase.sin()).clamp(0., 1.) * 0.99;
    let angle = 0.23 - 1.21 * grazing;
    let forward = V::new(angle.cos(), angle.sin(), 0.);
    let head = V::new(0.189, 0.301 + breath, 0.) + forward * 0.172;
    let snout = head + forward * 0.092 - V::Y * (0.069 - 0.05 * grazing);
    rod(m, belly + V::X * 0.188, head, 0.125, 0.071, coat);
    oval(m, head, V::new(0.089, 0.095, 0.086), face);
    oval(m, head.lerp(snout, 0.53), V::new(0.07, 0.075, 0.075), face);
    oval(
        m,
        snout,
        V::new(0.059, 0.046, 0.078),
        if sheep { INK } else { ROSE },
    );
    if sheep {
        for z in [-0.051, 0., 0.051] {
            oval(
                m,
                head + V::new(0., 0.066, z),
                V::new(0.076, 0.057, 0.048),
                MILK,
            );
        }
    } else {
        oval(
            m,
            head + V::new(0.059, 0.034, 0.),
            V::new(0.035, 0.056, 0.034),
            MILK,
        );
        let bell = head - V::new(0.09, 0.11, 0.);
        rod(m, head - V::X * 0.09, bell, 0.012, 0.011, WOOD);
        m.ring(bell.to_array(), 0.031, 0.016, 0.035, 6, [0.99, 0.51, 0.061]);
    }
    for side in [-1., 1.] {
        let ear = head
            + V::new(
                -0.024,
                0.036 + 0.014 * (phase * 3. + side).cos(),
                side * 0.107,
            );
        oval(m, ear, V::new(0.044, 0.026, 0.066), face);
        oval(
            m,
            head + V::new(0.05, 0.009, side * 0.062),
            V::splat(0.017),
            INK,
        );
        if !sheep {
            oval(
                m,
                snout + V::new(0.045, -0.008, side * 0.033),
                V::splat(0.011),
                INK,
            );
            let horn = head + V::new(-0.012, 0.062, side * 0.051);
            rod(
                m,
                horn,
                horn + V::new(0.017, 0.057, side * 0.041),
                0.018,
                0.002,
                PLASTER,
            );
            oval(
                m,
                belly + V::new(side * 0.038, -0.024, side * 0.129),
                V::new(0.056, 0.063, 0.022),
                coat,
            );
        }
        for end in [-1., 1.] {
            let hip = belly + V::new(0.167 * end, -0.017, 0.077 * side);
            let foot = V::new(hip.x + 0.023 * end + 0.031 * side, 0.032, hip.z);
            let joint = hip.lerp(foot, 0.543) + V::X * (0.021 * end + 0.006 * (phase + side).cos());
            rod(m, hip, joint, 0.064, 0.032, coat);
            rod(
                m,
                joint,
                foot,
                0.034,
                0.024,
                if sheep { face } else { MILK },
            );
            m.ring([foot.x + 0.005, 0., foot.z], 0.037, 0.03, 0.042, 6, INK);
        }
    }
    let (s, c) = yaw.sin_cos();
    let scale = if sheep { 0.655 } else { 1. };
    for v in &mut m.0[first..] {
        let (x, z) = (v[0], v[2]);
        v[0] = p.x + scale * (c * x - s * z);
        v[1] = p.y + scale * v[1];
        v[2] = p.z + scale * (s * x + c * z);
        smooth::turn(v, s, c, 1., 1.);
    }
}

#[test]
fn grazing_stays_in_pasture() {
    for sheep in [false, true] {
        for i in 0..24 {
            let mut m = Mesh::default();
            let phase = TAU * i as f32 / 24.;
            animal(&mut m, V::ZERO, phase * 2., sheep, phase);
            let mut top = 0.0_f32;
            for v in &m.0 {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[0].hypot(v[2]) <= 0.58 && v[1] >= 0.);
                top = top.max(v[1]);
            }
            assert!((top - if sheep { 0.31 } else { 0.44 }).abs() < 0.045);
        }
    }
}

// The rear strip starts 0.21 from the back fence. On deeper farms
// share it between crops and one pasture. No extra lot is claimed.
pub(super) fn grazing(id: Id, w: f32, d: f32) -> bool {
    floor(id) == 0 && w >= 3. && d >= 3.
}

struct Field {
    id: Id,
    center: V,
    along: V,
    out: V,
}
fn fields(g: &Meadow) -> impl Iterator<Item = Field> + '_ {
    g.city.world.plots.iter().filter_map(|(&id, plot)| {
        let (w, d) = (plot.width as f32, plot.depth as f32);
        if g.layer != 0 || !grazing(id, w, d) {
            return None;
        }
        let lot = g.city.world.lots.get(&id)?;
        if lot.kind != Farms || !lot.built() || matches!(g.city.operator(id), 1 | 2) {
            return None;
        }
        let out = (point(plot.front) - point(id)) * 0.5;
        let cells = plot.cells(id);
        let p = (point(cells[0]) + point(*cells.last()?)) * 0.5 + out * (d - 1.);
        let right = V::new(out.z, 0., -out.x);
        let along = if (point(id) - p).dot(right) > 0. {
            -right
        } else {
            right
        };
        let center = p + along * (1.62 - w) + out * (2.54 - 2. * d);
        Some(Field {
            id,
            center,
            along,
            out,
        })
    })
}
pub(super) fn animate(g: &Meadow, m: &mut Mesh, visible: impl Fn(V) -> Option<f32>) {
    for field in fields(g) {
        let Field {
            id,
            center,
            along,
            out,
        } = field;
        let Some(range) = visible(center) else {
            continue;
        };
        if g.hidden.binary_search(&id).is_ok() || range > 52. {
            continue;
        }
        let offsets = [
            (-0.58, -0.46, 0.54),
            (0.67, -0.37, -0.39),
            (-0.37, 0.58, 2.73),
            (0.65, 0.55, 1.32),
        ];
        use observer_sim::meadow::economy::production::Species;
        let Some(herd) = g.city.world.economy.production.herds.get(&id) else {
            continue;
        };
        for (i, ((u, v, angle), a)) in offsets.into_iter().zip(herd).enumerate() {
            if range > 25. && i > 1 {
                break;
            }
            let p = center + along * u + out * v + V::Y * 0.012;
            let seed = noise(a.serial as u32);
            let phase = g.time() * (0.51 + 0.27 * seed) + seed * TAU;
            let yaw = (-out.z).atan2(-out.x) + angle + seed * 0.26;
            let first = m.0.len();
            let sheep = a.species == Species::Sheep;
            if matches!(a.species, Species::Horse | Species::Fowl) {
                let horse = a.species == Species::Horse;
                if horse {
                    figures::draft_horse(m, phase, false, false);
                } else {
                    let body = V::Y * 0.095;
                    let head = V::new(0.06, 0.15 + phase.sin() * 0.02, 0.);
                    oval(m, body, V::new(0.085, 0.064, 0.05), MILK);
                    oval(m, head, V::splat(0.033), CHESTNUT);
                    rod(m, head, head + V::X * 0.06, 0.022, 0.005, ROSE);
                    for side in [-0.024, 0.024] {
                        let foot = V::Z * side;
                        rod(m, foot, body + foot, 0.009, 0.009, CHESTNUT);
                    }
                }
                let (s, c) = yaw.sin_cos();
                for v in &mut m.0[first..] {
                    let (x, z) = (v[0] - if horse { 0.68 } else { 0. }, v[2]);
                    v[0] = p.x + c * x - s * z;
                    v[1] += p.y;
                    v[2] = p.z + s * x + c * z;
                    smooth::turn(v, s, c, 1., 1.);
                }
            } else if range < 16. {
                animal(m, p, yaw, sheep, phase);
            } else {
                // Keep the silhouette and grazing motion at planning height.
                let (s, c) = yaw.sin_cos();
                let axis = V::new(c, 0., s);
                let side = V::new(-s, 0., c);
                let coat = if sheep { MILK } else { CHESTNUT };
                let belly = p + V::Y * 0.28;
                rod(
                    m,
                    belly - axis * 0.23,
                    belly + axis * 0.19,
                    0.27,
                    0.25,
                    coat,
                );
                let neck = belly + axis * 0.18;
                rod(
                    m,
                    neck,
                    neck + axis * 0.19 + V::Y * (phase.sin() * 0.08),
                    0.16,
                    0.14,
                    if sheep { INK } else { MILK },
                );
                for d in [-1., 1.] {
                    for sign in [-1., 1.] {
                        let foot = p + axis * (0.17 * d) + side * (0.075 * sign);
                        rod(m, foot, foot + V::Y * 0.24, 0.04, 0.055, INK);
                    }
                }
            }
            let growth = 0.5 + 0.5 * (a.age as f32 / a.species.maturity_days() as f32).min(1.);
            if growth < 1. {
                for v in &mut m.0[first..] {
                    for j in 0..3 {
                        v[j] = p[j] + (v[j] - p[j]) * growth;
                    }
                }
            }
        }
    }
}
pub(super) fn visit(g: &Meadow) -> Option<Camera> {
    let field = fields(g).min_by(|a, b| {
        a.center
            .distance_squared(g.camera.target)
            .total_cmp(&b.center.distance_squared(g.camera.target))
    })?;
    let look = -field.out * 0.994 - field.along * 0.11;
    Some(Camera {
        target: field.center + V::Y * 0.56 + field.along * 0.28,
        yaw: look.x.atan2(look.z),
        pitch: 0.202,
        radius: 3.88,
    })
}
#[test]
fn pastures_need_a_developed_farm() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    assert!(visit(&g).is_none());
    g.capture("vale_pasture");
    g.hidden = occluders(&g);
    let mut herd = Mesh::default();
    g.city.world.economy.production.herds.clear();
    animate(&g, &mut herd, |_| Some(5.));
    assert!(herd.0.is_empty());
    let site = fields(&g).next().unwrap().id;
    g.city.world.economy.production.farms.insert(
        site,
        observer_sim::meadow::economy::production::Holding {
            fields: 1,
            garden: 1,
            barn: 1,
            pasture: 4,
            orchard: 1,
            paths: 1,
        },
    );
    for species in ["Horse", "Sheep", "Cattle", "Fowl"] {
        let animal=serde_json::from_value(serde_json::json!({"serial":0,"species":species,"origin":site,"age":800,"health":100,"female":true,"training":0,"nursing":0})).unwrap();
        g.city
            .world
            .economy
            .production
            .receive_animal(site, animal)
            .unwrap();
    }
    animate(&g, &mut herd, |_| None);
    assert!(herd.0.is_empty());
    animate(&g, &mut herd, |_| Some(25.));
    let distant = herd.0.len();
    assert!(distant > 0);
    herd.0.clear();
    animate(&g, &mut herd, |_| Some(5.));
    assert!(herd.0.len() > distant);
    assert!(!herd.0.is_empty());
    for v in herd.0 {
        let id = tile(
            ((v[0] + 124.) / 2.).floor() as i32,
            ((v[2] + 124.) / 2.).floor() as i32,
        )
        .unwrap();
        assert_eq!(g.city.world.lots[&g.city.root(id)].kind, Farms);
    }
}
