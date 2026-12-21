//! Small walkways meet the doors and follow the actual path network.
use super::*;
use crate::actors::rod;

const OAK: Color = [0.34, 0.155, 0.055];
const BRASS: Color = [0.83, 0.405, 0.092];
const LAMP: Color = [1., 0.52, 0.088];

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
    for n in adjacent(id).filter(|n| g.city.world.strata.terrain.contains(n)) {
        let dir = (point(n) - p) * 0.5;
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
