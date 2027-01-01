//! Street furniture uses local X along the lane and Z across its section.
use super::super::valley::{block, rect};
use super::*;
type Color = [f32; 3];
const WOOD: Color = [0.20, 0.072, 0.023];
const GOLD: Color = [1., 0.59, 0.082];
const CREAM: Color = [1., 0.88, 0.59];
const RED: Color = [0.78, 0.059, 0.03];
const TEAL: Color = [0.013, 0.37, 0.30];
const IRON: Color = [0.06, 0.076, 0.078];
fn trader(m: &mut Mesh, p: V, c: Color) {
    m.ring(p.to_array(), 0.066, 0.048, 0.185, 6, c);
    m.ring(
        (p + V::Y * 0.18).to_array(),
        0.05,
        0.045,
        0.076,
        6,
        [0.82, 0.49, 0.24],
    );
    m.ring((p + V::Y * 0.25).to_array(), 0.092, 0.033, 0.05, 6, WOOD);
}
fn stall(m: &mut Mesh, p: V, tint: Color) {
    block(m, p, 0.62, 0.14, 0.24, WOOD);
    for x in [-0.28, 0.28] {
        block(m, p + V::X * x, 0.027, 0.4, 0.027, WOOD)
    }
    for j in 0..5 {
        let q = p + V::X * (j as f32 - 2.) * 0.14;
        block(
            m,
            q + V::Y * 0.14,
            0.113,
            0.06,
            0.15,
            if j % 2 == 0 { GOLD } else { RED },
        );
        block(
            m,
            q + V::Y * 0.38,
            0.14,
            0.071,
            0.36,
            if j % 2 == 0 { tint } else { CREAM },
        );
    }
    trader(m, p + V::X * 0.46, tint)
}
fn wagon(m: &mut Mesh, p: V, broken: bool) {
    block(m, p + V::Y * 0.07, 0.64, 0.15, 0.254, WOOD);
    for x in [-0.21, 0., 0.21] {
        m.ring(
            (p + V::new(x, 0.22, 0.)).to_array(),
            0.093,
            0.07,
            0.13,
            7,
            CREAM,
        );
        m.ring(
            (p + V::new(x, 0.35, 0.)).to_array(),
            0.07,
            0.018,
            0.033,
            7,
            CREAM,
        );
    }
    for x in [-0.2, 0.2] {
        for z in [-0.145, 0.145] {
            if !(broken && x > 0. && z > 0.) {
                block(m, p + V::new(x, 0., z), 0.14, 0.156, 0.038, IRON)
            }
        }
    }
    trader(m, p + V::X * 0.48, WOOD);
    if broken {
        for x in [-0.59, 0.66] {
            block(m, p + V::X * x, 0.069, 0.23, 0.34, RED);
            block(m, p + V::new(x, 0.23, 0.), 0.071, 0.044, 0.35, CREAM)
        }
    }
}
fn section(g: &Meadow, m: &mut Mesh, id: Id, s: StreetStatus) {
    let start = m.0.len();
    let p = point(id) + V::Y * 0.032;
    let side = if s.verge.is_some_and(|n| n < id) {
        -1.
    } else {
        1.
    };
    let extra = (s.width - 14) as f32 / 7.;
    if extra > 0. {
        // The verge stays reserved as a whole map lot, even where the
        // paving only uses part of it. Mark the unbuilt margin with studs.
        let q = p + V::Z * side * (2. + 0.5 * extra);
        rect(m, q, 1.96, 1.98 - extra, [0.34, 0.44, 0.15]);
        for x in [-0.85, 0.85] {
            block(m, p + V::new(x, 0., side * 2.89), 0.075, 0.15, 0.075, GOLD);
        }
    }
    for sign in [-1., 1.] {
        let e = if sign == side { extra } else { 0. };
        let edge = p + V::Z * sign * (6. / 7. + e);
        block(
            m,
            edge,
            2.,
            0.027,
            2. / 7.,
            if s.locked { GOLD } else { [0.66, 0.59, 0.47] },
        );
        rect(
            m,
            p + V::Z * sign * (4. / 7. + e * 0.5),
            2.,
            2. / 7. + e,
            [0.31, 0.25, 0.21],
        );
        rect(m, p + V::new(0., 0.006, sign * 3. / 7.), 1.85, 0.025, CREAM);
    }
    let lamp = p + V::new(-0.84, 0., 0.82 + if side > 0. { extra } else { 0. });
    let obstacle = |q: V, radius| {
        let d = q - p;
        let point = if s.vertical {
            p + V::new(d.z, 0., -d.x)
        } else {
            q
        };
        g.streets
            .borrow_mut()
            .fixtures
            .obstacle(point, V::ZERO, radius);
    };
    obstacle(lamp, 0.08);
    let power = g.city.lamp_power(id);
    block(m, lamp, 0.04, 0.65, 0.04, IRON);
    m.ring(
        (lamp + V::Y * 0.55).to_array(),
        0.082,
        0.103,
        0.167,
        6,
        if power == 0. {
            [0.24, 0.25, 0.22]
        } else if power >= 1. {
            [1., 0.52, 0.088]
        } else {
            [1., 0.34 + 0.53 * power, 0.1]
        },
    );
    m.ring(
        (lamp + V::Y * 0.717).to_array(),
        0.136,
        0.022,
        0.082,
        6,
        IRON,
    );
    if s.broken {
        obstacle(p - V::Z * 4. / 7., 0.34);
        wagon(m, p - V::Z * 4. / 7., true);
        if s.crew {
            trader(m, p + V::new(-0.41, 0., -0.32), GOLD)
        }
    }
    let mut count = s.occupied;
    for (j, z) in [-4., 4., side * 6., side * 8.]
        .into_iter()
        .take(s.pitches as usize)
        .enumerate()
    {
        if s.broken && j == 0 {
            continue;
        }
        let q = p + V::Z * z / 7. + V::X * if j >= 2 { 0.42 } else { -0.3 };
        match s.phase {
            "Market" | "Music" if count > 0 => {
                obstacle(q, 0.32);
                obstacle(q + V::X * 0.46, 0.10);
            }
            "Deliveries" if j == 0 => obstacle(q, 0.34),
            "Setup" | "Deliveries" => obstacle(q, 0.22),
            "Pack-down" if count > 0 => obstacle(q, 0.22),
            _ => {}
        }
        match s.phase {
            "Market" | "Music" if count > 0 => {
                stall(
                    m,
                    q,
                    if (id as usize + j).is_multiple_of(2) {
                        RED
                    } else {
                        TEAL
                    },
                );
                count -= 1
            }
            "Deliveries" if j == 0 => wagon(m, q, false),
            "Pack-down" if count > 0 => {
                count -= 1;
                block(m, q, 0.41, 0.15, 0.19, WOOD)
            }
            "Setup" | "Deliveries" => block(m, q, 0.41, 0.15, 0.19, WOOD),
            _ => {}
        }
    }
    match s.phase {
        "Procession" => {
            for j in 0..4 {
                let q = p + V::X * (j as f32 * 0.46 - 0.66);
                trader(m, q, RED);
                block(m, q + V::Z * 0.08, 0.026, 0.6, 0.026, WOOD);
                block(m, q + V::new(0.105, 0.45, 0.08), 0.21, 0.16, 0.023, GOLD);
            }
        }
        "Music" => {
            // Festival lanterns use the same power grant as the station lamp.
            for x in [-0.84, 0.84] {
                block(m, p + V::new(x, 0., -0.79), 0.045, 1.18, 0.045, WOOD);
            }
            block(m, p + V::new(0., 1.16, -0.79), 1.75, 0.035, 0.035, WOOD);
            for j in -2i32..=2 {
                let q = p + V::new(j as f32 * 0.34, 1.04, -0.79);
                let lit = (j + 2) as f32 + 0.5 <= 5. * power;
                block(m, q, 0.028, 0.13, 0.028, WOOD);
                m.ring(
                    (q - V::Y * 0.17).to_array(),
                    0.085,
                    0.084,
                    0.18,
                    8,
                    if lit { [1., 0.60, 0.14] } else { RED },
                );
            }
            obstacle(p, 0.46);
            block(m, p, 0.9, 0.09, 0.52, WOOD);
            trader(m, p + V::Y * 0.09, [0.011, 0.99, 0.982]);
            trader(m, p + V::new(-0.3, 0.09, 0.), RED);
            m.ring((p + V::X * 0.16).to_array(), 0.088, 0.091, 0.15, 8, GOLD);
        }
        "Emergency" => trader(m, p, RED),
        _ => {}
    }
    if s.vertical {
        for v in &mut m.0[start..] {
            let (x, z) = (v[0] - p.x, v[2] - p.z);
            v[0] = p.x + z;
            v[2] = p.z - x;
        }
    }
}
pub fn draw(g: &Meadow, m: &mut Mesh) {
    if g.layer != 0 {
        return;
    }
    let minute = if g.lantern.tab == Some(super::lantern::Tab::Street) {
        g.lantern.phase
    } else {
        None
    }
    .unwrap_or(g.city.minute());
    for id in g.city.street_lamps() {
        section(g, m, id, g.city.street_status(id, minute))
    }
}
pub fn preview(g: &Meadow, m: &mut Mesh) {
    if !g.lantern.editing || g.lantern.tab != Some(super::lantern::Tab::Street) {
        return;
    }
    let Some(b) = g.hover else { return };
    let a = g.stroke.unwrap_or(b);
    let (cells, tint) = match g.city.street_preview(a, b, g.lantern.street) {
        Ok(cells) => (cells, [0.09, 1., 0.74]),
        Err(_) => (area(a, b, Road), RED),
    };
    for id in cells {
        let p = point(id) + V::Y * 0.088;
        for sign in [-0.95, 0.95] {
            rect(m, p + V::X * sign, 0.085, 2., tint);
            rect(m, p + V::Z * sign, 2., 0.085, tint);
        }
    }
}
