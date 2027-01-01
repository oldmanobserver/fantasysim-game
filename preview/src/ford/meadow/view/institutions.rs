//! Civic silhouettes use a local courtyard frame. The public entrance faces
//! the original road, even during a closure.
#[path = "landmarks.rs"]
pub(super) mod landmarks;
#[path = "signatures.rs"]
mod signatures;
#[path = "sports_grounds.rs"]
pub(super) mod sports_grounds;
#[path = "wonders.rs"]
mod wonders;
use super::interior::workplace::{levels::civic_height, RISE};
use super::*;
use services::Kind::{self, *};
const GLASS: Color = [0.035, 0.12, 0.145];
const GILT: Color = [0.93, 0.57, 0.104];
const TURQUOISE: Color = [0.018, 0.355, 0.356];
const ASH: Color = [0.51, 0.391, 0.269];
const IVORY: Color = [0.94, 0.822, 0.62];
const OXIDE: Color = [0.59, 0.106, 0.045];
fn hall(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, paint: Color, tiles: Color) {
    block(m, p, w, 0.2, d, ROCK);
    block(m, p + V::Y * 0.2, w - 0.08, h - 0.2, d - 0.08, paint);
    for y in [0.2, h - 0.12] {
        block(m, p + V::Y * y, w + 0.046, 0.13, d + 0.046, WOOD)
    }
    for sign in [-1., 1.] {
        for x in [-1., 1.] {
            block(
                m,
                p + V::new(sign * w * 0.468, 0., x * d * 0.468),
                0.13,
                h,
                0.13,
                WOOD,
            )
        }
        for j in 0..3 {
            let q = p + V::new(sign * w * 0.49, h * 0.39, (j as f32 - 1.) * d * 0.29);
            block(m, q, 0.07, h * 0.36, 0.28, GLASS);
            block(m, q, 0.092, 0.055, 0.38, WOOD);
        }
        block(
            m,
            p + V::new(sign * w * 0.3, 0.59, d * 0.49),
            0.24,
            0.5,
            0.08,
            GLASS,
        )
    }
    block(m, p + V::Z * (d * 0.5), 0.46, 0.89, 0.096, WOOD);
    block(m, p + V::new(0., 0.9, d * 0.51), 0.61, 0.09, 0.14, GILT);
    roof(m, p + V::Y * h, w + 0.29, d + 0.27, w * 0.37, tiles);
}
// One window course per occupied storey. Only the street-facing ground
// floor has a door. Sills, glazing and the cornice stay human scale.
fn tiered_hall(m: &mut Mesh, p: V, k: Kind, (w, d): (f32, f32), paint: Color, tiles: Color) {
    let count = civic_height(k);
    let height = count as f32 * RISE;
    block(m, p, w, 0.145, d, ROCK);
    block(
        m,
        p + V::Y * 0.145,
        w - 0.066,
        height - 0.145,
        d - 0.066,
        paint,
    );
    for i in 0..count {
        let base = p + V::Y * (i as f32 * RISE);
        block(m, base + V::Y * 0.125, w + 0.021, 0.079, d + 0.021, WOOD);
        for sign in [-1., 1.] {
            for sign_z in [-1., 1.] {
                let at = base + V::new(sign * (w * 0.5 - 0.055), 0., sign_z * (d * 0.5 - 0.055));
                block(m, at, 0.105, RISE, 0.105, ASH);
            }
            let bays = if d > 2.4 { 4 } else { 2 };
            for j in 0..bays {
                let z = d * ((j as f32 + 0.5) / bays as f32 - 0.5) * 0.83;
                let pane = base + V::new(sign * (w * 0.5 - 0.022), 0.373, z);
                block(m, pane, 0.066, 0.522, 0.29, GLASS);
                block(m, pane, 0.108, 0.055, 0.367, ASH);
                block(m, pane + V::Y * 0.327, 0.071, 0.033, 0.296, IVORY);
            }
            let bays = if w > 2.1 { 4 } else { 2 };
            for j in 0..bays {
                let x = w * ((j as f32 + 0.5) / bays as f32 - 0.5) * 0.865;
                if i == 0 && sign > 0. && x.abs() < 0.443 {
                    continue;
                }
                let pane = base + V::new(x, 0.387, sign * (d * 0.5 - 0.018));
                block(m, pane, 0.248, 0.498, 0.061, GLASS);
                block(m, pane + V::Y * 0.289, 0.258, 0.041, 0.077, IVORY);
                block(m, pane + V::Y * 0.496, 0.306, 0.046, 0.106, WOOD);
                block(m, pane, 0.315, 0.058, 0.105, ASH);
            }
        }
    }
    let entry = p + V::Z * (d * 0.5);
    block(m, entry, 0.482, 0.887, 0.092, WOOD);
    for sign in [-1., 1.] {
        block(
            m,
            entry + V::new(sign * 0.111, 0.072, 0.049),
            0.193,
            0.768,
            0.022,
            [0.45, 0.235, 0.094],
        );
        block(
            m,
            entry + V::new(sign * 0.048, 0.375, 0.064),
            0.034,
            0.079,
            0.025,
            GILT,
        );
    }
    block(m, entry + V::Y * 0.888, 0.68, 0.089, 0.156, ASH);
    let crown = p + V::Y * height;
    block(m, crown - V::Y * 0.088, w + 0.105, 0.089, d + 0.115, WOOD);
    block(m, crown - V::Y * 0.043, w + 0.122, 0.024, d + 0.128, GILT);
    roof(m, crown, w + 0.29, d + 0.27, w * 0.37, tiles);
}
fn spire(m: &mut Mesh, p: V, h: f32, r: f32, tint: Color) {
    m.ring(p.to_array(), r, r * 0.94, h, 9, IVORY);
    for y in [0.1, h * 0.69, h - 0.13] {
        m.ring(
            (p + V::Y * y).to_array(),
            r + 0.039,
            r + 0.055,
            0.14,
            9,
            ASH,
        );
    }
    let t = p + V::Y * h;
    m.ring(t.to_array(), r * 1.24, 0., r * 2.02, 9, tint);
    m.ring((t + V::Y * (r * 1.94)).to_array(), 0.088, 0., 0.28, 6, GILT);
    for i in 0..5 {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 5.).sin_cos();
        block(
            m,
            p + V::new(s * r * 0.91, h - 0.68, c * r * 0.91),
            0.118,
            0.39,
            0.118,
            GLASS,
        )
    }
}
fn finished(m: &mut Mesh, k: Kind) {
    let p = V::Y * 0.088 - V::Z * 0.24;
    let start = m.0.len();
    landmarks::crown(m, k, p);
    // Keep hospital planting, university fountain and guild porch at street level.
    // Raise only the separate rooftop ornaments to the new ridge.
    let lift = match k {
        Hospital => Some((1.55, 1.66)),
        University => Some((2., 2.)),
        Library => Some((2., 1.77)),
        Guild => Some((2., 1.85)),
        _ => None,
    };
    if let Some((cutoff, old_eaves)) = lift {
        let delta = civic_height(k) as f32 * RISE - old_eaves;
        for v in &mut m.0[start..] {
            if v[1] >= p.y + cutoff {
                v[1] += delta;
            }
        }
    }
    match k {
        Stadium => super::interior::workplace::sports::stadium_shell(m),
        Arena => super::social::arena(m, V::Y * 0.08, 3., 3.),
        RaceTrack => sports_grounds::track(m),
        RuneField => sports_grounds::field(m),
        Archery => sports_grounds::range(m),
        Pavilion => sports_grounds::pavilion(m),
        Exchange | Mint | Engineering | Merchants | Cathedral | GreatForge | Runes | Vault
        | Masons | Ancestors | SacredGrove | Moonwell | Archive | Druids | LifeTree => {
            signatures::draw(m, k, p)
        }
        TownHall => {
            hall(m, p, 2.14, 2.51, 1.74, PLASTER, OXIDE);
            for sign in [-1., 1.] {
                hall(m, p + V::X * sign * 1.56, 1.08, 2.03, 1.19, IVORY, OXIDE);
            }
            spire(m, p + V::Z * 0.38, 3.45, 0.57, SLATE);
            for i in 0..12 {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
                block(
                    m,
                    p + V::new(s * 0.26, 2.96 + c * 0.26, 0.938),
                    0.078,
                    0.072,
                    0.11,
                    GILT,
                );
            }
            block(m, p + V::new(0., 2.94, 0.966), 0.053, 0.19, 0.08, WOOD);
            block(m, p + V::new(0., 2.94, 0.966), 0.18, 0.05, 0.08, WOOD);
        }
        Bank => {
            hall(m, p, 2.64, 1.97, 1.7, IVORY, SLATE);
            for i in [-1.1, -0.46, 0.46, 1.1] {
                m.ring(
                    (p + V::new(i, 0., 1.36)).to_array(),
                    0.115,
                    0.096,
                    1.3,
                    7,
                    IVORY,
                )
            }
            block(m, p + V::new(0., 1.3, 1.35), 2.78, 0.22, 0.69, ASH);
            m.ring((p + V::Y * 2.49).to_array(), 0.38, 0.38, 0.19, 12, GILT);
        }
        Granary => {
            hall(m, p - V::X * 0.67, 1.54, 2.32, 1.11, WOOD, GILT);
            for z in [-0.58, 0.65] {
                let q = p + V::new(0.82, 0., z);
                m.ring(q.to_array(), 0.54, 0.54, 1.6, 10, ASH);
                for y in [0.27, 1.38] {
                    m.ring((q + V::Y * y).to_array(), 0.57, 0.57, 0.074, 10, WOOD)
                }
                m.ring((q + V::Y * 1.6).to_array(), 0.61, 0., 0.63, 10, GILT);
            }
        }
        Hospital => {
            tiered_hall(m, p, k, (1.53, 3.63), IVORY, TURQUOISE);
            for s in [-1., 1.] {
                tiered_hall(m, p + V::X * 1.42 * s, k, (1.36, 2.15), IVORY, TURQUOISE);
            }
            let q = p + V::new(0., 1.12, 1.90);
            block(m, q, 0.17, 0.61, 0.05, TURQUOISE);
            block(m, q + V::Y * 0.22, 0.61, 0.17, 0.055, TURQUOISE);
        }
        University => {
            tiered_hall(m, p - V::Z * 0.9, k, (3.65, 1.38), IVORY, BRICK);
            for x in [-1.54, 1.54] {
                tiered_hall(m, p + V::new(x, 0., 0.66), k, (1.27, 2.47), PLASTER, BRICK);
                spire(
                    m,
                    p + V::new(x, 0., -1.08),
                    civic_height(k) as f32 * RISE + 0.66,
                    0.48,
                    SLATE,
                );
            }
            m.ring((p + V::Z * 0.85).to_array(), 0.53, 0.56, 0.19, 9, ASH);
            m.ring(
                (p + V::new(0., 0.19, 0.85)).to_array(),
                0.455,
                0.455,
                0.04,
                9,
                TURQUOISE,
            )
        }
        Guild => {
            tiered_hall(m, p, k, (2.5, 2.15), PLASTER, OXIDE);
            for j in 0..7 {
                block(
                    m,
                    p + V::new((j as f32 - 3.) * 0.36, 1.23, 1.5),
                    0.36,
                    0.16,
                    0.82,
                    if j % 2 == 0 { GILT } else { BRICK },
                );
            }
        }
        Temple => {
            hall(m, p, 1.84, 2.85, 1.38, IVORY, SLATE);
            spire(m, p - V::Z * 0.59, 2.34, 0.73, GILT);
            for x in [-1.15, 1.15] {
                spire(m, p + V::new(x, 0., 0.97), 1.89, 0.31, SLATE)
            }
        }
        Library => {
            tiered_hall(m, p, k, (2.82, 2.33), BRICK, TURQUOISE);
            for x in [-0.79, 0., 0.79] {
                hall(
                    m,
                    p + V::new(x, civic_height(k) as f32 * RISE + 0.11, 0.77),
                    0.51,
                    0.6,
                    0.61,
                    IVORY,
                    TURQUOISE,
                );
            }
        }
        Academy => {
            for (x, z, h) in [(1.27, -0.91, 3.45), (-1.17, -0.51, 2.76), (0., 0., 4.56)] {
                spire(m, p + V::new(x, 0., z), h, 0.71, [0.2, 0.054, 0.41]);
            }
            m.ring(
                (p + V::Y * 6.3).to_array(),
                0.22,
                0.,
                0.45,
                6,
                [0.011, 0.99, 0.982],
            );
        }
        Forge => {
            hall(m, p, 3.32, 2.86, 1.3, ASH, SLATE);
            for i in 0..3 {
                let q = p + V::new((i as f32 - 1.) * 1.06, 0., -0.78);
                m.ring(q.to_array(), 0.51, 0.298, 3.18, 7, ROCK);
                m.ring((q + V::Y * 3.18).to_array(), 0.36, 0.36, 0.18, 7, BRICK);
                m.ring(
                    (q + V::Y * 3.36).to_array(),
                    0.26,
                    0.,
                    0.06,
                    7,
                    [1., 0.52, 0.088],
                );
            }
            block(m, p + V::Z * 1.52, 1., 0.6, 0.32, [1., 0.52, 0.088])
        }
        Grove => {
            m.ring(p.to_array(), 0.68, 0.29, 3.64, 9, WOOD);
            for i in 0..7 {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 7.).sin_cos();
                let q = p + V::new(s * 1.35, 0., c * 1.35);
                m.ring(q.to_array(), 0.114, 0.08, 1.4, 6, WOOD);
                m.ring((q + V::Y * 1.4).to_array(), 0.55, 0., 0.66, 7, TURQUOISE);
                let a = q + V::Y * (2.67 + 0.282 * i as f32);
                m.ring(a.to_array(), 0.61, 1., 0.58, 8, [0.063, 0.239, 0.041]);
                m.ring(
                    (a + V::Y * 0.58).to_array(),
                    1.,
                    0.,
                    0.92,
                    8,
                    [0.245, 0.464, 0.065],
                );
            }
        }
        Watch => {
            spire(m, p, 2.98, 0.94, SLATE);
            for i in -4..=4 {
                block(
                    m,
                    p + V::new(i as f32 * 0.32, 0., -1.26),
                    0.28,
                    1.1,
                    0.21,
                    WOOD,
                )
            }
        }
        Kitchen => {
            tiered_hall(m, p - V::Z * 0.39, k, (2.62, 2.12), IVORY, OXIDE);
            block(m, p + V::new(0.88, 0., -0.68), 0.32, 3.39, 0.32, BRICK);
            block(m, p + V::Z * 1.12, 2.45, 0.58, 0.48, WOOD);
        }
        Shelter => {
            for x in [-0.78, 0.78] {
                tiered_hall(m, p + V::X * x, k, (1.47, 2.45), IVORY, TURQUOISE);
            }
        }
        Fire => {
            hall(m, p - V::X * 0.42, 1.94, 2.63, 1.4, BRICK, OXIDE);
            spire(m, p + V::X * 1., 2.43, 0.51, OXIDE);
            let q = p + V::new(1., 0., 1.2);
            m.ring(q.to_array(), 0.41, 0.47, 0.55, 8, ASH);
            m.ring((q + V::Y * 0.55).to_array(), 0.38, 0.38, 0.02, 8, TURQUOISE);
        }
    }
}

fn project(m: &mut Mesh, k: Kind, progress: u8, staff: u8, wonder: bool) {
    let r = k.size() as f32;
    block(
        m,
        V::ZERO,
        2. * r - 0.04,
        0.08,
        2. * r - 0.04,
        [0.513, 0.401, 0.261],
    );
    if progress < 6 {
        let h = 0.38 + progress as f32 * 0.38;
        block(m, V::Y * 0.08, r * 1.31, h * 0.64, r * 1.31, ROCK);
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                block(
                    m,
                    V::new(side * r * 0.79, 0., end * r * 0.79),
                    0.12,
                    h,
                    0.12,
                    WOOD,
                );
            }
            block(
                m,
                V::new(0., h - 0.17, side * r * 0.79),
                r * 1.73,
                0.116,
                0.14,
                WOOD,
            )
        }
    } else if wonder {
        wonders::build(m, k);
    } else {
        let start = m.0.len();
        finished(m, k);
        if k.is_sport() {
            super::interior::workplace::sports::frame(m, start, k);
        }
    }
    let q = V::new(-r + 0.18, 0., r - 0.19);
    let tint = if staff == 0 {
        ROCK
    } else if staff < k.required() {
        GILT
    } else {
        TURQUOISE
    };
    block(m, q, 0.083, 1.56, 0.083, WOOD);
    block(m, q + V::new(0.31, 1., 0.), 0.62, 0.46, 0.047, tint);
    for i in 0..staff {
        block(
            m,
            q + V::new(0.11 + i as f32 * 0.13, 1.13, 0.),
            0.06,
            0.21,
            0.06,
            IVORY,
        );
    }
}
pub(in crate::ford::meadow) fn portrait(m: &mut Mesh, k: Kind, style: u8) {
    project(m, k, 6, k.required(), false);
    if !k.is_sport() && k.signature().is_none() {
        public_sites::tradition(m, style, 0, k.size() as f32, 0);
    }
}

pub(super) fn draw(g: &Meadow, m: &mut Mesh) {
    let seats = g.city.wonder_seats();
    for (&id, site) in &g.city.world.services.sites {
        if floor(id) != g.layer {
            continue;
        }
        let p = point(id) + (V::X + V::Z) * (site.kind.size() as f32 - 1.);
        let front = site.road.map_or(V::Z, |road| {
            let delta = point(road) - p;
            if delta.x.abs() > delta.z.abs() {
                V::X * delta.x.signum()
            } else {
                V::Z * delta.z.signum()
            }
        });
        let start = m.0.len();
        project(
            m,
            site.kind,
            site.progress,
            site.staff,
            seats.contains(&Some(id)),
        );
        if site.progress >= 6 && site.kind.is_sport() {
            super::interior::workplace::sports::finish(
                m,
                site.kind,
                site.grandstand,
                site.staff > 0,
            );
        }
        if site.progress >= 6 && !site.kind.is_sport() && site.kind.signature().is_none() {
            public_sites::tradition(
                m,
                g.city.civic_style(id),
                start,
                site.kind.size() as f32,
                id.into(),
            );
        }
        if site.progress == 6 && site.served > 0 && g.city.world.associations.celebrating(site.kind)
        {
            let extent = site.kind.size() as f32 - 0.16;
            let hue = match site.kind {
                Guild => TURQUOISE,
                Forge => OXIDE,
                Grove => [0.18, 0.52, 0.12],
                _ => [0.54, 0.08, 0.25],
            };
            for sign in [-1., 1.] {
                let post = V::new(sign * extent, 0., extent);
                block(m, post, 0.07, 1.92, 0.07, WOOD);
                block(m, post + V::Y * 1.92, 0.19, 0.23, 0.19, GILT);
                block(m, post + V::Y * 2.15, 0.23, 0.06, 0.23, SLATE);
            }
            for i in -5..=5 {
                let x = i as f32 / 6.;
                let top = V::new(extent * x, 1.59 + 0.29 * x * x, extent);
                let side = V::X * extent / 12.;
                let low = top - V::Y * 0.27;
                let color = if i % 2 == 0 { hue } else { GILT };
                m.tri(
                    (top - side).to_array(),
                    low.to_array(),
                    (top + side).to_array(),
                    color,
                );
                m.tri(
                    (top + side).to_array(),
                    low.to_array(),
                    (top - side).to_array(),
                    color,
                );
            }
        }
        if site.progress == 6 && !site.kind.is_sport() {
            super::interior::institution(g, m, start, id, front);
        }
        let right = V::new(front.z, 0., -front.x);
        for v in &mut m.0[start..] {
            let world = p + right * v[0] + V::Y * v[1] + front * v[2];
            v[..3].copy_from_slice(&world.to_array())
        }
        if let Some(cells) = site.kind.cells(id) {
            super::terrace(g, m, start, &cells, site.road);
        }
    }
}
#[test]
fn occupied_floors_have_window_courses_and_a_roof() {
    for k in [Hospital, University, Library, Guild, Shelter, Kitchen] {
        let mut mesh = Mesh::default();
        finished(&mut mesh, k);
        for level in 0..civic_height(k) {
            let y = 0.088 + level as f32 * RISE;
            assert!(
                mesh.0
                    .iter()
                    .any(|v| v[3..] == GLASS && v[1] > y + 0.32 && v[1] < y + 0.94),
                "{k:?} floor {level}"
            );
        }
        assert!(mesh
            .0
            .iter()
            .any(|v| v[1] > 0.088 + civic_height(k) as f32 * RISE));
    }
}

#[test]
fn models_fit_reserved_land() {
    for k in services::ALL
        .into_iter()
        .chain(services::SIGNATURES)
        .chain(services::SPORTS)
        .chain([services::Kind::Stadium])
    {
        for progress in [0, 5, 6] {
            let mut m = Mesh::default();
            project(&mut m, k, progress, k.required(), false);
            assert!(!m.0.is_empty());
            let r = k.size() as f32;
            assert!(
                m.0.iter().all(|v| v[0].abs() <= r && v[2].abs() <= r),
                "{k:?}"
            );
        }
    }
}

#[test]
fn skyline_profiles_differ_at_town_scale() {
    // Compare orthographic heights in quarter-unit increments, independently
    // of the site colors and staff flag.
    let mut profiles = std::collections::BTreeSet::new();
    for k in services::ALL
        .into_iter()
        .chain(services::SIGNATURES)
        .chain(services::SPORTS)
    {
        let mut m = Mesh::default();
        finished(&mut m, k);
        let mut profile = [0u8; 24];
        for v in m.0 {
            assert!(v.iter().all(|a| a.is_finite()));
            let i = ((v[0] + 3.) * 4.) as usize;
            profile[i] = profile[i].max((v[1] * 4.).round() as u8);
        }
        assert!(profiles.insert(profile), "Repeated skyline for {k:?}");
    }
}
