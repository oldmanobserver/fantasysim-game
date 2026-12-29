//! Small walkways meet the doors and follow the actual path network.
use super::*;
use crate::actors::rod;

const OAK: Color = [0.34, 0.155, 0.055];
const BRASS: Color = [0.83, 0.405, 0.092];
const LAMP: Color = [1., 0.52, 0.088];

// A platform touching a rear garden is not a path. Only a road edge,
// service frontage or actual front door gets a gangway.
fn entrance(g: &Meadow, id: Id, n: Id) -> bool {
    if g.city.network[id as usize] == SIZE {
        return false;
    }
    if let Some(site) = g.city.service_at(n) {
        return g.city.service_road(site) == Some(id);
    }
    if g.city.world.lots.get(&n).is_some_and(|l| l.kind.road()) {
        return g.city.network[n as usize] == g.city.network[id as usize];
    }
    let root = g.city.root(n);
    root == n
        && g.city
            .world
            .plots
            .get(&root)
            .is_some_and(|plot| plot.front == id)
}

fn arcade(m: &mut Mesh, p: V, axis: V) {
    let side = axis.cross(V::Y);
    let at = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::PI / 10.).sin_cos();
        p + side * c * 0.901 + V::Y * (1.43 + s * 0.711)
    };
    for sign in [-1., 1.] {
        let foot = p + side * sign * 0.902;
        block(m, foot, 0.154, 1.48, 0.154, ROCK);
        for y in [0.05, 1.29] {
            block(m, foot + V::Y * y, 0.201, 0.121, 0.201, BRASS);
        }
    }
    for i in 0..10 {
        rod(
            m,
            at(i),
            at(i + 1),
            0.104,
            0.105,
            if i % 2 == 0 { ROCK } else { SLATE },
        );
    }
    let keystone = at(5);
    block(m, keystone - V::Y * 0.26, 0.162, 0.253, 0.162, BRASS);
    m.ring(
        (keystone - V::Y * 0.441).to_array(),
        0.054,
        0.144,
        0.195,
        6,
        [19., 1., 0.],
    );
}

pub(super) fn lane(m: &mut Mesh, g: &Meadow, id: Id) {
    let p = point(id);
    if floor(id) == 1 {
        for i in 0..4 {
            for j in 0..4 {
                let q = p + V::new(i as f32 * 0.5 - 0.75, -0.04, j as f32 * 0.5 - 0.75);
                block(
                    m,
                    q,
                    0.49,
                    0.04,
                    0.49,
                    [0.26, 0.24, 0.215].map(|f| f * (0.76 + noise(id as u32 + i + j * 7) * 0.38)),
                );
            }
        }
        for n in adjacent(id).filter(|&n| entrance(g, id, n)) {
            let axis = (point(n) - p) * 0.5;
            let side = axis.cross(V::Y);
            let edge = p + axis;
            if g.city.world.lots.get(&n).is_some_and(|l| l.kind.road()) {
                if id < n && (id % SIDE + id % PLANE / SIDE).is_multiple_of(3) {
                    arcade(m, edge, axis);
                }
                for sign in [-1., 1.] {
                    let q = p + axis * 0.5 + side * sign * 0.829;
                    let size = axis.abs() + side.abs() * 0.069;
                    block(m, q + V::Y * 0.003, size.x, 0.017, size.z, BRASS);
                }
            } else {
                let size = axis.abs() * 0.219 + side.abs() * 0.858;
                for j in 0..3 {
                    let q = edge - axis * (0.396 - 0.201 * j as f32);
                    block(m, q, size.x, 0.021 * (j + 1) as f32, size.z, ROCK);
                }
            }
        }
        return;
    }
    m.ring((p - V::Y * 0.21).to_array(), 0.46, 0.68, 0.2, 12, OAK);
    m.ring(
        (p - V::Y * 0.01).to_array(),
        0.68,
        0.,
        0.012,
        12,
        [0.51, 0.272, 0.103],
    );
    for n in adjacent(id).filter(|&n| entrance(g, id, n)) {
        let dir = (point(n) - p) * 0.5;
        if g.city.world.lots.get(&n).is_some_and(|l| l.kind.road()) {
            if id < n {
                bough::bridge(m, p + dir * 0.524, point(n) - dir * 0.524);
            }
            continue;
        }
        let side = V::new(dir.z, 0., -dir.x);
        for k in 0..4 {
            let q = p + dir * (0.49 + 0.15 * k as f32) - V::Y * 0.07;
            let size = dir.abs() * 0.144 + side.abs() * 0.89;
            block(
                m,
                q,
                size.x,
                0.08,
                size.z,
                OAK.map(|f| f * (1.3 + 0.43 * noise(n as u32 + k))),
            );
        }
        for s in [-1., 1.] {
            let a = p + dir * 0.52 + side * s * 0.43;
            rod(m, a - V::Y * 0.11, a + V::Y * 0.36, 0.038, 0.026, OAK);
            m.ring((a + V::Y * 0.32).to_array(), 0.052, 0., 0.117, 6, LAMP);
            rod(
                m,
                a + V::Y * 0.28,
                a + V::Y * 0.19 + dir * 0.48,
                0.018,
                0.018,
                BRASS,
            );
            rod(
                m,
                a - V::Y * 0.19,
                a - V::Y * 0.09 + dir * 0.48,
                0.085,
                0.058,
                OAK,
            );
        }
    }
}

pub(super) fn gate(m: &mut Mesh, p: V, lift: bool, open: bool) {
    let light = if open { [0.011, 0.99, 0.982] } else { BRICK };
    let q = p + V::Z * 0.18;
    for s in [-1., 1.] {
        let foot = q + V::X * 0.37 * s;
        rod(m, foot, foot + V::Y * 0.54, 0.075, 0.042, OAK);
        rod(m, foot + V::Y * 0.54, q + V::Y * 0.84, 0.043, 0.026, BRASS);
    }
    m.ring((q + V::Y * 0.63).to_array(), 0.11, 0., 0.23, 6, light);
    if lift {
        block(m, p, 0.65, 0.16, 0.63, WOOD);
        block(m, p + V::Y * 0.16, 0.68, 0.033, 0.66, BRASS);
    } else {
        for j in 0..6 {
            block(
                m,
                p + V::Z * (j as f32 * 0.116 - 0.31),
                0.58,
                0.044 * (6 - j) as f32,
                0.114,
                OAK,
            );
        }
    }
}

pub(super) fn distant(m: &mut Mesh, p: V, layer: Id) {
    let tree = layer == 2;
    let tint = if tree {
        [0.062, 0.257, 0.14]
    } else {
        [0.11, 0.138, 0.15]
    };
    m.ring(
        p.to_array(),
        0.84,
        0.68,
        1.15,
        8,
        if tree { OAK } else { tint },
    );
    m.ring(
        (p + V::Y * 1.15).to_array(),
        0.93,
        0.,
        if tree { 1.2 } else { 0.38 },
        8,
        tint,
    );
    block(m, p + V::Z * 0.78, 0.29, 0.6, 0.15, LAMP);
}
