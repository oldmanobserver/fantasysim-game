use super::super::valley::{block, quad, rect, roof};
use super::*;
type Color = [f32; 3];
const WOOD: Color = [0.22, 0.084, 0.029];
const PLASTER: Color = [0.96, 0.76, 0.46];
const SLATE: Color = [0.073, 0.19, 0.23];
const BRICK: Color = [0.68, 0.13, 0.046];
const ROCK: Color = [0.37, 0.35, 0.29];
pub fn color(k: Use) -> Color {
    match k {
        Road => [0.76, 0.47, 0.20],
        Stone => [0.52, 0.49, 0.42],
        Homes => [0.042, 0.76, 0.26],
        Commerce => [0.035, 0.36, 1.],
        Industry => [1., 0.73, 0.015],
        Farms => [0.95, 0.33, 0.047],
        School => [0.61, 0.29, 0.96],
        Clinic => [0.02, 0.83, 0.83],
        Erase => [1., 0.08, 0.04],
        Inspect => [1., 1., 1.],
    }
}
fn hash(i: u32) -> u32 {
    let n = i.wrapping_mul(0x9e3779b9);
    (n ^ (n >> 16)).wrapping_mul(0x85ebca6b)
}
fn noise(i: u32) -> f32 {
    hash(i) as f32 / u32::MAX as f32
}
pub(super) mod interior;
pub(super) use interior::interior_key;
pub(super) use interior::visit::Visit;
pub(super) use interior::workplace::shelter;
pub(super) use interior::workplace::sports::Audience;
mod regions;
#[cfg(test)]
mod scale_audit;
mod social;
pub(super) mod walking;
mod wilds;
mod world;
pub(super) use world::{
    travel, world_brush, world_buildings, world_groves, world_land, world_occluders, world_people,
};
mod bough;
mod homestead;
fn dedicated(g: &Meadow, id: Id) -> bool {
    let root = g.city.root(id);
    g.city
        .world
        .lots
        .get(&root)
        .is_some_and(|l| l.kind == Homes)
        && g.city.world.plots.get(&root).is_some_and(|plot| {
            plot.cells(root)
                .into_iter()
                .all(|cell| g.city.surface_owner(cell % PLANE) == Some(root))
        })
}
mod canopy;
mod copperdeep;
mod delve;
mod realms;
mod trades;
fn infrastructure(g: &Meadow, m: &mut Mesh) {
    let st = &g.city.world.strata;
    if g.layer == 2 {
        canopy::draw(g, m);
    }
    if g.layer == 0 {
        for &i in &st.trees {
            if g.city.root(i) == i
                && !st.supports.contains(&(i + 2 * PLANE))
                && g.city.surface_owner(i).is_none()
            {
                let p = point(i);
                foliage::planted(
                    m,
                    p + V::Y * g.relief.rise(p),
                    i,
                    false,
                    st.protected.contains(&i),
                );
            }
        }
    }
    for &i in st.terrain.iter().filter(|&&i| floor(i) == g.layer) {
        let p = point(i);
        let q = p - V::Y * 0.033;
        if g.layer == 1 {
            block(m, q - V::Y * 3., 2., 2.99, 2., [0.093, 0.11, 0.12]);
            rect(m, q, 2., 2., [0.344, 0.245, 0.165]);
            for n in adjacent(i).filter(|n| !st.terrain.contains(n)) {
                let edge = (point(n) - p) * 0.5;
                let center = q + edge * 0.93;
                let h = 0.13 + noise(n as u32) * 0.24;
                block(
                    m,
                    center,
                    if edge.x == 0. { 2. } else { 0.14 },
                    h,
                    if edge.z == 0. { 2. } else { 0.14 },
                    [0.19, 0.15, 0.205],
                );
            }
            if st.supports.contains(&i) && !dedicated(g, i) {
                for x in [-0.85, 0.85] {
                    let post = p + V::new(x, 0., -0.85);
                    block(m, post, 0.13, 0.76, 0.13, WOOD);
                    block(m, post + V::Y * 0.72, 0.23, 0.18, 0.23, [1., 0.49, 0.068]);
                    block(m, post + V::Y * 0.9, 0.24, 0.04, 0.24, SLATE);
                }
            }
        } else {
            if g.layer == 2 && dedicated(g, i) {
                continue;
            }
            if g.layer == 2
                && g.city
                    .world
                    .lots
                    .get(&i)
                    .is_some_and(|l| l.kind.road() || l.kind == Homes && l.built())
            {
                continue;
            }
            heights_view::planks(m, q);
            if g.layer == 2 {
                continue;
            }
            for n in adjacent(i).filter(|n| !st.terrain.contains(n)) {
                let off = (point(n) - p) * 0.5;
                let fence = p + off * 0.93;
                let along = V::new(off.z, 0., -off.x);
                for a in [-0.82, 0.82] {
                    block(m, fence + along * a, 0.085, 0.32, 0.085, WOOD);
                }
                block(
                    m,
                    fence + V::Y * 0.23,
                    if off.x == 0. { 2. } else { 0.075 },
                    0.065,
                    if off.z == 0. { 2. } else { 0.075 },
                    WOOD,
                );
            }
            // A loft spans the real property below. Leave existing rooms visible.
            if !g.city.world.lots.contains_key(&(i % PLANE)) && g.city.estate_at(i).is_none() {
                for x in [-0.843, 0.843] {
                    let q = p + V::new(x, 0., -0.84);
                    let span = (height(3) - g.relief.rise(q)).max(0.23);
                    block(m, q - V::Y * span, 0.147, span, 0.147, WOOD);
                }
            }
        }
    }
    if g.layer == 1 {
        copperdeep::draw(g, m);
        for &id in &st.protected {
            let p = point(id);
            m.ring(p.to_array(), 0.57, 0.23, 0.33, 7, [0.31, 0.16, 0.068]);
            m.ring(
                (p + V::Y * 0.33).to_array(),
                0.25,
                0.19,
                0.08,
                7,
                color(Inspect),
            );
        }
    }
    // Multiple links can share an address. Give each a separate gate.
    let mut portals = std::collections::BTreeMap::<Id, Vec<(bool, bool)>>::new();
    for (lift, links) in [(false, &st.stairs), (true, &st.lifts)] {
        for &i in links {
            if (g.layer != 0 && floor(i) != g.layer) || (g.layer == 0 && matches!(floor(i), 1 | 2))
            {
                continue;
            }
            let slot = if g.layer == 0 { i % PLANE } else { i };
            portals
                .entry(slot)
                .or_default()
                .push((lift, !g.city.links(i, lift).is_empty()));
        }
    }
    for (id, links) in portals {
        let width = if links.len() > 1 { 2 } else { 1 };
        let rows = links.len().div_ceil(width);
        let scale = if rows > 1 {
            0.45
        } else if width == 2 {
            0.69
        } else {
            1.
        };
        for (index, (lift, open)) in links.into_iter().enumerate() {
            let offset = |n: usize, count: usize| (2. * n as f32 + 1.) / count as f32 - 1.;
            let p = point(id)
                + V::new(
                    offset(index % width, width),
                    0.,
                    offset(index / width, rows),
                );
            let start = m.0.len();
            match g.layer {
                2 => realms::gate(m, p, lift, open),
                1 if lift
                    && !adjacent(id)
                        .any(|i| g.city.world.lots.get(&i).is_some_and(|l| l.kind == Homes)) =>
                {
                    continue
                } // Industrial hoist drawn in Copperdeep.
                1 if lift => realms::gate(m, p, true, open),
                1 => realms::gate(m, p, lift, open),
                _ => heights_view::portal(m, p, lift, open),
            }
            for v in &mut m.0[start..] {
                v[0] = p.x + (v[0] - p.x) * scale;
                v[2] = p.z + (v[2] - p.z) * scale;
            }
        }
    }
}
mod foliage;
mod landscape;
mod relief;
use landscape::{groves, land};
pub(crate) use relief::Relief;
mod architecture;
mod fountain;
mod garlands;
#[path = "grounds.rs"]
mod grounds;
pub(super) mod institutions;
mod premises;
pub(super) mod public_sites;
use architecture::build;
pub fn occluders(g: &Meadow) -> Vec<Id> {
    if g.close_view() {
        return vec![];
    }
    let cam = g.camera;
    if cam.radius > 15. || cam.pitch > 0.62 || g.climb > 0.45 {
        return vec![];
    }
    let (s, c) = cam.yaw.sin_cos();
    g.city
        .world
        .lots
        .iter()
        .filter_map(|(&id, l)| {
            if floor(id) != g.layer || l.kind.road() || !l.built() {
                return None;
            }
            // Preserve the property being inspected in household and economy reports,
            // even when its rear cells lie between the camera and the entrance.
            if (matches!(g.tray, 13 | 39..=42 | 201..=206) || (16..=36).contains(&g.tray))
                && g.selected.is_some_and(|h| h < SIZE && g.city.root(h) == id)
            {
                return None;
            }
            // A deep home can cross the cutaway ray behind its own door.
            // Keep it visible while the camera is focused on its landing.
            if matches!(g.layer, 1 | 2)
                && l.kind == Homes
                && g.city
                    .world
                    .plots
                    .get(&g.city.root(id))
                    .is_some_and(|plot| {
                        let off = point(plot.front) - cam.target;
                        off.x.abs() <= 1. && off.z.abs() <= 1.
                    })
            {
                return None;
            }
            // A click inside a field or a multi-level home must leave
            // the focused property visible, including its rear cells.
            let cells = g.city.property(id);
            if (l.kind == Farms || matches!(g.layer, 1 | 2) && l.kind == Homes)
                && cells.iter().any(|&cell| {
                    let offset = point(cell) - cam.target;
                    offset.x.abs() <= 1. && offset.z.abs() <= 1.
                })
            {
                return None;
            }
            cells
                .into_iter()
                .any(|cell| {
                    let off = point(cell) - cam.target;
                    let depth = s * off.x + c * off.z;
                    depth > 0.4
                        && depth < cam.radius * cam.pitch.cos() + 0.9
                        && (off.x * c - off.z * s).abs() < 0.93
                        && depth * cam.pitch.tan() < 2.45
                })
                .then_some(id)
        })
        .collect()
}
// One public court on a developed commercial block. The vendor remains
// on its original lot and neither the fountain nor the awning enters a road.
fn courts(g: &Meadow) -> std::collections::BTreeSet<Id> {
    let mut rows = std::collections::BTreeMap::<Id, Vec<Id>>::new();
    for (&id, lot) in &g.city.world.lots {
        if floor(id) == g.layer
            && lot.kind == Commerce
            && lot.built()
            && g.city
                .world
                .plots
                .get(&id)
                .is_some_and(|s| s.width >= 2 && s.depth >= 2)
        {
            if let Some(net) = g.city.district(id) {
                rows.entry(net).or_default().push(id);
            }
        }
    }
    rows.values()
        .filter(|lots| lots.len() >= 2)
        // Leave arenas open for spectators. If the usual second frontage is
        // a pitch, give the fountain to the next eligible shop in the block.
        .filter_map(|lots| {
            lots[1..]
                .iter()
                .chain(&lots[..1])
                .copied()
                .find(|&i| venues::kind(i) != "Skyball arena")
        })
        .collect()
}
// Follow a real, occupied red-roof cottage on the western river road.
// The plot's entrance defines both the end of the walk and its orientation.
pub(super) fn garden_home(g: &Meadow) -> Id {
    g.city
        .world
        .plots
        .iter()
        .filter_map(|(&id, plot)| {
            let lot = &g.city.world.lots[&id];
            let roof = hash(id as u32 + 172) % 7;
            (lot.kind == Homes
                && lot.built()
                && id.is_multiple_of(3)
                && matches!(roof, 0 | 1 | 3 | 5)
                && id / SIDE == 49
                && id % SIDE < 34
                && plot.front + SIDE == id
                && g.city
                    .world
                    .economy
                    .residents
                    .values()
                    .any(|r| r.home == id))
            .then_some(id)
        })
        .max()
        .expect("occupied garden home")
}

// A subset of households re-tile on succession. Read the existing deed
// instead of introducing a second age clock or storing cosmetic state.
pub(super) fn roof_date(city: &City, id: Id) -> Option<u64> {
    if id >= PLANE || !id.is_multiple_of(3) {
        return None;
    }
    let book = &city.world.lineage;
    let owner = book.people.get(&book.owner(id)?)?;
    owner.parent?;
    owner.acquired
}

pub(super) fn mill_view(g: &Meadow) -> Option<Camera> {
    grounds::mill_view(g)
}
pub(super) fn market_view(g: &Meadow) -> Option<Camera> {
    let id = courts(g).into_iter().min_by(|&a, &b| {
        let distance = |i| point(i).distance_squared(g.camera.target);
        distance(a).total_cmp(&distance(b))
    })?;
    let site = g.city.world.plots.get(&id)?;
    let cells = site.cells(id);
    let out = (point(site.front) - point(id)) * 0.5;
    let center = (point(cells[0]) + point(*cells.last()?)) * 0.5 + out * (site.depth as f32 - 1.);
    let along = V::new(out.z, 0., -out.x);
    let side = if (point(id) - center).dot(along) > 0. {
        -along
    } else {
        along
    };
    // Approach from the street, keeping the basin in front of the stall.
    let target = center - side * 0.82 - out * 0.38 + V::Y * 1.03;
    let dir = out * 0.962 - side * 0.273;
    Some(Camera {
        target,
        yaw: dir.x.atan2(dir.z),
        pitch: 0.186,
        radius: 4.05,
    })
}
// A plinth belongs to one parcel. The untouched ground remains visible below
// the downhill edge and the next house may sit on a different course.
fn terrain_follow(g: &Meadow, vertices: &mut [[f32; 6]]) {
    if g.layer == 0 {
        for v in vertices {
            v[1] += g.relief.rise(V::new(v[0], 0., v[2]));
        }
    }
}
fn terrace(g: &Meadow, m: &mut Mesh, start: usize, cells: &[Id], front: Option<Id>) {
    if g.layer != 0 || cells.is_empty() {
        return;
    }
    let mut lo = point(cells[0]);
    let mut hi = lo;
    let mut level = 0_f32;
    let mut low = f32::MAX;
    for &id in cells {
        let p = point(id);
        lo = lo.min(p);
        hi = hi.max(p);
        for d in [V::X + V::Z, V::X - V::Z, -V::X + V::Z, -V::X - V::Z] {
            let h = g.relief.rise(p + d);
            level = level.max(h);
            low = low.min(h);
        }
    }
    for v in &mut m.0[start..] {
        v[1] += level;
    }
    if level - low < 0.025 {
        return;
    }
    let c = (lo + hi) * 0.5;
    let extent = hi - lo + V::splat(1.985);
    let base = c + V::Y * (low - 0.09);
    block(
        m,
        base,
        extent.x,
        level - low + 0.055,
        extent.z,
        [0.32, 0.265, 0.21],
    );
    block(
        m,
        c + V::Y * (level - 0.038),
        extent.x + 0.01,
        0.035,
        extent.z,
        [0.52, 0.44, 0.33],
    );
    if let Some(road) = front {
        let q = point(road);
        let edge = q.clamp(lo, hi);
        let out = (q - edge).normalize_or_zero();
        let mut threshold = edge + out;
        let mut width = 0.77;
        if cells.len() == 100
            && g.city
                .world
                .services
                .sites
                .get(&cells[0])
                .is_some_and(|s| s.kind == services::Kind::Stadium)
        {
            let across = V::new(out.z, 0., -out.x);
            let offset = (threshold - c).dot(across);
            if offset.abs() <= 1.01 {
                threshold -= across * offset;
                width = 3.65;
            }
        }
        let gap = level - g.relief.rise(threshold + out * 0.46);
        if gap > 0.075 {
            g.streets
                .borrow_mut()
                .steps
                .entry(road)
                .or_default()
                .push(-out);
            let steps = (gap / 0.115).ceil().clamp(1., 6.) as usize;
            for n in 0..steps {
                let run = walking::STEP_RUN / steps as f32;
                let h = gap * (1. - (n + 1) as f32 / (steps + 1) as f32);
                let p = threshold + out * (run * (n as f32 + 0.5)) + V::Y * (level - gap - 0.1);
                block(
                    m,
                    p,
                    if out.x == 0. { width } else { run },
                    h + 0.1,
                    if out.z == 0. { width } else { run },
                    [0.52, 0.44, 0.33],
                );
            }
        }
    }
}
// Survey the route before paving. Keep shared edges open through bends and junctions.
fn road_work(m: &mut Mesh, city: &City, id: Id) {
    let p = point(id) + V::Y * 0.025;
    rect(m, p, 2., 2., [0.19, 0.12, 0.075]);
    let mut horizontal = false;
    for axis in [V::X, -V::X, V::Z, -V::Z] {
        if adjacent(id).any(|n| {
            point(n) == point(id) + axis * 2.
                && city.world.lots.get(&n).is_some_and(|l| l.kind.road())
        }) {
            horizontal |= axis.x != 0.;
            continue;
        }
        let along = axis.cross(V::Y);
        let size = axis.abs() * 0.09 + along.abs() * 0.42;
        for offset in [-0.64, 0., 0.64] {
            rect(
                m,
                p + axis * 0.87 + along * offset + V::Y * 0.025,
                size.x,
                size.z,
                [1., 0.79, 0.34],
            );
        }
    }
    // A striped rail across the lane stays legible from overhead and at street height.
    let across = if horizontal { V::Z } else { V::X };
    let along = across.cross(V::Y);
    let stage = city.world.lots[&id].progress;
    if stage > 1 {
        let width = 0.38 * (stage - 1) as f32;
        let size = along.abs() * 1.97 + across * width;
        let earth = if stage < 4 {
            [0.36, 0.22, 0.11]
        } else if city.world.lots[&id].kind == Stone {
            ROCK
        } else {
            [0.63, 0.38, 0.17]
        };
        rect(m, p + V::Y * 0.015, size.x, size.z, earth);
        for i in 0..(6 - stage) {
            let at = p + along * (i as f32 * 0.35 - 0.56) + across * 0.72;
            m.ring(at.to_array(), 0.16, 0.065, 0.15, 5, ROCK);
        }
    }
    let p = p + along * 0.79;
    for side in [-0.51, 0.51] {
        block(m, p + across * side, 0.11, 0.48, 0.11, WOOD);
    }
    let size = across * 0.26 + across.cross(V::Y).abs() * 0.17;
    for i in -2_i32..=2 {
        let paint = if i % 2 == 0 {
            [1., 0.21, 0.025]
        } else {
            [1., 0.93, 0.72]
        };
        block(
            m,
            p + across * (i as f32 * 0.26) + V::Y * 0.29,
            size.x,
            0.21,
            size.z,
            paint,
        );
    }
}

#[test]
fn unfinished_road_markers_clear_when_paved() {
    let id = tile(44, 46).unwrap();
    for kind in [Road, Stone] {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.city.enable_works();
        assert_eq!(g.city.edit(id, id, kind), 1);

        let marked = |mesh: &Mesh| mesh.0.iter().any(|v| v[3..] == [1., 0.21, 0.025]);
        let planned = properties(&g, 0);
        assert!(marked(&planned));
        assert!(!planned.0.iter().any(|v| (17.0..17.5).contains(&v[3])));
        g.city.world.lots.get_mut(&id).unwrap().progress = 6;
        let paved = properties(&g, 0);
        assert!(!marked(&paved));
        assert!(paved.0.iter().any(|v| (17.0..17.5).contains(&v[3])));
    }
}

fn properties(g: &Meadow, layer: Id) -> Mesh {
    let open_site = interior::interior_key(g)
        .filter(|_| layer == g.layer)
        .map(|(id, _)| id);
    let squares = courts(g);
    let mut m = Mesh::default();
    for (&id, &l) in &g.city.world.lots {
        if floor(id) != layer || g.city.root(id) != id {
            continue;
        }
        let plot = g.city.world.plots.get(&id);
        let (w, d) = plot.map_or((1., 1.), |r| (r.width as f32, r.depth as f32));
        let mut p = point(id);
        let front = plot
            .map(|r| r.front)
            .or_else(|| g.city.door(id))
            .map(|i| (point(i) - point(id)) * 0.5);
        if let Some(r) = plot {
            let cells = r.cells(id);
            p = (point(cells[0]) + point(*cells.last().unwrap())) * 0.5 + front.unwrap() * (d - 1.);
        }
        let start = m.0.len();
        if layer == g.layer
            && !squares.contains(&id)
            && g.hidden.binary_search(&id).is_ok()
            && open_site != Some(id)
        {
            for cell in g.city.property(id) {
                rect(&mut m, point(cell), 1.98, 1.98, [0.42, 0.38, 0.25]);
            }
            terrain_follow(g, &mut m.0[start..]);
            continue;
        }
        if g.city.disaster_work(id).is_some() {
            for cell in g.city.property(id) {
                let at = point(cell);
                block(&mut m, at, 1.93, 0.055, 1.93, [0.14, 0.11, 0.09]);
                for j in 0..6 {
                    let n = hash(u32::from(cell) * 7 + j);
                    let offset = V::new(
                        (n % 13) as f32 * 0.1 - 0.6,
                        0.05,
                        ((n / 13) % 13) as f32 * 0.1 - 0.6,
                    );
                    block(
                        &mut m,
                        at + offset,
                        0.37,
                        0.10 + (n % 5) as f32 * 0.065,
                        0.28,
                        [0.38, 0.33, 0.29],
                    );
                }
                if l.kind.road() {
                    for x in [-0.61, 0.61] {
                        block(&mut m, at + V::X * x, 0.11, 0.8, 0.11, [0.26, 0.16, 0.08]);
                    }
                    block(
                        &mut m,
                        at + V::Y * 0.51,
                        1.62,
                        0.23,
                        0.12,
                        [0.93, 0.38, 0.06],
                    );
                } else {
                    block(
                        &mut m,
                        at + V::Z * 0.76,
                        1.51,
                        0.41,
                        0.18,
                        [0.3, 0.23, 0.19],
                    );
                    block(
                        &mut m,
                        at - V::X * 0.72,
                        0.19,
                        0.62,
                        1.64,
                        [0.23, 0.18, 0.15],
                    );
                }
            }
            terrain_follow(g, &mut m.0[start..]);
            continue;
        }
        if l.kind.road() && !l.built() {
            road_work(&mut m, &g.city, id);
            if layer == 0 {
                terrain_follow(g, &mut m.0[start..]);
            }
            continue;
        }
        if matches!(layer, 1 | 2) && l.kind.road() {
            realms::lane(&mut m, g, id);
            continue;
        }
        let private = matches!(l.kind, Homes | Commerce | Industry | Farms) && l.built();
        let operator = if private && l.kind == Homes && layer == 0 {
            g.city.home_design(id)
        } else if private {
            g.city.operator(id)
        } else {
            0
        };
        let style = match operator {
            1 | 2 => operator,
            _ if matches!(layer, 1 | 2) => layer as u8,
            _ => 0,
        };
        let extract = l.kind == Industry && l.built() && g.city.extraction(id);
        let site = if private
            && matches!(l.kind, Commerce | Industry)
            && layer == 0
            && !extract
            && style == 0
        {
            g.city.premises(id)
        } else {
            Default::default()
        };
        let development = if private && l.kind != Homes {
            g.city.business_stage(id)
        } else {
            Default::default()
        };
        let open_hall = open_site == Some(id) && matches!(layer, 1..=3) && l.kind == Homes;
        let distant = !open_hall
            && l.built()
            && !l.kind.road()
            && !l.kind.special()
            && !(layer == 2 && dedicated(g, id))
            && g.detail_center.is_some_and(|center| {
                p.distance_squared(center)
                    > [16.0_f32, 24., 32., 56.][g.visual_detail[4] as usize].powi(2)
            });
        if layer == 3 && private && l.kind == Homes {
            heights_view::loft(&mut m, p, w, d, open_hall);
        } else if distant {
            if matches!(layer, 1 | 2) && l.kind == Homes {
                realms::distant(&mut m, p, layer);
                continue;
            }
            // Preserve parcel scale, access direction and distinct roof palettes
            // while omitting individual fixtures beyond the detailed streets.
            if l.kind == Commerce && venues::kind(id) == "Skyball arena" {
                social::distant_arena(&mut m, p, w, d);
            } else {
                let (walls, tiles, height) = match l.kind {
                    Industry if extract => (WOOD, ROCK, 1.52),
                    Farms if style == 1 => (ROCK, [0.59, 0.25, 0.2], 0.31),
                    Farms if style == 2 => (WOOD, [0.18, 0.43, 0.08], 0.61),
                    Commerce if style == 1 => (ROCK, [0.49, 0.04, 0.14], 0.92),
                    Commerce if style == 2 => (WOOD, [0.02, 0.39, 0.34], 0.92),
                    Industry if style == 2 => (WOOD, [0.12, 0.3, 0.15], 1.18),
                    Homes if style == 1 => (ROCK, SLATE, 0.81),
                    Homes if style == 2 => (PLASTER, [0.03, 0.31, 0.24], 1.19),
                    Farms => (WOOD, BRICK, 0.64),
                    Industry => (ROCK, SLATE, 1.18),
                    Commerce => (PLASTER, BRICK, 0.92),
                    _ => (
                        PLASTER,
                        if id.is_multiple_of(2) { SLATE } else { BRICK },
                        0.77 + 0.23 * noise(id.into()),
                    ),
                };
                rect(
                    &mut m,
                    p + V::Z * (1. - d),
                    1.96 * w,
                    1.96 * d,
                    if l.kind == Farms {
                        [0.51, 0.50, 0.13]
                    } else {
                        [0.35, 0.37, 0.19]
                    },
                );
                let state = if l.kind == Homes {
                    architecture::Facade::at(&g.city, id)
                } else {
                    Default::default()
                };
                let height = if l.kind == Homes {
                    0.15 + state.storeys.max(1) as f32 * interior::rise(g, id)
                } else {
                    (height + 0.56 * f32::from(site.grade))
                        .max((interior::storeys(g, id) - 1) as f32 * 1.2 + 0.78)
                };
                let walls = if state.wear >= 2 || site.wear >= 2 || site.closed {
                    [0.39, 0.315, 0.225]
                } else {
                    walls
                };
                let tiles = if state.grade >= 2 {
                    [0.03, 0.31, 0.24]
                } else {
                    tiles
                };
                let width = (w * 1.58).min(3.0);
                block(&mut m, p, width, height, 1.48, walls);
                roof(&mut m, p + V::Y * height, width + 0.12, 1.62, 0.52, tiles);
            }
        } else if matches!(layer, 1 | 2) && l.kind == Homes && l.built() {
            let state = architecture::Facade::at(&g.city, id);
            let grand = state.grade >= 4 && w >= 3. && d >= 3.;
            if grand {
                grounds::hall_standards(&mut m, p, w, state);
            }
            if layer == 2 {
                let paired = dedicated(g, id) || grand;
                if open_hall {
                    // Avoid a partial cut through the crown, old gallery or a
                    // support. Only the family's actual deck remains exposed.
                    bough::platform(&mut m, p, w, d);
                } else if paired {
                    bough::complex(&mut m, p, id, w, d);
                } else {
                    bough::platform(&mut m, p, w, d);
                    bough::home(&mut m, p, id, w, d);
                }
                if d >= 3. && !paired {
                    canopy::garden_tree(&mut m, p - V::Z * 3.971, id.into());
                    for side in [-1., 1.] {
                        canopy::flowers(
                            &mut m,
                            p + V::new(side * 0.57, 0., -3.62),
                            id as u32 + u32::from(side > 0.),
                        );
                    }
                }
            } else {
                if open_hall {
                    delve::foundation(&mut m, p, w, d);
                } else {
                    delve::home(&mut m, p, id, w, d);
                }
                if grand {
                    delve::arcades(&mut m, p, w, d, state.house);
                }
            }
        } else if l.built() && l.kind.special() && g.city.civic_style(id) != 0 {
            public_sites::local(&mut m, p, l.kind, id, (w, d), g.city.civic_style(id));
        } else if squares.contains(&id) {
            grounds::square(&mut m, p, id, w, d);
        } else if private
            && l.kind == Commerce
            && !site.closed
            && site.wear < 2
            && venues::kind(id) != "Market"
        {
            social::draw(
                &mut m,
                p,
                (w, d),
                id,
                style,
                (site.grade, interior::storeys(g, id)),
                venues::kind(id),
            );
        } else if private && l.kind != Homes && (extract || style != 0) {
            trades::workplace(
                &mut m,
                p,
                (w, d),
                id,
                l.kind,
                (style, development.0),
                extract,
            );
        } else if site.grade > 0
            || site.closed
            || site.wear >= 2
            || site.cooperative
            || site.district
        {
            premises::draw(&mut m, p, l.kind, (w, d), site);
        } else {
            build(&mut m, p, l, id, (w, d), &g.city);
            if private && l.kind == Homes && style != 0 {
                // Keep gardens and foundations under the cultural facade.
                for v in &mut m.0[start..] {
                    if v[3] == 18. {
                        v[5] = style as f32;
                    }
                }
            }
        }
        if private && l.kind != Homes && !distant {
            let state = development;
            if state.0 > 0 || state.1 || state.2 {
                let dedicated = extract
                    || style != 0
                    || (l.kind == Commerce
                        && venues::kind(id) != "Market"
                        && !site.closed
                        && site.wear < 2);
                premises::extension(&mut m, p, l.kind, (w, d), style, state, dedicated);
            }
        }
        if layer == 0 && private {
            if l.kind == Homes
                && style != 0
                && g.detail_center
                    .is_none_or(|center| center.distance(p) < 32.)
            {
                architecture::adorn(&mut m, p, w, style);
            }
            architecture::pennant(&mut m, p, w, g.city.zone_rule(id));
        }
        if open_site == Some(id)
            && l.built()
            && !l.kind.road()
            && (!squares.contains(&id) || interior::visit::room_for(g) == Some(id))
        {
            let remove_from = if open_hall { m.0.len() } else { start };
            interior::reveal(g, &mut m, remove_from, p, id, front);
        }
        if let Some(front) = front.filter(|_| !l.kind.road()) {
            let side = V::new(front.z, 0., -front.x);
            let sign = if (point(id) - p).dot(side) > 0. {
                -1.
            } else {
                1.
            };
            for v in &mut m.0[start..] {
                smooth::turn(v, -front.x, front.z, sign, 1.);
                let x = (v[0] - p.x) * sign;
                let z = v[2] - p.z;
                v[0] = p.x + x * front.z + z * front.x;
                v[2] = p.z + z * front.z - x * front.x;
            }
        }
        if layer == 0 {
            // Empty houses still stand on their original terrace until
            // construction crews leave. Preserve stairs and retaining walls.
            let vacant = l.kind == Homes
                && !l.built()
                && architecture::Facade::at(&g.city, id).vacancy.is_some();
            if let Some(plot) = plot.filter(|_| (l.built() || vacant) && !l.kind.road()) {
                let cells = plot.cells(id);
                // Plant at the finished garden level, including on raised riverfront lots.
                for &cell in &cells {
                    if cell != id && g.city.world.strata.trees.contains(&cell) {
                        foliage::planted(
                            &mut m,
                            point(cell),
                            cell,
                            true,
                            g.city.world.strata.protected.contains(&cell),
                        );
                    }
                }
                terrace(g, &mut m, start, &cells, Some(plot.front));
            } else {
                terrain_follow(g, &mut m.0[start..]);
            }
        }
    }
    m
}
mod skyline;
pub(super) use skyline::HEIGHT;
pub fn buildings(g: &Meadow) -> Mesh {
    let mut m = properties(g, g.layer);
    if g.layer == 0 {
        skyline::draw(g, &mut m);
    }
    harbor::moorings(g, &mut m);
    institutions::draw(g, &mut m);
    let start = m.0.len();
    keep_view::draw(g, &mut m);
    wilds::draw(g, &mut m);
    street_view::draw(g, &mut m);
    terrain_follow(g, &mut m.0[start..]);
    m
}
pub fn brush(g: &Meadow) -> Mesh {
    if g.close_view() {
        return Mesh::default();
    }
    if let Some(id) = g.observation.hover.or(g.observation.selected) {
        if let Some(w) = g
            .observation
            .walkers
            .borrow()
            .iter()
            .find(|w| w.id == id && w.layer == g.layer)
        {
            let mut m = Mesh::default();
            m.ring(
                (w.feet + V::Y * (0.015 - height(g.layer))).to_array(),
                0.18,
                0.15,
                0.003,
                20,
                [1., 0.66, 0.08],
            );
            return m;
        }
    }
    let mut mesh = flat_brush(g);
    if g.layer == 0 {
        for v in &mut mesh.0 {
            v[1] += g.relief.rise(V::new(v[0], 0., v[2]));
        }
    }
    mesh
}
fn flat_brush(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    let st = &g.city.world.strata;
    if g.layer == 1 && (g.build.is_some() || st.terrain.range(PLANE..2 * PLANE).next().is_none()) {
        // Survey lines locate the roads above before the first shaft is cut.
        for (&id, lot) in g.city.world.lots.range(..PLANE) {
            let i = id + PLANE;
            if st.terrain.contains(&i) {
                continue;
            }
            let p = point(i) - V::Y * 0.019;
            if lot.kind.road() {
                rect(&mut m, p, 1.91, 1.91, [0.19, 0.17, 0.22]);
                rect(&mut m, p + V::Y * 0.002, 0.17, 0.17, [0.52, 0.44, 0.29]);
            } else if lot.built() || g.city.root(id) != id {
                rect(&mut m, p, 1.91, 1.91, [0.13, 0.098, 0.135]);
            }
        }
    }
    if let Some(k) = g.facility {
        if let Some(id) = g.hover {
            let ok = g.city.signature_lock(k).is_none()
                && g.city.service_preview(id, k).is_ok()
                && k.cells(id)
                    .is_some_and(|cells| cells.into_iter().all(|i| g.city.vertical_clear(i)));
            for cell in k.cells(id).unwrap_or_else(|| vec![id]) {
                outline(&mut m, cell, if ok { [0.25, 0.95, 0.55] } else { BRICK });
            }
        }
        return m;
    }
    keep_view::preview(g, &mut m);
    if g.estate.is_some() {
        return m;
    }
    street_view::preview(g, &mut m);
    if let Some(id) = g
        .selected
        .filter(|&i| floor(i) == g.layer && g.city.estate_at(i).is_none())
    {
        if let Some(plot) = g.city.world.plots.get(&g.city.root(id)) {
            rect(
                &mut m,
                point(plot.front) + V::Y * 0.08,
                0.58,
                0.58,
                [0.05, 0.93, 1.],
            );
        }
        let cells = g
            .city
            .service_at(id)
            .and_then(|root| g.city.world.services.sites[&root].kind.cells(root))
            .unwrap_or_else(|| g.city.property(id));
        for i in cells {
            outline(&mut m, i, [0.05, 0.93, 1.])
        }
    }
    if !g.guided() && g.layer == 0 {
        for &id in &g.timing.sketch {
            outline(&mut m, id, [0.6, 0.5, 1.]);
        }
    }
    if g.hover.is_some_and(|i| g.city.estate_at(i).is_some())
        && matches!(g.tool, Inspect | Erase)
        && g.build.is_none()
        && g.breach.tab.is_none()
        && g.lantern.tab.is_none()
    {
        return m;
    }
    if g.lantern.tab == Some(lantern::Tab::Street) && g.lantern.editing {
        return m;
    }
    if let Some(b) = g
        .hover
        .filter(|&i| floor(i) == g.layer && g.lesson_allows(i))
    {
        let a = g.stroke.unwrap_or(b);
        if let Some(tool) = g.build {
            match g.city.layer_preview(a, b, tool) {
                Ok(ids) => {
                    let tint = if tool == Build::Remove {
                        color(Erase)
                    } else {
                        [0.034, 0.61, 0.46]
                    };
                    for i in ids {
                        rect(&mut m, point(i) + V::Y * 0.056, 1.91, 1.91, tint);
                        outline(&mut m, i, color(Inspect));
                    }
                }
                Err(_) => {
                    for i in area(a, b, Inspect) {
                        outline(&mut m, i, color(Erase));
                    }
                }
            }
            return m;
        }
        if g.tool.special() {
            if let Some((a, plot)) = g.city.civic_site(a, g.tool) {
                rect(
                    &mut m,
                    point(plot.front) + V::Y * 0.08,
                    0.58,
                    0.58,
                    color(Inspect),
                );
                rect(
                    &mut m,
                    (point(a) + point(plot.front)) * 0.5 + V::Y * 0.08,
                    0.42,
                    0.42,
                    color(Inspect),
                );
                for i in plot.cells(a) {
                    rect(&mut m, point(i) + V::Y * 0.058, 1.95, 1.95, color(g.tool));
                    outline(&mut m, i, PLASTER)
                }
            } else {
                if let Some(plot) = g.city.preview_site(a, g.tool) {
                    for i in plot.cells(a) {
                        outline(&mut m, i, color(Erase));
                    }
                } else {
                    outline(&mut m, a, color(Erase))
                }
            }
            return m;
        }
        if g.tool.road() {
            let plan = g.shaped().then(|| g.paving(b));
            let ids = plan
                .as_ref()
                .map_or_else(|| area(a, b, g.tool), |r| r.path.clone());
            let affordable = plan
                .as_ref()
                .map_or_else(|| g.city.build_cost(a, b, g.tool), |r| r.bill)
                <= g.city.world.finance.available();
            if let Some(r) = plan.as_ref() {
                for &i in &ids {
                    let [x, z] = r.centers.get(&i).copied().unwrap_or_default();
                    let q = if r.centers.contains_key(&i) {
                        point(i) + V::new(f32::from(x) * 0.01, 0., f32::from(z) * 0.01)
                    } else {
                        roads::center(&g.city, i)
                    };
                    rect(
                        &mut m,
                        q + V::Y * 0.105,
                        0.38,
                        0.38,
                        if r.blocked.is_none() && affordable {
                            PLASTER
                        } else {
                            BRICK
                        },
                    );
                }
            }
            let route: std::collections::BTreeSet<_> = ids.iter().copied().collect();
            for &id in &ids {
                let p = point(id) + V::Y * 0.084;
                let valid = affordable
                    && g.city.root(id) == id
                    && g.city.can_zone(id, g.tool)
                    && g.city
                        .world
                        .lots
                        .get(&id)
                        .is_none_or(|l| l.kind.road() || l.progress == 0);
                let highlight = if valid {
                    [0.34, 1., 0.56]
                } else {
                    [1., 0.098, 0.038]
                };
                let ink = if valid {
                    [22., 1., if g.tool == Stone { 1. } else { 0. }]
                } else {
                    BRICK
                };
                rect(&mut m, p, 2., 2., ink);
                for axis in [V::X, -V::X, V::Z, -V::Z] {
                    let next = tile(
                        i32::from(id % SIDE) + axis.x as i32,
                        i32::from(id % PLANE / SIDE) + axis.z as i32,
                    )
                    .map(|v| v + floor(id) * PLANE);
                    if next.is_some_and(|v| route.contains(&v)) {
                        continue;
                    }
                    let edge = p + axis * 0.967 + V::Y * 0.012;
                    let along = V::new(axis.z, 0., -axis.x);
                    let strip = |m: &mut Mesh, q: V, len: f32, t: f32, c| {
                        if axis.x != 0. {
                            rect(m, q, t, len, c)
                        } else {
                            rect(m, q, len, t, c)
                        }
                    };
                    strip(&mut m, edge, 2., 0.075, highlight);
                    strip(&mut m, edge - axis * 0.17, 2., 0.035, [0.81, 0.96, 0.76]);
                    // One optional frontage cell. Never mark occupied land.
                    if let Some(cell) = next.filter(|&i| {
                        valid
                            && g.city.can_zone(i, Homes)
                            && !g.city.world.lots.contains_key(&i)
                            && g.city.service_at(i).is_none()
                    }) {
                        let q = point(cell) + V::Y * 0.043;
                        for j in 0..5 {
                            let at = j as f32 * 0.4 - 0.8;
                            strip(
                                &mut m,
                                q + axis * 0.962 + along * at,
                                0.21,
                                0.035,
                                [0.79, 0.886, 0.69],
                            );
                            strip(
                                &mut m,
                                q + along * 0.963 + axis * at,
                                0.035,
                                0.21,
                                [0.79, 0.886, 0.69],
                            );
                        }
                    }
                }
                if id == a || id == b {
                    let o = p + V::Y * 0.039;
                    m.ring(o.to_array(), 0.349, 0.35, 0.017, 18, highlight);
                    m.ring(
                        (o + V::Y * 0.019).to_array(),
                        0.302,
                        0.,
                        0.019,
                        18,
                        [0.96, 1., 0.89],
                    );
                }
            }
            return m;
        }
        if g.layer == 0
            && g.zone.brush.habitat >= 2
            && matches!(g.tool, Homes | Industry | Commerce | Farms)
            && !g.guided()
        {
            let plan = g.city.zone_plan(a, b, g.tool, g.zone.brush);
            let affordable = g.city.world.finance.available() >= plan.bill;
            for i in area(a, b, g.tool) {
                if affordable
                    && plan
                        .cells
                        .contains(&(i + Id::from(g.zone.brush.habitat - 1) * PLANE))
                {
                    rect(&mut m, point(i) + V::Y * 0.046, 1.94, 1.94, color(g.tool));
                    outline(&mut m, i, PLASTER);
                } else {
                    outline(&mut m, i, BRICK)
                }
            }
            for i in plan.roads {
                outline(&mut m, i % PLANE, [1., 0.67, 0.09])
            }
            return m;
        }
        for id in area(a, b, g.tool) {
            if matches!(g.tool, Inspect | Erase) {
                let parcel = if g.layer == 0 {
                    g.city.surface_owner(id).unwrap_or(id)
                } else {
                    id
                };
                for i in g.city.property(parcel) {
                    outline(&mut m, i, color(g.tool))
                }
                continue;
            }
            let c = color(g.tool);
            let root = g.city.root(id);
            if !g.guided()
                && g.city
                    .world
                    .lots
                    .get(&root)
                    .is_some_and(|l| l.kind == g.tool && l.progress > 0)
                && g.city.extraction(root) == g.zone.brush.extraction
                && g.city.zone_rule(root) != g.zone.brush
                && g.city.permits_vertical(id, g.zone.brush)
            {
                outline(&mut m, id, c);
                continue;
            }
            let occupied = !g.city.can_zone(id, g.tool)
                || !g.city.permits_vertical(id, g.zone.brush)
                || g.city.root(id) != id
                || g.city.world.lots.get(&id).is_some_and(|l| {
                    if l.kind.road() {
                        !g.tool.road()
                    } else {
                        l.progress > 0
                    }
                });
            if occupied {
                outline(&mut m, id, BRICK)
            } else {
                rect(&mut m, point(id) + V::Y * 0.046, 1.94, 1.94, c);
                outline(&mut m, id, [0.93, 0.94, 0.73])
            }
        }
    }
    m
}
fn outline(m: &mut Mesh, id: Id, c: Color) {
    for s in [-1., 1.] {
        rect(m, point(id) + V::new(s * 0.94, 0.064, 0.), 0.08, 1.96, c);
        rect(m, point(id) + V::new(0., 0.064, s * 0.94), 1.96, 0.08, c)
    }
}
// The default template has three open water cells between the two landings.
// Custom crossings keep their bank markers without covering player buildings.
fn channel(g: &Meadow) -> Option<(V, i32, i32)> {
    let ([a, b], _) = g.city.ferry_crossing()?;
    let left = a.min(b);
    if floor(left) != 0 || a.abs_diff(b) != 4 || a / SIDE != b / SIDE {
        return None;
    }
    let center = point(left + 2) + V::Y * 0.03;
    let clear = |row: i32| {
        (1..4).all(|dx| {
            let Some(local) = tile(
                i32::from(left % SIDE) + dx,
                i32::from(left % PLANE / SIDE) + row,
            ) else {
                return false;
            };
            let id = local;
            !g.city.world.lots.contains_key(&id)
                && g.city.service_at(id).is_none()
                && !g.city.castle_reserved(id)
                && !g.city.world.strata.trees.contains(&id)
                && g.city.ready(id)
        })
    };
    if !clear(0) {
        return None;
    }
    let mut lo = 0;
    let mut hi = 0;
    while lo > -2 && clear(lo - 1) {
        lo -= 1
    }
    while hi < 3 && clear(hi + 1) {
        hi += 1
    }
    Some((center, lo, hi))
}
fn ferry(g: &Meadow, m: &mut Mesh) {
    let Some(([a, b], sailing)) = g.city.ferry_crossing() else {
        return;
    };
    let lamp = if sailing {
        [0.18, 0.95, 0.74]
    } else {
        [1., 0.33, 0.08]
    };
    for id in [a, b] {
        if floor(id) != g.layer {
            continue;
        }
        let post = point(id) + V::new(0., 0., -0.78);
        block(m, post, 0.11, 1.05, 0.11, WOOD);
        block(m, post + V::Y * 0.94, 0.31, 0.29, 0.31, lamp);
        block(m, post + V::Y * 1.23, 0.37, 0.07, 0.37, SLATE);
    }
    if g.layer != 0 {
        return;
    }
    let Some((center, lo, hi)) = channel(g) else {
        return;
    };
    let water = center + V::Z * (lo + hi) as f32;
    let length = (hi - lo + 1) as f32 * 2.;
    rect(m, water, 6., length, [-1., 0., 0.]);
    rect(m, water + V::Y * 0.005, 4.8, length, [-1., 0., 0.]);
    let phase = if sailing {
        (g.time() * 0.14).cos()
    } else {
        -1.
    };
    harbor::fleet(m, center, phase, sailing, lo, hi);
}
pub(super) mod figures;
mod flock;
pub(super) fn pasture_view(g: &Meadow) -> Option<Camera> {
    flock::visit(g)
}
mod harbor;
mod mount;
mod smooth;
impl Meadow {
    pub(crate) fn visual_detail(&mut self, detail: [u8; 12]) {
        let detail = detail.map(|v| v.min(3));
        self.vegetation |= detail[2..4] != self.visual_detail[2..4];
        self.world |= detail[4] != self.visual_detail[4];
        self.actors |= detail[5] != self.visual_detail[5];
        self.visual_detail = detail;
    }
}

mod activity;
pub(super) fn expedition_position(g: &Meadow, id: u64) -> Option<(V, Id)> {
    activity::settler(g, id)
        .or_else(|| {
            activity::jobs(g)
                .find(|(who, _)| *who == id)
                .map(|(_, a)| a)
        })
        .map(|a| (a.feet, a.layer))
}
// The founding party is small and is inspected as a group. Keep faces and
// clothing through the street view, then use the distant model per person.
fn settler_detail(range: f32) -> f32 {
    if range <= 26. {
        0.
    } else {
        range
    }
}
#[test]
fn settler_zoom_preserves_identity() {
    for bit in 0..8 {
        let draw = |range| {
            let mut mesh = Mesh::default();
            figures::visitors::resident(
                &mut mesh,
                0.,
                1 << bit,
                17,
                settler_detail(range),
                false,
                None,
            );
            mesh.0
        };
        let close = draw(8.9);
        assert_eq!(close.len(), draw(9.1).len());
        assert!(close == draw(14.));
        assert!(draw(32.).len() < close.len());
    }
}
type Players = std::collections::BTreeMap<u64, (Id, usize)>;
fn people(g: &Meadow, players: &Players) -> Mesh {
    let mut mesh = crowd(g, None, g.layer, players);
    if g.layer == 0 {
        figures::coaches(g, &mut mesh);
        if let Some(camp) = &g.city.world.camp {
            let ground = |x: f32, z: f32| {
                let p = point(camp.site) + V::new(x, 0., z);
                p + V::Y * (g.relief.rise(p) + 0.04)
            };
            for i in 0..camp.cabins().min(camp.people.len() as u32) {
                shelter::camp_cabin(
                    &mut mesh,
                    ground((i as f32 - 0.5) * 2.1, 2.5),
                    -V::Z,
                    camp.home.infill,
                );
            }
            for i in 0..camp.pitched.min(camp.people.len() as u32) {
                shelter::temporary(
                    &mut mesh,
                    ground((i as f32 - 0.5) * 2.1, -1.6),
                    V::Z,
                    false,
                    3,
                );
            }
            for i in 0..(camp.stores.wagons + camp.cargo.wagons).min(camp.people.len() as u32) {
                let at = ground(4.9 + i as f32 * 1.8, 0.);
                if i < camp.cargo.horses + camp.stores.horses {
                    figures::coach_model(
                        &mut mesh,
                        at,
                        V::Z,
                        0.,
                        camp.cargo.food > 0,
                        false,
                        false,
                    );
                } else {
                    figures::cart(&mut mesh, at, V::Z, 0., false, true);
                }
            }
            activity::camp_props(g, &mut mesh);
        }
    }
    if let Some(camp) = &g.city.world.camp {
        for (&id, p) in &camp.people {
            if let Some(a) = activity::settler(g, id).filter(|a| a.layer == g.layer) {
                a.draw(
                    g,
                    &mut mesh,
                    id,
                    p.ancestry,
                    if p.adult() { 1. } else { 0.68 },
                );
            }
        }
    }
    if g.layer == 0 {
        let (camp, cabins) = g.city.refuge_beds();
        if camp + cabins > 0 {
            refuge_view(g, &mut mesh, camp, cabins);
        }
    }
    mesh
}

// Temporary lodging is a town service. Draw occupied beds at vacant roadside
// sites without reserving player land or changing the development plan.
fn refuge_view(g: &Meadow, m: &mut Mesh, camp: usize, cabins: usize) {
    let mut used = std::collections::BTreeSet::new();
    let mut sites = g
        .city
        .world
        .lots
        .range(..PLANE)
        .filter(|(_, l)| l.kind.road())
        .flat_map(|(&road, _)| adjacent(road).map(move |i| (i, road)))
        .filter(|&(i, _)| {
            !g.city.world.lots.contains_key(&i) && g.city.can_zone(i, Homes) && used.insert(i)
        });
    for (cabin, beds) in [(true, cabins), (false, camp)] {
        for first in (0..beds).step_by(3) {
            let Some((id, road)) = sites.next() else {
                return;
            };
            let mut p = point(id);
            let front = (point(road) - p) * 0.5;
            p.y += g.relief.rise(p) + 0.08;
            shelter::temporary(m, p, front, cabin, (beds - first).min(3));
        }
    }
}
#[test]
fn refuge_view_uses_open_roadside_space() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let mut mesh = Mesh::default();
    refuge_view(&g, &mut mesh, 6, 3);
    assert!(mesh.0.is_empty());
    g.city
        .edit(tile(36, 46).unwrap(), tile(56, 46).unwrap(), Road);
    let before = g.city.world.clone();
    refuge_view(&g, &mut mesh, 6, 3);
    assert!(!mesh.0.is_empty());
    assert!(g.city.world == before);
}

// Reuse the actual street positions, including collision offsets and facing.
// Only the visit command needs a list. Normal animation allocates none.
pub(super) fn resident_view(g: &Meadow) -> Option<Camera> {
    let mut poses = Vec::new();
    crowd(g, Some(&mut poses), g.layer, &g.city.active_players());
    let target = g
        .hover
        .filter(|i| floor(*i) == g.layer)
        .map(point)
        .unwrap_or(g.camera.target);
    poses.sort_by(|a, b| {
        a.0.distance_squared(target)
            .total_cmp(&b.0.distance_squared(target))
    });
    poses
        .iter()
        .take(32)
        .filter_map(|&(p, forward)| {
            let right = V::new(forward.z, 0., -forward.x);
            let focus = p + V::Y * 0.288;
            let mut best = None;
            for offset in [0.19_f32, -0.19, 0.71, -0.71, 1.18, -1.18] {
                let (s, c) = offset.sin_cos();
                let look = forward * c + right * s;
                let eye = focus + look * 1.16;
                let Some(local) = tile(
                    ((eye.x + 124.) * 0.5).floor() as i32,
                    ((eye.z + 124.) * 0.5).floor() as i32,
                ) else {
                    continue;
                };
                let id = local + PLANE * g.layer;
                if !g.city.world.lots.get(&id).is_some_and(|l| l.kind.road()) {
                    continue;
                }
                let blocked = poses.iter().any(|&(q, _)| {
                    let d = q - p;
                    let z = d.dot(look);
                    z > 0.115 && z < 1.31 && (d - z * look).length_squared() < 0.059
                });
                if !blocked {
                    best = Some((
                        p.distance_squared(target) + offset.abs() * 0.3,
                        Camera {
                            target: focus,
                            yaw: look.x.atan2(look.z),
                            pitch: 0.155,
                            radius: 1.16,
                        },
                    ));
                    break;
                }
            }
            best
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|v| v.1)
}
fn crowd(g: &Meadow, mut poses: Option<&mut Vec<(V, V)>>, layer: Id, players: &Players) -> Mesh {
    let mut m = Mesh::default();
    // The terrain shader completely hides the lower city from above.
    // Keep riders on shafts, and preserve citywide queries for Visit.
    let hidden_mine = poses.is_none() && layer == 1 && g.elevation() >= 0.;
    let e = &g.city.world.economy;
    // Cull only drawing work. Keep visit selection and simulation citywide.
    let c = g.surface_camera();
    let (s, r) = c.yaw.sin_cos();
    let (h, v) = c.pitch.sin_cos();
    let eye = c.target + c.radius * V::new(v * s, h, v * r);
    let forward = (c.target - eye).normalize();
    let right = V::new(r, 0., -s);
    let up = right.cross(forward);
    let aspect = g.size.0 as f32 / g.size.1.max(1) as f32;
    let large = poses.is_none() && e.residents.len() > 1500;
    let outside = |p: V| {
        let delta = p - eye + V::Y * height(layer);
        let depth = forward.dot(delta);
        let half = depth.max(0.) * 0.39f32.tan();
        depth < -6.
            || right.dot(delta).abs() > half * aspect + 6.
            || up.dot(delta).abs() > half + 6.
    };
    // Reject whole fields before generating animated geometry. Use the
    // same camera and conservative margin as pedestrian culling.
    let visible_range = |mut p: V| {
        if layer == 0 {
            p.y += g.relief.rise(p);
        }
        (!outside(p)).then(|| eye.distance(p + V::Y * height(layer)))
    };
    if !hidden_mine && poses.is_none() && layer == g.layer {
        if let Some(ride) = g.ride.filter(|_| layer == 0) {
            let (eye, forward) = ride.position(&g.city);
            mount::draw(&mut m, eye, forward, ride.stride);
        }
        ferry(g, &mut m);
        grounds::sails(g, &mut m, visible_range);
        flock::animate(g, &mut m, visible_range);
        keep_view::actors(g, &mut m);
        wilds::actors(g, &mut m);
        lantern::actors(g, &mut m);
        terrain_follow(g, &mut m.0);
    }
    let mut traffic = walking::Grid::default();
    if let Some(ride) = g.ride.filter(|_| layer == 0) {
        let (p, dir) = ride.position(&g.city);
        for k in [-0.26, 0.1, 0.46, 0.82] {
            traffic.obstacle(p + dir * k, ride.velocity(&g.city), 0.24);
        }
    }
    let mut occupied = std::collections::BTreeSet::new();
    for (&farm, r) in &e.deliveries {
        if poses.is_some() {
            break;
        }
        if r.at >= SIZE || r.next >= SIZE || floor(r.at) != layer {
            continue;
        }
        if hidden_mine && floor(r.next) == 1 {
            continue;
        }
        let p = world::travel(g, r.at, r.next, g.clock, true) + V::Y * (0.018 - height(layer));
        if large && outside(p) && g.follow != Some(Focus::Freight(farm)) {
            continue;
        }
        let start = m.0.len();
        let dir = roads::center(&g.city, r.next) - roads::center(&g.city, r.at);
        if floor(r.next) != layer {
            block(&mut m, p - V::Y * 0.113, 0.741, 0.112, 0.723, WOOD);
            for side in [-1., 1.] {
                block(&mut m, p + V::Z * side * 0.321, 0.774, 0.049, 0.064, SLATE);
            }
        }
        let moving = !r.blocked && r.at != r.next && floor(r.next) == layer;
        if layer == 0 && r.next < PLANE {
            let forward = dir.try_normalize().unwrap_or(V::X);
            let velocity = if moving { dir } else { V::ZERO };
            for (length, radius) in [(-0.1, 0.24), (0.12, 0.24), (0.32, 0.13), (0.545, 0.15)] {
                traffic.obstacle(p + forward * length, velocity, radius);
            }
        }
        figures::Hauler {
            seed: u32::from(farm),
            range: eye.distance(p + V::Y * height(layer)),
            stride: moving.then(|| (g.time() * 3.).fract()),
        }
        .draw(&mut m, p, dir, g.clock * dir.length(), r.picked, 1.);
        if r.blocked || g.follow == Some(Focus::Freight(farm)) {
            m.ring(
                (p + V::Y * 0.63).to_array(),
                0.02,
                0.12,
                0.19,
                6,
                if r.blocked {
                    color(Erase)
                } else {
                    color(Inspect)
                },
            );
        }
        if layer == 0 && floor(r.next) == 1 {
            world::underground(&mut m.0[start..]);
        }
    }
    let minute = g.city.minute();
    let workers = g.city.estate_workers();
    let mut groups = std::collections::BTreeMap::new();
    let mut audience = g.audience.borrow_mut();
    if layer == 0 {
        audience.prepare(g, poses.is_none().then_some(&mut m));
    }
    let focused = interior_key(g).filter(|&(site, _)| floor(site) == layer);
    let stack = focused.and_then(|_| interior::Stack::new(g, layer));
    let household = focused.and_then(|_| interior::visit::Household::new(g, layer));
    let stations = focused.and_then(|_| interior::visit::Stations::new(g, layer));
    if let Some(stations) = stations.as_ref().filter(|_| poses.is_none()) {
        stations.regional_guest(g, &mut m);
    }
    let civic = focused.and_then(|_| interior::visit::Civic::new(g, layer));
    let indoors = if focused.is_some()
        && poses.is_none()
        && household.is_none()
        && stations.is_none()
        && civic.is_none()
    {
        interior::resident(g, &mut m, layer)
    } else {
        None
    };
    let mut crowd = Vec::new();
    let mut walkers = Vec::new();

    // A resident on a construction shift has one body, including during pick queries.
    let crews: std::collections::BTreeMap<_, _> = activity::jobs(g).collect();
    for (&id, r) in &e.residents {
        if let Some(work) = crews
            .get(&id)
            .filter(|_| !players.contains_key(&id) && !g.city.riding(id) && Some(id) != indoors)
        {
            if layer == work.layer {
                if let Some(list) = &mut poses {
                    list.push((work.feet, work.face));
                } else {
                    let growth = g.city.life_scale(id);
                    let (_, scale) = interior::body_scale(r.ancestry, id as u32, growth);
                    g.observation
                        .walkers
                        .borrow_mut()
                        .push(observation::Walker {
                            id,
                            feet: work.feet + V::Y * height(layer),
                            facing: work.face,
                            layer,
                            eyes: scale * figures::visitors::eyes(r.ancestry),
                        });
                    if !(g.follow == Some(Focus::Person(id)) && g.first_person()) {
                        work.draw(g, &mut m, id, r.ancestry, growth);
                    }
                }
            }
            continue;
        }
        if let Some(&(site, slot)) = players.get(&id) {
            if let Some((feet, facing)) = audience.player(site, g.time(), slot) {
                if layer == 0 {
                    if let Some(list) = &mut poses {
                        list.push((feet, facing));
                    } else {
                        g.observation
                            .walkers
                            .borrow_mut()
                            .push(observation::Walker {
                                id,
                                feet,
                                facing,
                                layer,
                                eyes: 0.51,
                            });
                    }
                }
                continue;
            }
        }
        if r.at >= SIZE
            || r.next >= SIZE
            || floor(r.at) != layer
            || (hidden_mine && floor(r.next) == 1)
            || g.city.riding(id)
            || Some(id) == indoors
        {
            continue;
        }
        let a = roads::center(&g.city, r.at);
        let climbing = floor(r.next) != layer;
        let route = |t: f32| world::travel(g, r.at, r.next, t, false) - V::Y * height(layer);
        let mut pos = route(g.clock) + V::Y * 0.016;
        let delta = if climbing {
            route((g.clock + 0.008).min(1.)) - route((g.clock - 0.008).max(0.))
        } else {
            roads::center(&g.city, r.next) - a
        };
        if large && outside(pos) && g.follow != Some(Focus::Person(id)) {
            continue;
        }
        let idle =
            !climbing && r.target.is_none() && !g.city.evacuating(id) && !g.city.is_guard(id);
        let seed = id as u32;
        let range = eye.distance(pos + V::Y * height(layer));
        let followed = g.follow == Some(Focus::Person(id));
        // A cutaway uses the same crowd rig and selection pass for every occupant.
        if !followed
            && (household.as_ref().is_some_and(|h| h.contains(id))
                || stations.as_ref().is_some_and(|s| s.contains(id))
                || civic.as_ref().is_some_and(|s| s.contains(id)))
        {
            crowd.push((id, r, pos, V::ZERO, range, None));
            continue;
        }
        // People who are home can gather by their own front door. Never
        // synthesize passersby or display a second copy of a staffed role.
        if idle
            && !followed
            && (!(390..1280).contains(&minute)
                || range > 64.
                // Rotate porch gatherings. A resident at home should not
                // stand in the street for the entire daylight period.
                || (g.city.world.ticks + u64::from(hash(seed))) % 48 >= 12
                || workers.contains(&id)
                || g.city.door(r.home) != Some(r.at)
                || g.city.institution_job(id).is_some())
        {
            continue;
        }
        let horizontal = if delta.length_squared() > 0. {
            delta.x.abs() > delta.z.abs()
        } else {
            (point(r.home).z - a.z).abs() >= (point(r.home).x - a.x).abs()
        };
        let along = if horizontal { V::X } else { V::Z };
        let across = if horizontal { V::Z } else { V::X };
        // A frontage can host a conversation or a lone browser. Form an
        // arc around a shared point, with each member facing into the group.
        let tile_seed = hash(u32::from(r.at) ^ g.city.world.seed);
        let cluster = along * ((noise(tile_seed) - 0.5) * 0.96)
            + across * if tile_seed & 64 == 0 { 0.605 } else { -0.605 };
        let mut facing = delta;
        let mut placed = false;
        let gathering = idle && r.at == r.next;
        let member = if gathering {
            let count = groups.entry(r.at).or_insert(0u32);
            if *count > tile_seed % 3 && !followed {
                continue;
            }
            *count += 1;
            *count - 1
        } else {
            0
        };
        let street = layer == 0 && !climbing;
        for j in 0..24 {
            if climbing || street {
                break;
            }
            let key = hash(seed.wrapping_add(j * 131));
            let mut desired = delta;
            let offset = if gathering && j < 6 {
                let theta = std::f32::consts::TAU * noise(tile_seed.rotate_left(8))
                    + member as f32 * 2.34
                    + j as f32 * 0.64;
                let (sn, cs) = theta.sin_cos();
                let arc = along * cs * 0.343 + across * sn * 0.235;
                desired = -arc;
                cluster + arc
            } else {
                let sign = if key & 1 == 0 { -1. } else { 1. };
                desired = if r.at == r.next {
                    -across * sign
                } else {
                    desired
                };
                across * sign * (0.32 + 0.424 * noise(key))
                    + along * (1.44 * noise(key.rotate_left(7)) - 0.72)
            };
            // Stay within the rope rails on a suspended walkway.
            let candidate = pos
                + if layer == 2 && !idle {
                    across * offset.dot(across) * 0.17
                } else {
                    offset
                };
            let cell = (
                (candidate.x * 4.).round() as i32,
                (candidate.z * 4.).round() as i32,
            );
            if occupied.insert(cell) {
                pos = candidate;
                facing = desired;
                placed = true;
                break;
            }
        }
        if street {
            let previous = g
                .approach
                .get(&id)
                .and_then(|&(from, to)| (to == r.at).then_some(from));
            let pose = walking::sample(&g.city, seed, previous, r.at, r.next, g.clock);
            pos = pose.0;
            facing = pose.1;
            placed = true;
        }
        if !placed && gathering && !followed {
            continue;
        }
        let index = if street
            && !r
                .target
                .is_some_and(|i| r.leisure && r.at == r.next && g.city.sport_at(i).is_some())
        {
            let index = walkers.len();
            walkers.push(walking::Pedestrian {
                id,
                position: pos,
                velocity: if r.at != r.next {
                    facing.normalize_or_zero() * 2.
                } else {
                    V::ZERO
                },
            });
            Some(index)
        } else {
            None
        };
        crowd.push((id, r, pos, facing, range, index));
    }
    if layer == 0 {
        let mut memory = g.walking_memory.borrow_mut();
        walking::resolve(
            &g.city,
            &g.streets.borrow(),
            traffic,
            &mut walkers,
            poses.is_none().then_some(&mut memory),
            g.time(),
        );
    }
    for (id, r, mut pos, mut facing, range, index) in crowd {
        let seed = id as u32;
        let followed = g.follow == Some(Focus::Person(id));
        let compact = figures::visitors::short(r.ancestry);
        if let Some(i) = index {
            pos = walkers[i].position;
            if walkers[i].velocity != V::ZERO {
                facing = walkers[i].velocity;
            }
        }
        if layer == 0 && r.next < PLANE {
            pos.y = point(r.at).y + 0.016 + g.relief.rise(pos);
        }
        let mut spectator = None;
        if let Some(root) = r.target.filter(|&i| {
            layer == 0
                && r.leisure
                && r.at == r.next
                && g.city.sport_at(i).is_some()
                && g.city.door(i) == Some(r.at)
        }) {
            if let Some((spot, dir, moving)) = audience.place(g, root, id) {
                pos = spot;
                facing = dir;
                spectator = Some(interior::workplace::sports::watch(g, root, id, moving));
            }
        }
        // Finish the approach to a door before switching to the idle pose.
        let indoor = household
            .as_ref()
            .and_then(|h| h.pose(g, id, &mut pos, &mut facing))
            .or_else(|| stations.as_ref()?.pose(g, id, &mut pos, &mut facing))
            .or_else(|| civic.as_ref()?.pose(g, id, &mut pos, &mut facing))
            .or(spectator);
        if indoor.is_some()
            && spectator.is_none()
            && stack.as_ref().is_some_and(|s| !s.place(g, id, &mut pos))
        {
            continue;
        }
        let indoor = indoor.map(|mut pose| {
            if let (Some(profile), Some(ref mut target)) =
                (figures::visitors::profile(r.ancestry), &mut pose.reach)
            {
                if matches!(profile, 3 | 4 | 7) {
                    target.y = (target.y * 0.783).max(0.73);
                }
            }
            pose
        });
        let walking = indoor.map_or_else(
            || {
                r.at != r.next
                    || index.is_some()
                        && g.approach
                            .get(&id)
                            .is_some_and(|&(a, b)| a != b && b == r.at && a < PLANE)
            },
            |pose| pose.moving,
        );
        let sway = if !walking {
            0.16 * (g.time() * 1.6 + seed as f32).sin()
        } else {
            0.
        };
        let (s, c) = (facing.z.atan2(facing.x) + sway).sin_cos();
        if let Some(list) = &mut poses {
            list.push((pos, V::new(c, 0., s)));
            continue;
        }
        // Cull only after pose collection, so changing quality does not
        // move other walkers or affect the resident camera.
        let detail = g.visual_detail[5] as usize;
        if !followed && range > [48., 76., 125., 175.][detail] {
            continue;
        }
        let first = m.0.len();
        if g.follow == Some(Focus::Person(id)) && !g.observing() {
            m.ring(
                (pos + V::Y * 0.77).to_array(),
                0.01,
                0.1,
                0.16,
                6,
                color(Inspect),
            );
        }

        let start = m.0.len();
        let growth = g.city.life_scale(id);
        let (width, scale) = interior::body_scale(r.ancestry, seed, growth);
        g.observation
            .walkers
            .borrow_mut()
            .push(observation::Walker {
                id,
                feet: pos + V::Y * height(layer),
                layer,
                eyes: scale
                    * figures::visitors::eyes(r.ancestry)
                    * (1. - indoor.map_or(0., |pose| pose.sleep) * 0.8)
                    - indoor.map_or(0., |pose| pose.seated_drop(compact, scale)),
                facing: V::new(c, 0., s),
            });
        if followed && g.first_person() {
            continue;
        }
        let phase = if !walking {
            g.time() * 0.21 + noise(seed)
        } else {
            g.time() * 1.24 + noise(seed)
        };
        figures::visitors::resident(
            &mut m,
            phase,
            r.ancestry,
            g.city.world.seed.wrapping_add(seed),
            if large && !followed && range > 14. {
                27.
            } else {
                range * [1.8, 1.35, 1., 0.75][detail]
            },
            walking,
            indoor,
        );
        if let Some(pose) = indoor {
            pose.prop(&mut m);
        }
        if g.city.is_guard(id) {
            // A blue shield identifies the responder without replacing their resident model.
            let shield =
                figures::carrying_hand(phase, compact, walking) - V::Z * 0.09 - V::Y * 0.22;
            block(&mut m, shield, 0.41, 0.48, 0.06, [0.08, 0.26, 0.65]);
            block(
                &mut m,
                shield - V::Z * 0.035,
                0.08,
                0.48,
                0.016,
                [1., 0.72, 0.21],
            );
        } else if range < 17. && indoor.is_none() {
            if r.basket == 0 && g.city.carrying_goods(id) {
                social::package(&mut m, compact);
            }
            figures::carry(&mut m, phase, compact, r.basket, minute, seed, walking);
        }
        for v in &mut m.0[start..] {
            smooth::turn(v, s, c, 1., scale / width);
            let (x, y) = (v[0] * width, v[1] * scale);
            let (x, y) = indoor.map_or((x, y), |p| p.position(x, y, scale, compact));
            let z = v[2] * width;
            v[0] = pos.x + c * x - s * z;
            v[2] = pos.z + s * x + c * z;
            v[1] = pos.y + y;
        }
        if layer == 0 && floor(r.next) == 1 {
            world::underground(&mut m.0[first..]);
        }
    }
    m
}

// Customs sends an actual wagon and porter through the street network.
// Show each token once at its current stop, even when the crossing is shut.
pub(super) fn exchange(g: &Meadow, m: &mut Mesh, at: Id, porter: bool) {
    let trade = &g.city.world.trade;
    let goal = if porter {
        trade.shop
    } else if trade.wagon_loaded() {
        trade.depot
    } else {
        trade.gate
    };
    let dir = goal.map(|id| point(id) - point(at)).unwrap_or_default();
    let forward = if dir.z.abs() > dir.x.abs() {
        V::Z * dir.z.signum()
    } else if dir.x < 0. {
        -V::X
    } else {
        V::X
    };
    let p = point(at) + V::Y * 0.016 + V::Z * if porter { -0.32 } else { 0.23 };
    let range = figures::distance(g, p);
    let start = m.0.len();
    if !porter {
        figures::Hauler {
            seed: 251,
            range,
            stride: None,
        }
        .draw(m, p, forward, 0., trade.wagon_loaded(), 1.48);
        return;
    }
    let phase = g.time() * 0.21;
    figures::walker(m, phase, false, false, 251, range, false);
    // A leather-bound pack for the porter, with a tied bedroll.
    block(m, V::new(-0.243, 0.668, 0.), 0.255, 0.595, 0.404, WOOD);
    for z in [-0.129, 0.129] {
        block(m, V::new(-0.253, 0.688, z), 0.257, 0.567, 0.044, PLASTER);
    }
    crate::actors::rod(
        m,
        V::new(-0.25, 1.293, -0.235),
        V::new(-0.25, 1.293, 0.235),
        0.089,
        0.089,
        BRICK,
    );
    for v in &mut m.0[start..] {
        smooth::turn(v, forward.z, forward.x, 1., 1.);
        let q = p + (forward * v[0] + V::Y * v[1] + forward.cross(V::Y) * v[2]) * 0.308;
        v[..3].copy_from_slice(&q.to_array());
    }
}

#[test]
fn customs_stays_on_the_correct_stop() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("lantern_cargo");
    let trade = &g.city.world.trade;
    for (at, porter) in [(trade.wagon.unwrap(), false), (trade.porter.unwrap(), true)] {
        let p = point(at);
        let mut m = Mesh::default();
        exchange(&g, &mut m, at, porter);
        assert!(
            m.0.len() > 200
                && m.0
                    .iter()
                    .all(|v| (v[0] - p.x).abs() <= 1. && (v[2] - p.z).abs() <= 1.)
        );
    }
}

fn height_scale(dwarf: bool) -> f32 {
    if dwarf {
        0.264
    } else {
        0.298
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_current_level_draws_properties() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        let base = tile(32, 47).unwrap();
        let below = base + PLANE;
        g.city.build_layer(below, below, Build::Stairs).unwrap();
        let surface = buildings(&g).0.len();
        assert!(surface > 0);
        g.city
            .build_layer(below + 1, below + 2, Build::Dig)
            .unwrap();
        g.city.edit(below + 1, below + 2, Road);
        assert_eq!(surface, buildings(&g).0.len());
        g.layer = 1;
        assert!(buildings(&g).0.len() > surface);
        assert_eq!(point(base), point(below));
        g.layer = 2;
        assert!(buildings(&g).0.is_empty());
    }
    #[test]
    fn bedrock_keeps_the_pick_plane_clear() {
        let m = copperdeep::bedrock();
        assert!(!m.0.is_empty());
        assert!(m.0.iter().all(|v| v[1] < point(0).y));
    }
    #[test]
    fn street_camera_needs_real_people() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        assert!(resident_view(&g).is_none());
        g.capture("vale_faces");
        assert!(g.camera.radius < 2.);
        assert!(!people(&g, &g.city.active_players()).0.is_empty());
    }
    #[test]
    fn visiting_a_family_landing_keeps_adjacent_homes_visible() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        for name in ["vale_digs", "vale_grove"] {
            let mut g = Meadow::new(&t);
            g.capture(name);
            let landing = g.city.organic_focus(g.reading_floor()).unwrap();
            let hidden = world_occluders(&mut g);
            assert!(adjacent(landing).all(|id| !hidden.contains(&id)));
            let home = adjacent(landing).find(|&i| dedicated(&g, i)).unwrap();
            for cell in g.city.property(home) {
                g.camera.target = point(cell);
                assert!(!world_occluders(&mut g).contains(&g.city.root(home)));
            }
        }
    }
    #[test]
    fn distinct_neighborhoods_render_on_their_own_level() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        for (name, layer) in [("free_copperdeep", 1), ("free_boughs", 2)] {
            g.capture(name);
            assert_eq!(g.layer, layer);
            let mesh = buildings(&g);
            assert!(!mesh.0.is_empty());
            assert!(mesh.0.iter().flatten().all(|x| x.is_finite()));
            let world = world_buildings(&mut g);
            assert!(world.0.iter().any(|v| if layer == 1 {
                v[1] < -4.
            } else {
                v[1] > HEIGHT
            }));
            assert_eq!(g.layer, layer);
        }
    }
    #[test]
    fn proportions() {
        let height = |dwarf: bool| {
            let mut m = Mesh::default();
            crate::actors::walker(&mut m, 0.25, dwarf, 46);
            m.0.iter()
                .map(|v| v[1] * height_scale(dwarf))
                .fold(0., f32::max)
        };
        let human = height(false);
        let dwarf = height(true);
        assert!(
            human < 0.63 && human > 0.36 && dwarf < human * 0.8 && dwarf > human * 0.55,
            "human {human} dwarf {dwarf}"
        );
    }
}
