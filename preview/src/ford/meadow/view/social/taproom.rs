//! Floor coordinates in real world units. The building grows with the plot,
//! the bar, the patrons and each pair of chairs keep their physical sizes.
use super::*;
use venues::Taproom;

pub(in crate::ford::meadow::view) fn half(plan: Taproom) -> V {
    V::new(
        if plan.wide { 1.49 } else { 0.79 },
        0.,
        if plan.deep { 1.27 } else { 0.62 },
    )
}
pub(in crate::ford::meadow::view) fn table_at(plan: Taproom, i: usize) -> V {
    let h = half(plan);
    if i < plan.indoor_pairs() {
        V::new(
            -h.x * 0.58,
            0.,
            if plan.deep {
                if i == 0 {
                    0.55
                } else {
                    -0.55
                }
            } else {
                0.
            },
        )
    } else {
        let side = if i == plan.indoor_pairs() { -1. } else { 1. };
        V::new(h.x * side * 0.58, 0., h.z + 0.639)
    }
}
pub(in crate::ford::meadow::view) fn stool(m: &mut Mesh, p: V, tint: Color) {
    for x in [-0.052, 0.052] {
        block(m, p + V::X * x, 0.028, 0.142, 0.113, WOOD);
    }
    m.ring((p + V::Y * 0.137).to_array(), 0.094, 0.094, 0.019, 10, WOOD);
    m.ring((p + V::Y * 0.156).to_array(), 0.086, 0.083, 0.006, 10, tint);
}
pub(in crate::ford::meadow::view) fn pair(m: &mut Mesh, p: V, tint: Color) {
    m.ring(p.to_array(), 0.109, 0.064, 0.218, 8, WOOD);
    m.ring((p + V::Y * 0.218).to_array(), 0.194, 0.194, 0.032, 12, WOOD);
    m.ring(
        (p + V::Y * 0.25).to_array(),
        0.187,
        0.187,
        0.009,
        12,
        [0.61, 0.31, 0.12],
    );
    rect(m, p + V::Y * 0.26, 0.091, 0.35, tint);
    for s in [-1., 1.] {
        stool(m, p + V::Z * s * 0.275, tint);
        let mug = p + V::new(0.07 * s, 0.26, 0.092 * s);
        m.ring(mug.to_array(), 0.033, 0.036, 0.069, 8, CREAM);
        m.ring((mug + V::Y * 0.069).to_array(), 0.03, 0.03, 0.002, 8, WOOD);
    }
    m.ring((p + V::Y * 0.26).to_array(), 0.027, 0.022, 0.083, 7, CREAM);
    m.ring(
        (p + V::Y * 0.343).to_array(),
        0.018,
        0.,
        0.052,
        6,
        [1., 0.45, 0.035],
    );
}
pub(in crate::ford::meadow::view) fn patio(m: &mut Mesh, p: V, plan: Taproom, tint: Color) {
    for i in 0..plan.patio_pairs() {
        let q = p + table_at(plan, plan.indoor_pairs() + i);
        pair(m, q, tint);
        let box_at = q + V::X * (q - p).x.signum() * 0.367;
        block(m, box_at, 0.139, 0.142, 0.764, WOOD);
        for j in -2..=2 {
            let leaf = box_at + V::new(0., 0.142, j as f32 * 0.143);
            m.ring(leaf.to_array(), 0.076, 0.056, 0.106, 6, EMERALD);
            m.ring(
                (leaf + V::Y * 0.102).to_array(),
                0.025,
                0.048,
                0.026,
                6,
                if j % 2 == 0 { BERRY } else { CREAM },
            );
        }
    }
}
pub(in crate::ford::meadow::view) fn bar_stool(i: usize) -> V {
    V::new(0.776 + i as f32 * 0.364, 0., 0.266)
}
