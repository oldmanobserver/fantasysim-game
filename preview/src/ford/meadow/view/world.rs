//! All meshes share a datum. Tile addresses still determine ownership,
//! routing and editing. Changing focus never substitutes a different map.
use super::*;
use crate::actors::rod;
use std::f32::consts::TAU;

type Vertex = [f32; 6];
// Above the range reserved by smooth::encode. Decoded in view.wgsl before
// computing normals or material ids, including on cross-level lift cables.
const UNDERGROUND: f32 = 8192.;
pub(super) fn underground(v: &mut [Vertex]) {
    for p in v {
        p[3] += UNDERGROUND;
    }
}
fn place(v: &mut [Vertex], layer: Id) {
    if layer == 0 {
        return;
    }
    let shift = height(layer);
    for p in &mut *v {
        p[1] += shift;
    }
    if layer == 1 {
        underground(v);
    }
}

pub(in crate::ford::meadow) fn world_land(g: &Meadow) -> Mesh {
    let mut m = land(g);
    // Bedrock is identical in all districts. Keep only this immutable layer
    // across handovers. Surface relief and construction still belong to each town.
    static BEDROCK: std::sync::OnceLock<Vec<Vertex>> = std::sync::OnceLock::new();
    let base = BEDROCK.get_or_init(|| {
        let mut base = copperdeep::bedrock();
        place(&mut base.0, 1);
        base.0
    });
    m.0.extend_from_slice(base);
    m
}

// Reuse the level-local builders without cloning the simulation. The input
// level is restored before any picking, camera updates or HUD rendering.
fn assemble(g: &mut Meadow, build: impl Fn(&Meadow) -> Mesh) -> Mesh {
    let focused = g.layer;
    let mut mesh = Mesh::default();
    for layer in 0..4 {
        if layer != 0
            && g.city
                .world
                .strata
                .terrain
                .range(layer * PLANE..(layer + 1) * PLANE)
                .next()
                .is_none()
            && g.city
                .world
                .castle
                .parts
                .range(layer * PLANE..(layer + 1) * PLANE)
                .next()
                .is_none()
            && g.city
                .world
                .lots
                .range(layer * PLANE..(layer + 1) * PLANE)
                .next()
                .is_none()
        {
            continue;
        }
        g.layer = layer;
        let mut part = build(g);
        place(&mut part.0, layer);
        mesh.0.append(&mut part.0);
    }
    g.layer = focused;
    mesh
}
pub(in crate::ford::meadow) fn world_groves(g: &mut Meadow) -> Mesh {
    let mut m = assemble(g, groves);
    crossings(g, &mut m);
    m
}
pub(in crate::ford::meadow) fn world_buildings(g: &mut Meadow) -> Mesh {
    *g.streets.get_mut() = Default::default();
    let mut m = assemble(g, buildings);
    regions::towns(g, &mut m);
    g.cache_room(&m);
    m
}
pub(in crate::ford::meadow) fn world_people(g: &mut Meadow) -> Mesh {
    g.observation.walkers.get_mut().clear();
    let players = g.city.active_players();
    let mut m = assemble(g, |g| people(g, &players));
    regions::traffic(g, &mut m);
    m
}
pub(in crate::ford::meadow) fn world_brush(g: &mut Meadow) -> Mesh {
    let tool = g.layer;
    g.layer = g.reading_floor();
    let mut m = brush(g);
    place(&mut m.0, g.layer);
    g.layer = tool;
    m
}
pub(in crate::ford::meadow) fn world_occluders(g: &mut Meadow) -> Vec<Id> {
    let tool = g.layer;
    g.layer = g.reading_floor();
    let hidden = occluders(g);
    g.layer = tool;
    hidden
}

fn elevation(g: &Meadow, id: Id) -> f32 {
    if id < PLANE {
        g.relief.rise(point(id))
    } else {
        height(floor(id))
    }
}
fn family_tree(g: &Meadow, id: Id) -> Option<(V, V, f32)> {
    let root = adjacent(id)
        .find(|&n| dedicated(g, n) && g.city.world.plots[&g.city.root(n)].front == id)?;
    let root = g.city.root(root);
    let plot = &g.city.world.plots[&root];
    let cells = plot.cells(root);
    let center = (point(cells[0]) + point(*cells.last()?)) * 0.5;
    let rise = homestead::level(g, &cells);
    let out = (point(id) - point(root)) * 0.5;
    let r = homestead::radius(plot.width as f32, plot.depth as f32);
    Some((center + V::Y * rise, out, r))
}

fn landing(g: &Meadow, id: Id) -> (V, V, f32) {
    let mut base = point(id);
    base.y += g.relief.rise(base);
    if floor(id) == 2 {
        if let Some(tree) = family_tree(g, id) {
            return tree;
        }
        let root = adjacent(id).find(|n| g.city.world.strata.supports.contains(n));
        let axis = root.map_or(-V::Z, |n| (point(n) - point(id)) * 0.5);
        return (base + axis * 0.23, V::Z, 0.46);
    }
    (base, V::Z, 0.485)
}

// Return the actual world position, not the projection onto the current
// tool plane. Walking follows the same two turns as the built staircase.
pub(in crate::ford::meadow) fn travel(g: &Meadow, a: Id, b: Id, t: f32, freight: bool) -> V {
    let pa = roads::center(&g.city, a) + V::Y * elevation(g, a);
    let pb = roads::center(&g.city, b) + V::Y * elevation(g, b);
    if floor(a) == floor(b) {
        let mut p = pa.lerp(pb, t);
        if a < PLANE {
            p.y = point(a).y + g.relief.rise(p);
        }
        if floor(a) == 2 && a != b {
            let f = ((t - 0.262) / 0.476).clamp(0., 1.);
            p.y -= 0.09 * (std::f32::consts::PI * f).sin();
        }
        return p;
    }
    let (id, t, start, end) = if a < PLANE {
        (b, t, pa, pb)
    } else {
        (a, 1. - t, pb, pa)
    };
    if freight {
        return start.lerp(end, t) + V::X * (0.39 * (TAU * 0.5 * t).sin());
    }
    let (foot, out, r) = landing(g, id);
    let top = V::new(foot.x, end.y, foot.z);
    let (low, high, u) = if end.y > foot.y {
        (foot, top, t)
    } else {
        (top, foot, 1. - t)
    };
    let f = ((u - 0.14) / 0.72).clamp(0., 1.);
    let (s, c) = (TAU * 2. * f).sin_cos();
    let p = low.lerp(high, f) + (out * c + V::new(out.z, 0., -out.x) * s) * r;
    if t < 0.14 {
        start.lerp(p, t / 0.14)
    } else if t > 0.86 {
        p.lerp(end, (t - 0.86) / 0.14)
    } else {
        p
    }
}

fn crossings(g: &Meadow, m: &mut Mesh) {
    let st = &g.city.world.strata;
    let brass = [0.88, 0.41, 0.069];
    for &id in st.stairs.union(&st.lifts) {
        let first = m.0.len();
        let level = floor(id);
        let base = point(id) + V::Y * g.relief.rise(point(id));
        let deck = point(id) + V::Y * height(level);
        if st.stairs.contains(&id) && level != 2 {
            let bottom = if deck.y < base.y { deck } else { base };
            let span = (deck.y - base.y).abs();
            if span > 0.12 {
                homestead::stair(m, bottom, 0.485, span);
                rod(
                    m,
                    bottom,
                    bottom + V::Y * span,
                    0.214,
                    0.173,
                    if level == 1 { SLATE } else { WOOD },
                );
            }
        }
        if st.lifts.contains(&id) {
            let glow = if g.city.links(id, true).is_empty() {
                BRICK
            } else {
                [19., 1., 0.]
            };
            let hi = base.max(deck);
            let lo = base.min(deck);
            for s in [-1., 1.] {
                let offset = V::new(0.455, 0., 0.324 * s);
                rod(
                    m,
                    lo + offset,
                    hi + offset + V::Y * 0.19,
                    0.029,
                    0.025,
                    SLATE,
                );
                for end in [hi, lo] {
                    m.ring((end + offset).to_array(), 0.061, 0.043, 0.17, 6, brass);
                    m.ring(
                        (end + offset + V::Y * 0.17).to_array(),
                        0.044,
                        0.,
                        0.116,
                        6,
                        glow,
                    );
                }
            }
        }
        if level == 1 {
            underground(&mut m.0[first..]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_mesh_keeps_both_habitats_when_construction_floor_changes() {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.capture("vale_grove");
        g.relief = Relief::bake(&g);
        g.camera.radius = 24.;
        let mine = g.city.organic_focus(1).unwrap();
        let tree = g.city.organic_focus(2).unwrap();
        let original = world_buildings(&mut g);
        assert!(original.0.iter().any(|v| v[1] < -6. && v[3] >= UNDERGROUND));
        assert!(original
            .0
            .iter()
            .any(|v| v[1] > HEIGHT && v[3] < UNDERGROUND));
        for layer in [0, 1, 2, 3] {
            g.layer = layer;
            let mesh = world_buildings(&mut g);
            assert_eq!(g.layer, layer);
            assert_eq!(mesh.0.len(), original.0.len());
            assert!(mesh.0 == original.0);
        }
        for id in [mine, tree] {
            let street = id % PLANE;
            let start = point(street) + V::Y * g.relief.rise(point(street));
            let end = point(id) + V::Y * height(floor(id));
            for freight in [false, true] {
                let at = |t| travel(&g, street, id, t, freight);
                assert!(at(0.).distance(start) < 0.0001);
                assert!(at(1.).distance(end) < 0.0001);
                for n in 0..=100 {
                    let t = n as f32 / 100.;
                    assert!(at(t).distance(travel(&g, id, street, 1. - t, freight)) < 0.0001);
                }
            }
        }
    }
}
