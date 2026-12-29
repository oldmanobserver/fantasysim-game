//! A surface garden and its home above or below form one property.
//! Work in a plot-local frame with positive Z toward the street.
use super::*;
use crate::actors::rod;
use std::f32::consts::TAU;

const BARK: Color = [0.251, 0.092, 0.034];
const BRASS: Color = [0.90, 0.44, 0.082];
const HONEY: Color = [19., 1., 0.];
const GRANITE: Color = [0.154, 0.173, 0.216];

fn step(m: &mut Mesh, p: V, s: f32) {
    block(m, p, 0.79 * s, 0.052, 0.316 * s, [0.56, 0.405, 0.24]);
    block(
        m,
        p + V::Y * 0.051,
        0.72 * s,
        0.012,
        0.248 * s,
        [0.75, 0.58, 0.39],
    );
}
fn court(m: &mut Mesh, w: f32, d: f32, id: Id, elf: bool) {
    let seed = u32::from(id);
    rect(
        m,
        V::Y * 0.024,
        w * 2. - 0.04,
        d * 2. - 0.04,
        if elf {
            [0.127, 0.307, 0.035]
        } else {
            [0.259, 0.348, 0.108]
        },
    );
    let end = if elf { 0.7 } else { 0.14 };
    let n = ((d - end) / 0.36).ceil() as u32;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        step(
            m,
            V::new(
                if elf { (TAU * t).sin() * 0.13 } else { 0. },
                0.025,
                d - (d - end) * t,
            ),
            0.98,
        );
    }
    for side in [-1., 1.] {
        let x = side * (w - 0.112);
        block(
            m,
            V::new(x, 0., 0.),
            0.14,
            0.153,
            2. * d - 0.06,
            if elf { BARK } else { GRANITE },
        );
        let post = V::new(side * (w - 0.23), 0., d - 0.25);
        block(m, post, 0.23, 0.48, 0.23, if elf { WOOD } else { ROCK });
        block(m, post + V::Y * 0.46, 0.31, 0.09, 0.31, BRASS);
        m.ring(
            (post + V::Y * 0.55).to_array(),
            0.102,
            0.08,
            0.214,
            6,
            HONEY,
        );
        m.ring((post + V::Y * 0.762).to_array(), 0.158, 0., 0.17, 6, SLATE);
        if w >= 2. {
            for k in 0..d as u32 * 2 {
                let z = d - 0.55 - k as f32 * 0.435;
                canopy::flowers(m, V::new(side * (w - 0.55), 0.04, z), seed + k);
            }
            if elf {
                let q = V::new(side * (w - 0.78), 0.028, d - 0.87);
                m.ring(q.to_array(), 0.446, 0.477, 0.088, 11, ROCK);
                m.ring(
                    (q + V::Y * 0.086).to_array(),
                    0.414,
                    0.,
                    0.018,
                    11,
                    [0.033, 0.445, 0.425],
                );
            }
        }
    }
}
fn stone(m: &mut Mesh, p: V, r: f32, h: f32, seed: u32) {
    let shade = GRANITE.map(|k| k * (0.78 + noise(seed) * 0.89));
    m.ring(p.to_array(), r, r * 0.89, h, 7, shade);
    m.ring(
        (p + V::Y * h).to_array(),
        r * 0.89,
        r * 0.56,
        0.172,
        7,
        ROCK,
    );
    m.ring(
        (p + V::Y * (h + 0.17)).to_array(),
        r * 0.56,
        0.,
        0.046,
        7,
        [0.214, 0.313, 0.103],
    );
}
fn hill(m: &mut Mesh, w: f32, d: f32, id: Id, open: bool) {
    let seed = u32::from(id);
    let scale = 1. + 0.21 * (w.min(d) - 1.);
    let start = m.0.len();
    super::skyline::hall(m, V::ZERO, open, false, false);
    for v in &mut m.0[start..] {
        v[0] *= scale;
        v[1] *= scale;
        v[2] *= scale;
    }
    if d > 1. {
        for row in 0..d as u32 - 1 {
            for col in 0..w as u32 * 2 {
                let k = seed + col * 47 + row;
                let q = V::new((col as f32 + 0.5 - w) * 0.85, 0., -0.95 - row as f32 * 0.93);
                let h = 0.62 + scale * 1.1 + 0.47 * noise(k) - q.x.abs() * 0.42;
                stone(m, q, 0.58, h, k);
            }
        }
        let flue = V::new(0.53, 0., -1.32);
        block(m, flue, 0.33, 2.31 * scale, 0.32, GRANITE);
        block(m, flue + V::Y * (2.31 * scale), 0.464, 0.16, 0.452, BRASS);
    }
    if w >= 2. {
        for side in [-1., 1.] {
            for k in 0..w as u32 - 1 {
                let q = V::new(side * (1.31 + k as f32 * 0.92), 0., -0.22);
                stone(m, q, 0.544, 1.4 + 0.36 * noise(seed + k), seed + k);
                delve::arch(m, q + V::new(0., 0.417, 0.536), 0.202, false);
            }
        }
    }
}

pub(super) fn stair(m: &mut Mesh, p: V, r: f32, h: f32) {
    let at = |t: f32, span: f32| {
        let (x, z) = (t * TAU * 2.).sin_cos();
        p + V::new(x * span, t * h, z * span)
    };
    let n = 52;
    let outside = r + 0.31;
    for i in 0..n {
        let a = i as f32 / n as f32;
        let b = (i + 1) as f32 / n as f32;
        let q = at(a, outside);
        let u = at(b, outside);
        let dy = V::Y * h / n as f32;
        let inner = at(a, r - 0.28);
        quad(
            m,
            [inner, q, u - dy, at(b, r - 0.28) - dy],
            if i % 2 == 0 {
                WOOD
            } else {
                [0.46, 0.21, 0.056]
            },
        );
        quad(m, [q, inner, inner - dy, q - dy], BARK);
        let top = V::Y * 0.27;
        if i % 3 == 0 {
            rod(m, q, q + top, 0.023, 0.02, WOOD);
        }
        let lip = V::Y * 0.039;
        quad(m, [q + top, u + top, u + top + lip, q + top + lip], BRASS);
    }
}
pub(super) fn level(g: &Meadow, cells: &[Id]) -> f32 {
    cells
        .iter()
        .flat_map(|&c| {
            [V::X + V::Z, V::X - V::Z, -V::X + V::Z, -V::X - V::Z]
                .map(move |corner| g.relief.rise(point(c) + corner))
        })
        .fold(0_f32, f32::max)
}
pub(super) fn radius(w: f32, d: f32) -> f32 {
    0.418 + 0.23 * w.min(d)
}
fn great_tree(m: &mut Mesh, w: f32, d: f32, id: Id, h: f32, stairs: bool) {
    let seed = u32::from(id);
    let scale = w.min(d);
    let radius = radius(w, d) - 0.048;
    let crown = V::Y * h;
    let fork = crown - V::Y * 2.48;
    canopy::limb(
        m,
        &[
            (V::NEG_Y * 0.15, radius * 1.32),
            (V::Y * 1.41, radius),
            (fork, radius * 0.77),
            (crown, 0.39),
        ],
        11,
        seed,
    );
    if stairs {
        stair(m, V::ZERO, radius + 0.048, h);
    }
    let reach = (scale * 0.89).min(2.84);
    for k in 0..9 {
        let (s, c) = (k as f32 * TAU / 9. + noise(seed)).sin_cos();
        let dir = V::new(s, 0., c);
        let side = V::new(c, 0., -s);
        let knee = dir * reach * 0.63 + V::Y * 0.441;
        rod(m, V::Y * 1.52, knee, 0.25 * radius, 0.32 * radius, BARK);
        rod(m, knee, dir * reach, 0.32 * radius, 0.092, BARK);
        let end = crown + dir * (0.74 + scale * 0.68) - V::Y * (1.35 + noise(seed + k));
        let elbow = fork.lerp(end, 0.65) + side * 0.25;
        rod(m, fork, elbow, 0.35, 0.22, BARK);
        rod(m, elbow, end, 0.242, 0.13, BARK);
        let support = crown + V::new(s * (w - 0.75), -0.12, c * (d - 0.75));
        rod(m, elbow, support, 0.217, 0.118, BARK);
        for j in 0..3 {
            let p = end + side * (j as f32 - 1.) * 0.58 + V::Y * (noise(seed + 21 * k + j) * 0.68);
            canopy::leaves(
                m,
                p,
                0.51 + scale * 0.22 + noise(seed + 13 * k + j) * 0.43,
                seed + 31 * k + j,
                if k % 3 == 0 { 2. } else { 1. },
            );
        }
    }
}

pub(super) fn home(g: &Meadow, m: &mut Mesh, id: Id, plot: &Plot) {
    let cells = plot.cells(id);
    let center = (point(cells[0]) + point(*cells.last().unwrap())) * 0.5;
    let out = (point(plot.front) - point(id)) * 0.5;
    let right = V::new(out.z, 0., -out.x);
    let (w, d) = (plot.width as f32, plot.depth as f32);
    let elf = floor(id) == 2;
    let start = m.0.len();
    court(m, w, d, id, elf);
    let level = level(g, &cells);
    if elf {
        great_tree(
            m,
            w,
            d,
            id,
            HEIGHT - level,
            g.city.world.strata.stairs.contains(&plot.front),
        );
    } else if g.city.world.lots[&id].built() {
        let open = [true, false]
            .into_iter()
            .any(|lift| !g.city.links(plot.front, lift).is_empty());
        hill(m, w, d, id, open);
    } else {
        build(
            m,
            V::Y * 0.04,
            g.city.world.lots[&id],
            id,
            (1., 1.),
            &g.city,
        );
    }
    for v in &mut m.0[start..] {
        smooth::turn(v, -out.x, out.z, 1., 1.);
        let pos = center + right * v[0] + V::Y * v[1] + out * v[2];
        v[..3].copy_from_slice(&pos.to_array());
    }
    terrace(g, m, start, &cells, Some(plot.front));
}
