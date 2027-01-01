//! Roof crowns and street signatures. Dimensions are measured in the same
//! two-unit tiles as the host courtyards, before rotation to their door.
use super::*;

fn beam(m: &mut Mesh, a: V, b: V, r: f32, c: Color) {
    let dir = (b - a).normalize();
    let u = dir
        .cross(if dir.y.abs() > 0.9 { V::Z } else { V::Y })
        .normalize()
        * r;
    let v = dir.cross(u);
    for normal in [u, v, -u, -v] {
        let side = dir.cross(normal);
        quad(
            m,
            [
                a + normal - side,
                a + normal + side,
                b + normal + side,
                b + normal - side,
            ],
            c,
        );
    }
}

pub(in super::super) fn halo(m: &mut Mesh, p: V, r: f32, axis: V, c: Color) {
    let rim = |i: i32| {
        let (s, t) = (i as f32 * std::f32::consts::TAU / 18.).sin_cos();
        p + (axis * s + V::Y * t) * r
    };
    for i in 0..18 {
        beam(m, rim(i), rim(i + 1), 0.032, c)
    }
}

pub(in super::super) fn flag(m: &mut Mesh, q: V, c: Color) {
    block(m, q, 0.051, 1.05, 0.051, WOOD);
    let tip = q + V::Y;
    let corner = tip + V::new(0.4, -0.075, 0.084);
    quad(m, [tip, corner, corner - V::Y * 0.31, tip - V::Y * 0.31], c);
    m.tri(
        corner.to_array(),
        (corner - V::Y * 0.31).to_array(),
        (tip + V::new(0.86, -0.23, 0.)).to_array(),
        c,
    );
    m.ring((tip + V::Y * 0.05).to_array(), 0.082, 0., 0.16, 6, GILT);
}

pub(super) fn dome(m: &mut Mesh, p: V, r: f32, c: Color) {
    for i in 0..5 {
        let arc = |j: i32| (std::f32::consts::FRAC_PI_2 * j as f32 / 5.).sin_cos();
        let (y, w) = arc(i);
        let (top, end) = arc(i + 1);
        m.ring(
            (p + V::Y * y * r).to_array(),
            w * r,
            end.max(0.) * r,
            (top - y) * r,
            12,
            c.map(|v| v * (0.67 + 0.092 * i as f32)),
        );
    }
    m.ring(p.to_array(), r * 1.04, r * 1.04, 0.085, 12, GILT);
}

pub(super) fn crown(m: &mut Mesh, k: Kind, p: V) {
    match k {
        Stadium | Arena | RaceTrack | RuneField | Archery | Pavilion => {}
        Exchange | Mint | Engineering | Merchants | Cathedral | GreatForge | Runes | Vault
        | Masons | Ancestors | SacredGrove | Moonwell | Archive | Druids | LifeTree => {}
        TownHall => {
            flag(m, p + V::new(0., 4.67, 0.38), OXIDE);
            for x in [-1.56, 1.56] {
                let gate = p + V::new(x, 0., 1.54);
                for s in [-1., 1.] {
                    block(m, gate + V::X * s * 0.43, 0.11, 1.1, 0.11, ASH);
                }
                roof(m, gate + V::Y * 1.1, 1.1, 1.12, 0.33, SLATE);
            }
        }
        Bank => {
            let q = p + V::Y * 2.44;
            m.ring((q - V::Y * 0.54).to_array(), 0.73, 0.71, 0.54, 12, IVORY);
            dome(m, q, 0.77, TURQUOISE);
            halo(m, q + V::Y * 0.95, 0.235, V::X, GILT);
        }
        Granary => {
            let mast = p + V::new(-0.62, 0., 0.63);
            block(m, mast, 0.14, 2.82, 0.14, WOOD);
            let tip = mast + V::new(0., 2.71, 1.13);
            beam(m, mast + V::Y * 2.71, tip, 0.072, WOOD);
            beam(m, mast + V::Y * 1.87, tip - V::Z * 0.18, 0.048, WOOD);
            beam(m, tip, tip - V::Y, 0.019, ASH);
            block(m, tip - V::Y * 1.33, 0.39, 0.35, 0.39, OXIDE);
            block(m, tip - V::Y * 1.12, 0.41, 0.059, 0.41, GILT);
        }
        Hospital => {
            let q = p + V::Y * 2.12;
            m.ring((q - V::Y * 0.49).to_array(), 0.62, 0.62, 0.49, 8, IVORY);
            dome(m, q, 0.74, TURQUOISE);
            block(m, q + V::Y * 0.68, 0.163, 0.73, 0.166, IVORY);
            block(m, q + V::Y * 1.03, 0.63, 0.155, 0.166, IVORY);
            for s in [-1., 1.] {
                let q = p + V::new(s * 1.35, 0., 1.54);
                block(m, q, 1.31, 0.26, 0.59, ROCK);
                for i in -2..=2 {
                    m.ring(
                        (q + V::new(i as f32 * 0.22, 0.26, 0.)).to_array(),
                        0.186,
                        0.062,
                        0.24,
                        [6, 7][(i + 2) as usize % 2],
                        [0.153, 0.35, 0.064],
                    );
                }
            }
        }
        University => {
            for x in [-1.54, 1.54] {
                flag(m, p + V::new(x, 3.54, -1.08), SLATE);
            }
            let q = p + V::Z * 0.85;
            for (y, r) in [(0.21, 0.33), (0.58, 0.22), (0.92, 0.1)] {
                m.ring((q + V::Y * y).to_array(), r, r * 0.42, 0.36, 8, IVORY);
                m.ring(
                    (q + V::Y * (y + 0.36)).to_array(),
                    r * 0.45,
                    r,
                    0.07,
                    8,
                    GILT,
                );
            }
        }
        Guild => {
            let q = p + V::Y * 2.82;
            for s in [-1., 1.] {
                beam(
                    m,
                    q + V::X * s * 0.61 - V::Y * 0.43,
                    q - V::X * s * 0.59 + V::Y * 0.61,
                    0.067,
                    WOOD,
                );
                beam(
                    m,
                    q - V::X * s * 0.84 + V::Y * 0.36,
                    q - V::X * s * 0.34 + V::Y * 0.86,
                    0.13,
                    GILT,
                );
                block(m, p + V::new(1.17 * s, 0., 1.78), 0.083, 1.23, 0.083, WOOD);
            }
        }
        Temple => {
            let q = p + V::new(0., 4.3, -0.59);
            halo(m, q, 0.52, V::X, GILT);
            beam(m, q - V::Y * 0.55, q + V::Y * 0.49, 0.045, GILT);
            for i in 0..8 {
                let (x, y) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let dir = V::new(x, y, 0.);
                beam(m, q + dir * 0.52, q + dir * 0.72, 0.042, GILT);
            }
        }
        Library => {
            let center = p + V::new(0., 2.77, 0.);
            for s in [-1., 1.] {
                let a = center + V::new(s * 0.79, 0.38, 0.);
                let b = center + V::new(s * 0.32, 0.31, 0.);
                for (u, v) in [(center, b), (b, a)] {
                    for (y, c) in [(0., WOOD), (0.081, IVORY)] {
                        let d = V::Z * 0.44;
                        quad(
                            m,
                            [
                                u - d + V::Y * y,
                                v - d + V::Y * y,
                                v + d + V::Y * y,
                                u + d + V::Y * y,
                            ],
                            c,
                        );
                        beam(m, u + d + V::Y * y, v + d + V::Y * y, 0.041, c);
                    }
                }
                block(m, p + V::new(s * 0.63, 2.09, 0.), 0.105, 1.02, 0.12, WOOD);
            }
        }
        Academy => {
            let q = p + V::Y * 6.47;
            for axis in [V::X, V::Z] {
                halo(m, q, 0.74, axis, GILT);
            }
            for x in [-1., 1.] {
                beam(
                    m,
                    p + V::Y * 1.46,
                    p + V::new(x * 1.21, 1.46, -0.63),
                    0.19,
                    SLATE,
                );
            }
        }
        Forge => {
            let q = p + V::Z * 1.61;
            for i in -2..=2 {
                block(
                    m,
                    q + V::X * (i as f32 * 0.21) + V::Z * 0.092,
                    0.046,
                    0.66,
                    0.083,
                    SLATE,
                );
            }
            block(m, q + V::Y * 0.62, 1.32, 0.182, 0.48, ROCK);
            for x in [-1.06, 0., 1.06] {
                for y in [2.02, 2.74] {
                    m.ring(
                        (p + V::new(x, y, -0.78)).to_array(),
                        0.438,
                        0.444,
                        0.105,
                        8,
                        SLATE,
                    );
                }
            }
        }
        Grove => {
            for i in 0..7 {
                let (x, z) = (std::f32::consts::TAU * i as f32 / 7.).sin_cos();
                let q = p + V::new(x * 1.35, 2.84 + i as f32 * 0.282, z * 1.35);
                beam(m, p + V::Y * 2.16, q, 0.13, WOOD);
                let light = q - V::Y * 0.45;
                beam(m, q, light, 0.021, GILT);
                m.ring(light.to_array(), 0.132, 0.039, 0.18, 6, [1., 0.52, 0.088]);
            }
        }
        Watch => {
            m.ring((p + V::Y * 2.07).to_array(), 0.98, 1.29, 0.29, 12, ROCK);
            for i in 0..12 {
                let (x, z) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
                block(
                    m,
                    p + V::new(x * 1.13, 2.32, z * 1.13),
                    0.32,
                    0.32,
                    0.32,
                    ASH,
                );
            }
            flag(m, p + V::Y * 4.83, OXIDE);
        }
        Kitchen => {
            for x in [-0.73, 0., 0.73] {
                let q = p + V::new(x, 0.58, 1.12);
                m.ring(q.to_array(), 0.13, 0.23, 0.2, 10, ASH);
                m.ring((q + V::Y * 0.2).to_array(), 0.19, 0.19, 0.01, 10, GILT);
            }
        }
        Shelter => {
            for x in [-0.78, 0.78] {
                let q = p + V::new(x, 0., 1.26);
                block(m, q, 0.49, 0.95, 0.1, WOOD);
                block(m, q + V::Y * 1.05, 0.93, 0.1, 0.62, OXIDE);
            }
        }
        Fire => {
            let base = p + V::new(0.48, 0., 1.64);
            let top = p + V::new(0.88, 2.57, 0.45);
            for s in [-1., 1.] {
                let d = V::X * s * 0.165;
                beam(m, base + d, top + d, 0.046, WOOD);
            }
            for i in 1..10 {
                let q = base.lerp(top, i as f32 / 10.);
                beam(m, q - V::X * 0.16, q + V::X * 0.16, 0.031, GILT);
            }
        }
    }
}
