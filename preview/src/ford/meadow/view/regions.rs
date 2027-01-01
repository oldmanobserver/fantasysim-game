//! Foreign land is never assigned local tile ids. Rebuild its blocks only
//! when the council, population or the observation distance changes.
use super::*;
use crate::ford::meadow::regions::caravan_pose;

pub(super) fn towns(g: &Meadow, m: &mut Mesh) {
    if g.city.region_independent() {
        let site = g.city.district_number();
        let n = g.city.region_size().unwrap().side();
        for (other, i, linked) in g.city.border_roads(site) {
            let delta = i32::from(other) - i32::from(site);
            let outward = if delta.abs() == i32::from(n) {
                V::Z
            } else {
                V::X
            } * delta.signum() as f32;
            let p = point(i);
            let foot = p + V::Y * g.relief.rise(p) + outward * 1.22;
            let color = if linked {
                [0.16, 0.86, 0.52]
            } else {
                [1., 0.59, 0.11]
            };
            block(m, foot, 0.21, 1.72, 0.21, WOOD);
            block(m, foot + V::Y * 1.50, 0.45, 0.41, 0.45, color);
        }
        return;
    }
    let seed = g.city.world.seed;
    for state in g.city.reaches() {
        let [x, z] = state.capital();
        let center = V::new(x, 0.54, z);
        let dir = x.signum();
        let close = dir * g.camera.target.x > 174.;
        let road = if state.east {
            [0.38, 0.30, 0.26]
        } else {
            [0.58, 0.39, 0.18]
        };
        let roof_dye = if state.east { BRICK } else { SLATE };
        let t = state.towns;
        let south = (t / 2) as f32 * 12.;
        let north = ((t - 1) / 2) as f32 * 12.;
        rect(
            m,
            center + V::Z * (south - north) * 0.5,
            1.7,
            south + north + 9.,
            road,
        );
        if state.east {
            let post = V::new(125.6, 0.54, z);
            for offset in [-1.65, 1.65] {
                let foot = post + V::Z * offset;
                block(m, foot, 0.39, 2.4, 0.39, ROCK);
                block(m, foot + V::Y * 2.4, 0.45, 0.34, 0.45, [1., 0.53, 0.1]);
            }
            block(m, post + V::Y * 2.1, 0.39, 0.28, 3.4, WOOD);
        }
        // This portion of the Copper Road crosses the market at sale.
        rect(m, center + V::new(-dir * 4., 0.004, 0.), 44., 1.8, road);
        for j in 0..t {
            let [x, z] = state.village(j);
            let pos = V::new(x, 0.55, z);
            if j > 0 {
                rect(m, pos, 29., 1.65, road);
            }
            for k in 0..state.homes(j) {
                let key = seed.wrapping_add(73 * j + k + 300);
                let across = if k.is_multiple_of(2) { 1. } else { -1. };
                let side = if k < 6 { -1. } else { 1. };
                let along = if k < 6 { k / 2 } else { (k - 6) / 2 };
                let p = pos + V::new(across * (4. + along as f32 * 3.3), 0., side * 2.8);
                rect(m, p, 2.97, 3.45, [0.3, 0.44, 0.09]);
                rect(m, p + V::new(0., 0.009, -side * 1.2), 0.68, 1.9, road);
                if close && (g.camera.target.z - z).abs() < 28. {
                    architecture::cottage(
                        m,
                        p,
                        Homes,
                        (key % 12000) as Id + if state.east { PLANE } else { 2 * PLANE },
                        false,
                    );
                } else {
                    block(m, p, 1.5, 1.36, 1.5, PLASTER);
                    roof(m, p + V::Y * 1.36, 1.72, 1.86, 0.88, roof_dye);
                }
            }
            let bazaar = pos + V::new(-1.94, 0., -1.92);
            if state.isolated {
                block(m, bazaar, 1.35, 0.37, 1., WOOD);
            } else {
                architecture::stall(m, bazaar, (j + 52) as Id);
            }
            let town = g.city.settlement(state.east);
            for a in [-1., 1.] {
                if !town.families.is_empty() {
                    if a < 0. {
                        if j < town.smithies {
                            let shop = pos + V::new(-13.72, 0., 2.78);
                            block(m, shop, 2.6, 1.34, 2., ROCK);
                            roof(m, shop + V::Y * 1.34, 2.94, 2.38, 0.85, BRICK);
                            block(m, shop + V::X * 0.87, 0.46, 2.53, 0.52, WOOD);
                        }
                        continue;
                    }
                    if j >= town.farms {
                        continue;
                    }
                }
                let crop = pos + V::new(13.72 * a, 0., 2.78);
                rect(m, crop, 3.84, 3.75, [0.27, 0.15, 0.06]);
                for n in 0..7 {
                    let dye = if state.east {
                        [0.49, 0.55, 0.14]
                    } else {
                        [0.77, 0.51, 0.06]
                    };
                    block(
                        m,
                        crop + V::X * (n as f32 * 0.5 - 1.52),
                        0.35,
                        0.17,
                        3.4,
                        dye,
                    );
                }
            }
            if j == 0 && state.works {
                let hall = pos + V::new(10.42, 0., 2.7);
                architecture::cottage(m, hall, Industry, 223, false);
                if state.east {
                    block(m, hall + V::X * 0.98, 0.48, 3.32, 0.5, ROCK);
                    block(m, hall + V::new(0.98, 3.32, 0.), 0.63, 0.18, 0.68, BRICK);
                } else {
                    block(m, hall - V::X * 1.1, 0.28, 3.3, 0.32, WOOD);
                }
            }
        }
        // Seeded woodland in the undeveloped hinterland. Keep future streets
        // and the sovereign border clear of overhanging geometry.
        for k in 0..310u32 {
            let key = seed.wrapping_add(k * 97 + if state.east { 110 } else { 222 });
            let dx = noise(key) * 39. - 21.;
            let dz = noise(key ^ 99) * 154. - 77.;
            if dz.abs() < 2. || (dx.abs() < 16.8 && (-north - 6.0..south + 6.).contains(&dz)) {
                continue;
            }
            let p = center + V::new(dx * dir, 0., dz);
            match state.climate {
                0 if k.is_multiple_of(3) => foliage::tree(m, p, key % 40000),
                1 if !k.is_multiple_of(3) => block(m, p, 0.92, noise(key ^ 19) * 0.81, 1.33, ROCK),
                _ => landscape::pine(m, p, 1.84 + noise(key ^ 17) * 2.6, 2),
            }
        }
    }
}

fn driver(m: &mut Mesh, pos: V, dir: V, phase: f32, tools: bool, range: f32, moving: bool) {
    if range > 90. {
        return;
    }
    let dir = V::new(dir.x, 0., dir.z).normalize_or(V::X);
    let first = m.0.len();
    figures::walker(
        m,
        phase * 0.7,
        tools,
        !tools,
        if tools { 119 } else { 262 },
        range,
        moving,
    );
    let driver = pos + dir * 0.63;
    for v in &mut m.0[first..] {
        smooth::turn(v, dir.z, dir.x, 1., 1.);
        let (a, b) = (v[0] * 0.308, v[2] * 0.308);
        v[0] = driver.x + dir.x * a - dir.z * b;
        v[1] = driver.y + v[1] * height_scale(tools);
        v[2] = driver.z + dir.z * a + dir.x * b;
    }
}
pub(super) fn traffic(g: &Meadow, m: &mut Mesh) {
    if g.city.region_independent() {
        return;
    }
    if let Some(w) = &g.realm {
        let id = w.book.members[w.book.active].id;
        for s in &w.book.members[w.book.active].frontier.sites {
            let p = point(s.anchor) + V::Y * 0.14;
            if (1..181).contains(&s.survey) {
                let d = f32::from(s.survey - 1) * 76. / 180.;
                let (offset, dir) = if d < 28. {
                    (V::X * d, V::X)
                } else if d < 38. {
                    (V::X * 28. + V::Z * (d - 28.), V::Z)
                } else if d < 66. {
                    (V::X * (66. - d) + V::Z * 10., -V::X)
                } else {
                    (V::Z * (76. - d), -V::Z)
                };
                let pos = p + offset;
                driver(
                    m,
                    pos,
                    dir,
                    d * 3.,
                    true,
                    pos.distance(g.camera.target),
                    s.access(&g.city),
                );
            }
            if s.outpost.is_some() {
                let at = p + V::new(24., 0., 7.);
                block(m, at, 2.1, 0.65, 2.1, ROCK);
                for x in [-0.74, 0.74] {
                    for z in [-0.74, 0.74] {
                        block(m, at + V::new(x, 0., z), 0.23, 3.3, 0.23, WOOD);
                    }
                }
                block(m, at + V::Y * 2.2, 2.15, 0.5, 2.15, WOOD);
                roof(
                    m,
                    at + V::Y * 3.3,
                    2.8,
                    2.8,
                    1.25,
                    if s.supplied {
                        [0.14, 0.42, 0.32]
                    } else {
                        BRICK
                    },
                );
            }
            let dye = if s.owner.is_some() {
                [0.96, 0.69, 0.18]
            } else {
                [0.38, 0.92, 0.91]
            };
            for anchor in s.blocks() {
                let p = point(anchor) + V::Y * 0.14;
                for x in [-1., 29.] {
                    for z in [-1., 9.] {
                        let at = p + V::new(x, 0., z);
                        block(m, at, 0.16, 1.6, 0.16, WOOD);
                        block(m, at + V::new(0.48, 1.25, 0.), 1., 0.48, 0.07, dye);
                    }
                    for i in 0..10 {
                        block(m, p + V::new(x, 0., i as f32 - 0.5), 0.11, 0.12, 0.65, dye);
                    }
                }
                for z in [-1., 9.] {
                    for i in 0..30 {
                        block(m, p + V::new(i as f32 - 0.5, 0., z), 0.65, 0.12, 0.11, dye);
                    }
                }
            }
        }
        for camp in &w.book.security.camps {
            let Some(s) = camp.towns.iter().position(|&town| town == id) else {
                continue;
            };
            let Some(unit) = &camp.border.columns[s] else {
                continue;
            };
            let moving = !unit.blocked && (unit.returning || unit.progress < unit.end());
            let sign = if unit.returning { -1. } else { 1. };
            let t = unit.progress as f32
                + if moving {
                    sign * g.clock.clamp(0., 0.999)
                } else {
                    0.
                };
            for n in 0..unit.count {
                let along = (t / 4. - sign * f32::from(n) * 0.8).clamp(0., unit.end() as f32 / 4.);
                let i = along as usize;
                let a = unit.road[i];
                let b = unit.road.get(i + 1).copied().unwrap_or(a);
                let dir = (point(b) - point(a)).normalize_or(V::X) * sign;
                let pos = travel(g, a, b, along.fract(), true)
                    + V::new(-dir.z, 0., dir.x) * (f32::from(n) - 1.) * 0.24;
                let range = pos.distance(g.camera.target);
                if range > 90. {
                    continue;
                }
                driver(
                    m,
                    pos - dir * 0.63,
                    dir,
                    t + f32::from(n),
                    true,
                    range,
                    moving,
                );
                if n == 0 {
                    block(m, pos + V::Y * 0.72, 0.035, 1.44, 0.035, WOOD);
                    block(
                        m,
                        pos + V::Y * 1.34,
                        0.4,
                        0.22,
                        0.06,
                        if unit.blocked {
                            [0.95, 0.15, 0.05]
                        } else {
                            [0.98, 0.68, 0.1]
                        },
                    );
                }
            }
        }
        for j in &w.book.journeys {
            if let Some((path, t)) = j.road(id) {
                let phase = f32::from(j.elapsed) + if j.held { 0. } else { g.clock };
                let along =
                    (t + if j.held { 0. } else { g.clock / 180. }) * (path.len() - 1) as f32;
                for (n, root) in j.roots().iter().enumerate() {
                    let d = (along - 0.35 * n as f32).max(0.);
                    let i = (d as usize).min(path.len() - 1);
                    let a = path[i];
                    let b = path.get(i + 1).copied().unwrap_or(a);
                    let pos = travel(g, a, b, d.fract(), true);
                    let range = pos.distance(g.camera.target);
                    if range > 90. {
                        continue;
                    }
                    let dir = (point(b) - point(a)).normalize_or(V::X);
                    let first = m.0.len();
                    figures::walker(
                        m,
                        phase * 0.7 + n as f32,
                        *root == 2,
                        *root == 4,
                        n as u32 + 47,
                        range,
                        !j.held,
                    );
                    for v in &mut m.0[first..] {
                        smooth::turn(v, dir.z, dir.x, 1., 1.);
                        let (a, b) = (v[0] * 0.308, v[2] * 0.308);
                        v[0] = pos.x + dir.x * a - dir.z * b;
                        v[1] = pos.y + v[1] * height_scale(*root == 2);
                        v[2] = pos.z + dir.z * a + dir.x * b;
                    }
                }
            }
        }
        for line in &w.book.lines {
            if let Some((pos, dir, phase, moving)) =
                crate::ford::meadow::regions::realm_cart(g, line)
            {
                figures::cart(m, pos, dir, phase, line.key.grain(), true);
                if line
                    .load
                    .as_ref()
                    .is_some_and(|x| x.rider.is_some() || x.company.is_some())
                {
                    let side = V::new(-dir.z, 0., dir.x).normalize_or(V::X);
                    let p = pos + side * 0.66;
                    driver(
                        m,
                        p,
                        dir,
                        phase,
                        true,
                        pos.distance(g.camera.target),
                        moving,
                    );
                    block(
                        m,
                        p + dir.normalize_or(V::X) * 0.63 + V::Y * 0.91,
                        0.26,
                        0.11,
                        0.26,
                        [0.95, 0.51, 0.04],
                    );
                }
                driver(
                    m,
                    pos,
                    dir,
                    phase,
                    false,
                    pos.distance(g.camera.target),
                    moving,
                );
                block(m, pos + V::Y * 0.96, 0.26, 0.17, 0.26, [0.14, 0.78, 0.78]);
            }
        }
    }
    if let Some((p, dir)) = caravan_pose(g) {
        let train = &g.city.world.neighbors.circuit;
        let outbound = train.position < 144;
        let moving = !g.city.circuit_held();
        let phase = f32::from(train.position) + if moving { g.clock } else { 0. };
        figures::cart(m, p, dir, phase, outbound, true);
        driver(m, p, dir, phase, false, p.distance(g.camera.target), moving);
    }
    let cargo = g.city.world.neighbors.freight;
    if cargo.moving() {
        for tools in [false, true] {
            let (pos, dir) = crate::ford::meadow::regions::freight_pose(g, tools);
            if pos.distance_squared(g.camera.target) > 160. * 160. {
                continue;
            }
            let phase =
                f32::from(cargo.elapsed) + if g.city.freight_closed() { 0. } else { g.clock };
            figures::cart(m, pos, dir, phase * 0.47, !tools, true);
            if tools {
                for i in 0..3 {
                    block(
                        m,
                        pos + V::Y * (0.16 + i as f32 * 0.073),
                        0.27,
                        0.067,
                        0.25,
                        [0.23, 0.32, 0.44],
                    );
                }
            }
            driver(
                m,
                pos,
                dir,
                phase,
                tools,
                pos.distance(g.camera.target),
                !g.city.freight_closed(),
            );
        }
    }
    for state in g.city.reaches() {
        let [x, z] = state.capital();
        if (x - g.camera.target.x).abs() > 70. {
            continue;
        }
        if !state.east && state.works {
            let hub = V::new(x + 9.32, 3.42, z + 2.98);
            for j in 0..4 {
                let (s, c) = (g.time() * 0.091 + j as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
                let arm = V::new(c, s, 0.);
                let w = V::new(-s, c, 0.) * 0.09;
                crate::actors::rod(m, hub, hub + arm * 1.22, 0.046, 0.035, WOOD);
                quad(
                    m,
                    [
                        hub + arm * 0.36 - w,
                        hub + arm * 0.36 + w,
                        hub + arm * 1.2 + w,
                        hub + arm * 1.2 - w,
                    ],
                    PLASTER,
                );
            }
        }
        for j in 0..state.towns {
            for n in 0..state.homes(j) {
                let family = g
                    .city
                    .settlement(state.east)
                    .families
                    .get((j * 10 + n) as usize);
                for slot in 0..family.map_or(1, |f| f.members.len()) {
                    let person = family.map(|f| &f.members[slot]);
                    let key = person.map_or(j * 371 + n * 103, |r| r.id as u32);
                    let (p, dir, _) =
                        crate::ford::meadow::regions::member_route(g, state, j, n, slot);
                    // A worker can cross wards. Cull at the current position, never at home.
                    if (p.z - g.camera.target.z).abs() > 29. {
                        continue;
                    }
                    let c = if dir < 0. { -1. } else { 1. };
                    let walking = dir != 0.;
                    if g.region.household == Some((usize::from(state.east), j * 10 + n))
                        && g.region.member == slot
                    {
                        m.ring(
                            (p + V::Y * 0.77).to_array(),
                            0.01,
                            0.1,
                            0.16,
                            8,
                            color(Inspect),
                        );
                    }
                    let phase = (g.time() * 0.011 + noise(key)).fract();
                    let start = m.0.len();
                    figures::walker(
                        m,
                        phase * 14.,
                        state.east,
                        !state.east,
                        key,
                        p.distance(g.camera.target),
                        walking,
                    );
                    let growth =
                        person.map_or(1., |r| (0.48 + r.age(g.city.day()) as f32 * 0.029).min(1.));
                    let scale = height_scale(state.east) * growth;
                    for vertex in &mut m.0[start..] {
                        smooth::turn(vertex, 0., c, 1., scale / 0.308);
                        vertex[0] = p.x + c * vertex[0] * 0.308 * growth;
                        vertex[1] = p.y + vertex[1] * scale;
                        vertex[2] = p.z + c * vertex[2] * 0.308 * growth;
                    }
                }
            }
        }
    }
}
