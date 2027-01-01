//! Emergency lodging, defensive quarters and field supplies.
use super::*;

fn orient(m: &mut Mesh, start: usize, origin: V, front: V) {
    let right = V::new(front.z, 0., -front.x);
    for v in &mut m.0[start..] {
        let q = origin + right * v[0] + V::Y * v[1] + front * v[2];
        v[..3].copy_from_slice(&q.to_array());
    }
}

/// Fit three occupied places without shrinking a bed. A low canopy over
/// the head ends lets an observer see the blankets and central access.
pub(in crate::ford::meadow::view) fn temporary(
    m: &mut Mesh,
    origin: V,
    front: V,
    cabin: bool,
    count: usize,
) {
    build(m, origin, front, cabin, count, OAK);
}
pub(in crate::ford::meadow::view) fn camp_cabin(
    m: &mut Mesh,
    origin: V,
    front: V,
    infill: [u32; 3],
) {
    let wall = match infill
        .iter()
        .enumerate()
        .filter(|(_, q)| **q > 0)
        .max_by_key(|(_, q)| **q)
        .map(|(i, _)| i)
    {
        Some(0) => ROCK,
        Some(1) => COPPER,
        Some(2) => LINEN,
        _ => OAK,
    };
    build(m, origin, front, true, 3, wall);
}
fn build(m: &mut Mesh, origin: V, front: V, cabin: bool, count: usize, wall: [f32; 3]) {
    let start = m.0.len();
    let tint = if cabin { SLATE } else { LINEN };
    block(m, -V::Y * 0.18, 1.85, 0.18, 1.76, ROCK);
    block(
        m,
        V::new(0., 0., -0.796),
        1.782,
        0.715,
        0.064,
        if cabin { wall } else { PLASTER },
    );
    for sign in [-1., 1.] {
        let q = V::X * (sign * 0.864);
        block(
            m,
            q,
            0.062,
            if cabin { 0.32 } else { 0.144 },
            1.625,
            if cabin { wall } else { PLASTER },
        );
        for z in [-0.76, -0.216] {
            block(m, q + V::Z * z, 0.06, 0.785, 0.06, WOOD);
        }
    }
    roof(
        m,
        V::new(0., 0.762, -0.474),
        1.85,
        0.741,
        if cabin { 0.245 } else { 0.413 },
        tint,
    );
    for (i, x) in [-0.577, 0.577, 0.]
        .into_iter()
        .take(count.min(3))
        .enumerate()
    {
        let q = V::new(x, 0., -0.304);
        if cabin {
            bed(m, q, [JADE, BRICK, SLATE][i]);
        } else {
            block(m, q, 0.368, 0.032, 0.723, WOOD);
            block(m, q + V::Y * 0.032, 0.355, 0.037, 0.713, LINEN);
            block(m, q + V::new(0., 0.069, -0.254), 0.289, 0.046, 0.116, IVORY);
            block(
                m,
                q + V::new(0., 0.069, 0.091),
                0.367,
                0.021,
                0.523,
                [JADE, BRICK, SLATE][i],
            );
        }
    }
    pot(m, V::new(-0.58, 0., 0.486), COPPER, WATER);
    block(m, V::new(0.613, 0., 0.504), 0.34, 0.163, 0.257, WOOD);
    block(m, V::new(0.613, 0.163, 0.504), 0.353, 0.026, 0.268, OAK);
    block(m, V::new(0.613, 0.112, 0.64), 0.057, 0.06, 0.021, BRASS);
    // Visible roadside marker even when the canopy hides the beds.
    block(m, V::new(-0.833, 0., 0.725), 0.049, 1.203, 0.049, WOOD);
    block(m, V::new(-0.625, 0.921, 0.725), 0.407, 0.254, 0.036, JADE);
    for i in 0..count.min(3) {
        block(
            m,
            V::new(-0.735 + i as f32 * 0.103, 0.966, 0.744),
            0.054,
            0.151,
            0.016,
            LINEN,
        );
    }
    orient(m, start, origin, front);
}

/// Return false for the ordinary floor and stair so their existing details
/// remain visible. Keep a cross passage through command and supply rooms.
pub(in crate::ford::meadow) fn quarters(
    g: &Meadow,
    m: &mut Mesh,
    id: Id,
    kind: CastleAction,
    p: V,
) -> bool {
    use CastleAction::{Hall, Store};
    if !matches!(kind, Hall | Store) {
        return false;
    }
    let Some(root) = g.city.estate_at(id) else {
        return false;
    };
    let estate = &g.city.world.castle.estates[&root];
    let front = (point(estate.gate) - point(root)).normalize();
    let start = m.0.len();
    let offset = point(id) - point(root);
    let side = offset.dot(V::new(front.z, 0., -front.x));
    let rear = offset.dot(front) < -2.1;
    match (kind, estate.kind) {
        (Hall, CastleKind::Refuge) if rear || floor(id) == 3 => {
            // Sleeping wing. All approaches are from the inner passage.
            for x in [-0.538, 0.538] {
                bed(m, V::new(x, 0., -0.258), JADE);
            }
            pot(m, V::new(-0.551, 0., 0.515), COPPER, WATER);
            seat(m, V::new(0.551, 0., 0.48), JADE);
        }
        (Hall, CastleKind::Refuge) => {
            oven(m, LEFT, estate.staff > 0);
            let q = bench(m, RIGHT);
            pot(m, q, INK, COPPER);
            for p in [NEAR, COUNTER] {
                let q = bench(m, p);
                place(m, q, BRASS);
            }
        }
        (Store, CastleKind::Citadel) if side < 0. => {
            anvil(m, LEFT);
            let q = bench(m, RIGHT);
            hammer(m, q, SLATE);
            for p in [NEAR, COUNTER] {
                block(m, p, 0.336, 0.196, 0.143, OAK);
                for x in [-0.109, 0., 0.109] {
                    let q = p + V::X * x;
                    block(m, q, 0.031, 0.624, 0.032, WOOD);
                    m.ring((q + V::Y * 0.624).to_array(), 0.046, 0., 0.128, 6, SLATE);
                }
            }
        }
        (Store, _) => {
            barrel(m, LEFT, OAK);
            pot(m, RIGHT, COPPER, WATER);
            desk(m, NEAR, JADE);
            let q = bench(m, COUNTER);
            for i in 0..estate.stock.min(6) {
                let v = q + V::new(
                    (f32::from(i % 3) - 1.) * 0.109,
                    f32::from(i / 3) * 0.139,
                    0.,
                );
                block(m, v, 0.099, 0.138, 0.161, OAK);
                block(m, v + V::Y * 0.057, 0.102, 0.024, 0.171, BRASS);
            }
        }
        _ => {
            let tint = if estate.kind == CastleKind::Keep {
                BRICK
            } else {
                SLATE
            };
            desk(m, LEFT, tint);
            let q = bench(m, RIGHT);
            block(m, q, 0.359, 0.012, 0.361, LINEN);
            for i in -1..=1 {
                block(
                    m,
                    q + V::new(i as f32 * 0.095, 0.012, i as f32 * 0.061),
                    0.061,
                    0.031,
                    0.034,
                    JADE,
                );
            }
            if estate.patrol.is_some() {
                gem(m, q + V::new(-0.078, 0.012, 0.093), BRICK);
            }
            for p in [NEAR, COUNTER] {
                seat(m, p, tint);
            }
        }
    }
    orient(m, start, p, front);
    true
}

#[test]
fn occupancy_and_road_facing_fit_both_kinds_of_lodging() {
    for cabin in [false, true] {
        for front in [V::X, -V::X, V::Z, -V::Z] {
            let mut previous = 0;
            for occupants in 1..=3 {
                let mut mesh = Mesh::default();
                temporary(&mut mesh, V::ZERO, front, cabin, occupants);
                assert!(mesh.0.len() > previous);
                previous = mesh.0.len();
                for v in mesh.0 {
                    assert!(v[0].abs() < 1. && v[2].abs() < 1. && v.iter().all(|x| x.is_finite()));
                    let q = V::new(v[0], v[1], v[2]);
                    if q.dot(front) > 0.18 && q.y > 0. {
                        assert!(q.dot(V::Y.cross(front)).abs() > 0.23);
                    }
                }
            }
        }
    }
}
