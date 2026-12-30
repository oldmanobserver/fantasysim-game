//! Foreign land is never assigned local tile ids. Rebuild its blocks only
//! when the council, population or the observation distance changes.
use super::*;
use crate::ford::meadow::regions::caravan;

pub(super) fn towns(g: &Meadow, m: &mut Mesh) {
    let seed = g.city.world.seed;
    for state in g.city.reaches() {
        let [x, z] = state.capital();
        let center = V::new(x, 0.54, z);
        let dir = x.signum();
        let close = dir * g.camera.target.x > 85.;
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

pub(super) fn traffic(g: &Meadow, m: &mut Mesh) {
    if let Some(p) = caravan(g) {
        let train = &g.city.world.neighbors.circuit;
        figures::cart(m, p, V::X, p.x, train.position < 144, true);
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
