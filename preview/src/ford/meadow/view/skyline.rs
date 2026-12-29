//! Surface landmarks are generated from the same addresses as the playable decks.
use super::*;
use crate::actors::rod;
use std::f32::consts::TAU;

pub(in crate::ford::meadow) const HEIGHT: f32 = 7.6;
const BARK: Color = [0.247, 0.097, 0.042];
const GOLD: Color = [0.95, 0.44, 0.063];

// A service lift on a residential landing does not make it an ore shaft.
pub(super) fn hall(m: &mut Mesh, p: V, open: bool, lift: bool, trade: bool) {
    let q = p - V::Z * 0.441;
    block(m, q, 1.63, 1.257, 0.816, ROCK);
    block(m, q + V::Y * 1.22, 1.762, 0.136, 0.926, GOLD);
    roof(
        m,
        q + V::Y * 1.351,
        1.859,
        0.99,
        0.445,
        if trade { BRICK } else { SLATE },
    );
    delve::arch(m, q + V::new(0., 0.12, 0.415), 0.364, true);
    for j in 0..3 {
        block(
            m,
            p + V::Z * (0.156 + j as f32 * 0.211),
            0.991,
            0.12 - 0.036 * j as f32,
            0.217,
            ROCK,
        );
    }
    for s in [-1., 1.] {
        let pillar = q + V::new(s * 0.681, 0., 0.434);
        block(m, pillar, 0.204, 1.25, 0.225, SLATE);
        block(m, pillar + V::Y * 0.908, 0.252, 0.072, 0.321, GOLD);
        block(
            m,
            pillar + V::new(0., 0.548, 0.119),
            0.126,
            0.26,
            0.115,
            if open { [19., 1., 0.] } else { BRICK },
        );
        if trade {
            block(m, pillar + V::Z * 0.42, 0.319, 0.327, 0.369, WOOD);
            block(
                m,
                pillar + V::new(0., 0.241, 0.42),
                0.337,
                0.034,
                0.383,
                GOLD,
            );
        } else {
            canopy::flowers(m, pillar + V::Z * 0.42, if s > 0. { 13 } else { 24 });
        }
    }
    if lift {
        block(m, q + V::new(0., 1.371, 0.502), 0.221, 0.13, 0.038, GOLD);
    }
}

fn mine(m: &mut Mesh, p: V, stairs: bool, lift: bool, open: bool) {
    let lamp = if open { [1., 0.54, 0.06] } else { BRICK };
    let q = p - V::Z * 0.59;
    block(m, q - V::Y * 0.09, 1.76, 1.49, 0.67, [0.039, 0.024, 0.04]);
    for side in [-1., 1.] {
        let a = q + V::new(side * 0.72, -0.12, 0.32);
        block(m, a, 0.39, 1.64, 0.63, SLATE);
        for h in [0.24, 1.32, 1.51] {
            block(m, a + V::Y * h, 0.44, 0.083, 0.68, GOLD);
        }
        block(m, a + V::new(0., 0.74, 0.34), 0.11, 0.41, 0.06, lamp);
        copperdeep::geode(m, a + V::new(0., 0.15, 0.51), 37, 0.44);
        if stairs {
            block(
                m,
                p + V::new(side * 0.31, 0.04, 0.37),
                0.055,
                0.072,
                1.15,
                GOLD,
            );
        }
        rod(
            m,
            a + V::Y * 1.59,
            q + V::new(0., 1.94, 0.32),
            0.19,
            0.18,
            SLATE,
        );
    }
    if stairs {
        for i in 0..5 {
            block(
                m,
                p + V::new(0., 0.015, i as f32 * 0.21),
                0.91,
                0.061,
                0.11,
                WOOD,
            );
        }
    }
    block(m, q + V::Y * 1.42, 1.92, 0.18, 0.89, ROCK);
    if lift {
        let start = m.0.len();
        copperdeep::lift(m, V::ZERO, open);
        for v in &mut m.0[start..] {
            let a = q + V::new(0., 1.41, 0.35) + V::new(v[0], v[1], v[2]) * 0.69;
            v[..3].copy_from_slice(&a.to_array());
        }
    }
}

fn tree(m: &mut Mesh, p: V, top: V, id: Id) {
    let seed = u32::from(id);
    let fork = top - V::Y * 2.4;
    canopy::limb(
        m,
        &[
            (p - V::Y * 0.4, 0.86),
            (p + V::Y * 0.74, 0.59),
            (fork, 0.45),
            (top, 0.32),
        ],
        9,
        seed,
    );
    for j in 0..7 {
        let (s, c) = (j as f32 * TAU / 7. + noise(seed)).sin_cos();
        let dir = V::new(s, 0., c);

        rod(
            m,
            p + V::Y * 0.85,
            p + dir * 0.94 - V::Y * 0.13,
            0.31,
            0.13,
            BARK,
        );
        let end = top + dir * 1.51 - V::Y * (1.24 + noise(seed + j));
        rod(m, fork, end, 0.246, 0.087, BARK);
        for k in 0..3 {
            let center = end
                + V::new(c, 0., -s) * (k as f32 - 1.) * 0.59
                + V::Y * noise(seed + j + k) * 0.43;
            canopy::leaves(
                m,
                center,
                0.76 + noise(seed + j + k) * 0.45,
                seed + j + k,
                1.,
            );
        }
    }
}

pub(super) fn draw(g: &Meadow, m: &mut Mesh) {
    let st = &g.city.world.strata;
    for (&id, plot) in g.city.world.plots.range(PLANE..3 * PLANE) {
        if dedicated(g, id) {
            homestead::home(g, m, id, plot);
        }
    }
    for &id in st.stairs.union(&st.lifts) {
        if floor(id) != 1 {
            continue;
        }
        let p = point(id);
        let open = |lift| !g.city.links(id, lift).is_empty();
        if adjacent(id).any(|i| dedicated(g, i)) {
            continue;
        }
        let uses = adjacent(id)
            .filter_map(|n| g.city.world.lots.get(&n).map(|l| l.kind))
            .collect::<Vec<_>>();
        if !uses.contains(&Industry)
            && (uses.contains(&Homes) || uses.contains(&Commerce) || uses.contains(&Farms))
        {
            hall(
                m,
                p + V::Y * g.relief.rise(p),
                open(true) || open(false),
                st.lifts.contains(&id),
                !uses.contains(&Homes),
            );
            continue;
        }
        mine(
            m,
            p + V::Y * g.relief.rise(p),
            st.stairs.contains(&id),
            st.lifts.contains(&id),
            open(true) || open(false),
        );
    }
    let range = 2 * PLANE..3 * PLANE;
    if st.terrain.range(range.clone()).next().is_none() {
        return;
    }
    let mut deck = properties(g, 2);
    for v in &mut deck.0 {
        v[1] += HEIGHT;
    }
    m.0.append(&mut deck.0);
    for &id in st.terrain.range(range) {
        let p = point(id);
        let top = p + V::Y * HEIGHT;
        let base = p + V::Y * g.relief.rise(p);
        if dedicated(g, id) {
            continue;
        }
        let lot = g.city.world.lots.get(&id);
        if !lot.is_some_and(|l| l.kind.road() || l.kind == Homes && l.built()) {
            heights_view::planks(m, top - V::Y * 0.033);
        }
        let over_road = lot.is_some_and(|l| l.kind.road());
        let clear = !g.city.world.lots.contains_key(&(id % PLANE))
            && g.city.service_at(id % PLANE).is_none()
            && !g.city.castle_reserved(id % PLANE);
        if st.supports.contains(&id) && !over_road && clear {
            tree(m, base, top, id);
        }
        let stairs = st.stairs.contains(&id);
        let lift = st.lifts.contains(&id);
        if !stairs && !lift {
            continue;
        }
        realms::gate(m, top, lift, !g.city.links(id, lift).is_empty());
        if adjacent(id).any(|i| dedicated(g, i)) {
            continue;
        }
        let root = adjacent(id).find(|n| st.supports.contains(n));
        let axis = root.map_or(-V::Z, |n| (point(n) - p) * 0.5);
        let side = V::new(axis.z, 0., -axis.x);
        let trunk = base + axis * 0.78;
        let apex = top + axis * 0.78;
        rod(m, trunk - V::Y * 0.22, apex, 0.35, 0.25, WOOD);
        if stairs {
            for k in 0..38 {
                let t = k as f32 / 38.;
                let (s, c) = (t * TAU * 2.).sin_cos();
                let a = trunk.lerp(apex, t);
                let end = a + (side * s - axis * c) * 0.65;
                rod(m, a, end, 0.09, 0.105, WOOD);
                rod(m, end, end + V::Y * 0.21, 0.024, 0.022, GOLD);
            }
        }
        for n in adjacent(id).filter(|n| st.terrain.contains(n)) {
            let dest = point(n) + V::Y * HEIGHT;
            let mid = apex.lerp(dest, 0.61) - V::Y * 0.67;
            canopy::limb(
                m,
                &[(apex - V::Y * 2.5, 0.26), (mid, 0.21), (dest, 0.18)],
                7,
                n.into(),
            );
            canopy::leaves(m, mid - V::Y * 0.65, 0.71, n.into(), 2.);
        }
    }
}

#[test]
fn hall_stays_low_even_when_it_has_freight_access() {
    for trade in [false, true] {
        let mut mesh = Mesh::default();
        hall(&mut mesh, V::ZERO, true, true, trade);
        assert!(mesh
            .0
            .iter()
            .all(|v| v[1] < 2. && v.iter().all(|n| n.is_finite())));
        assert!(mesh.0.iter().any(|v| v[3] == 19.));
    }
    let mut shaft = Mesh::default();
    mine(&mut shaft, V::ZERO, true, true, true);
    assert!(shaft.0.iter().any(|v| v[1] > 3.));
}
