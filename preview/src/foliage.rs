// Each species has two shared meshes. Per-plant records are stable across LOD changes.
use crate::{
    cottage::center,
    scene::{self, Cell, Mesh},
};
use glam::Vec3;
use observer_content::{cottage::Row, Terrain};
use std::collections::BTreeMap;
use wgpu::{util::DeviceExt, *};

const TYPES: usize = 8;
const OAK: usize = 0;
const FIR: usize = 1;
const GRASS: usize = 2;
const WHEAT: usize = 3;
const GREENS: usize = 4;
const DAISY: usize = 5;
const POPPY: usize = 6;
const SPIRE: usize = 7;
type Color = [f32; 3];
type Instance = [f32; 12];
#[derive(Clone, Debug, PartialEq)]
struct Plant {
    kind: usize,
    data: Instance,
}
#[derive(Default, Debug, PartialEq)]
struct Patch {
    plants: Vec<Plant>,
    excluded: u32,
}
struct Random(u32);
impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
}
impl Patch {
    fn add(&mut self, kind: usize, [x, y, z]: Color, size: f32, r: &mut Random) {
        let hue = r.next();
        let v = 0.78 + r.next() * 0.36;
        let (s, c) = (r.next() * std::f32::consts::TAU).sin_cos();
        let tint = match kind {
            OAK => [0.56 + hue * 1.58, 0.85 + hue * 0.21, 1. - hue * 0.42],
            FIR => [0.72 + hue * 0.6, 1., 0.75 + hue * 0.47],
            GRASS | GREENS => [0.55 + hue * 0.92, 0.93 + hue * 0.21, 0.9],
            WHEAT => [0.87 + hue * 0.25, 0.86 + hue * 0.31, 0.75],
            _ => [1., 0.8 + 0.22 * hue, 1.],
        };
        let bend = match kind {
            OAK | FIR => 0.023,
            GREENS => 0.09,
            GRASS => 0.36,
            _ => 0.18,
        };
        self.plants.push(Plant {
            kind,
            data: [
                x,
                y,
                z,
                size,
                tint[0] * v,
                tint[1] * v,
                tint[2] * v,
                bend,
                s,
                c,
                r.next() * 0.85,
                0.,
            ],
        })
    }
}
fn flower(r: &mut Random) -> usize {
    DAISY + (r.next() * 3.) as usize
}
// Margin includes the maximum lateral excursion of the mesh in a gust.
fn valley(t: &Terrain, (cx, cz): Cell) -> Patch {
    let mut patch = Patch::default();
    let cfg = &t.vegetation;
    let seed = t.seed
        ^ cfg.seed
        ^ (cx as u32).wrapping_mul(0xb5297a4d)
        ^ (cz as u32).wrapping_mul(0x68e31da4);
    for (group, count) in [
        (0, t.valley.tree_attempts),
        (1, cfg.grass_attempts),
        (2, cfg.flower_attempts),
    ] {
        let mut r = Random(seed ^ (group as u32).wrapping_mul(0x9e3779b9));
        for _ in 0..count {
            let x = (cx * 32 - 16) as f32 + r.next() * 32.;
            let z = (cz * 32 - 16) as f32 + r.next() * 32.;
            let y = scene::ground(t, x, z);
            let margin = if group == 0 { 2.6 } else { 0.55 };
            if (x >= -114. - margin && x < -39. + margin && (z - 10.).abs() < 17. + margin)
                || ((-40.0..=-20.0).contains(&x) && (z + 2.).abs() < 4. + margin)
                || ((-44.0..=-20.0).contains(&x) && (z - 22.).abs() < 3. + margin)
                || (x >= -40. - margin && x <= 1. + margin && (z - 10.).abs() < 2.5 + margin)
                || (group == 0 && (-40.0..-2.0).contains(&x) && (z - 10.).abs() < 10.)
                || y > 10.
                || (x - scene::river(t.seed, z)).abs() < t.valley.river_width_m / 2. + margin
                || (x.abs() < 3.4 + margin && z.abs() < 2. + margin)
                || (z >= 0. && x.abs() < 1.44 + margin)
                || (group == 0 && z > 0. && z < 24. && x > -4. && x < 12.)
            {
                patch.excluded += 1;
                continue;
            }
            let (kind, size) = match group {
                0 => {
                    let kind = if y > 3. || r.next() < 0.48 { FIR } else { OAK };
                    (kind, 0.52 + r.next() * 0.51)
                }
                1 => (GRASS, 0.54 + r.next() * 0.76),
                _ => (flower(&mut r), 0.57 + r.next() * 0.48),
            };
            patch.add(kind, [x, y - 0.03, z], size, &mut r)
        }
    }
    for i in 0..6 {
        let x = -46. - 12. * i as f32;
        for s in [-1., 1.] {
            let mut r = Random(seed ^ 6718 ^ (i * 7));
            for j in 0..3 {
                let a = x - 4. + j as f32 * 4.;
                let z = 10. + s * (19. + 1.7 * r.next());
                if scene::cell(Vec3::new(a, 0., z)) == (cx, cz) {
                    patch.add(
                        if j == 1 { FIR } else { OAK },
                        [a, scene::ground(t, a, z) - 0.05, z],
                        1.04 + r.next() * 0.32,
                        &mut r,
                    )
                }
            }
        }
    }
    if cx == -1 && (0..=1).contains(&cz) {
        let mut r = Random(seed ^ 927);
        for row in 0..7 {
            for i in 0..78 {
                let x = -38. + i as f32 * 0.258 + r.next() * 0.045;
                for side in [-1., 1.] {
                    let z = 10. + side * (3.1 + row as f32 * 0.69 + r.next() * 0.12);
                    if scene::cell(Vec3::new(x, 0., z)) != (cx, cz) {
                        continue;
                    }
                    patch.add(
                        if side < 0. { WHEAT } else { GREENS },
                        [x, scene::ground(t, x, z) - 0.02, z],
                        0.84 + r.next() * 0.29,
                        &mut r,
                    );
                }
            }
        }
    }
    patch
}
fn gardens(row: &Row, seed: u32) -> Patch {
    let mut patch = Patch::default();
    for (i, h) in row.plots.iter().enumerate() {
        let x = center(i);
        let door = h.door_cm as f32 / 100.;
        let mut r = Random(seed ^ h.facade_seed.wrapping_mul(7919));
        patch.add(OAK, [x + 4.5, 0.55, -12.], 1.29, &mut r);
        for j in 0..4 {
            patch.add(
                if j % 2 == 0 { FIR } else { OAK },
                [x - 5. + 3. * j as f32, 0.53, -18. - 6. * r.next()],
                1.1 + r.next() * 0.65,
                &mut r,
            )
        }
        // A clear west service strip, a continuous front footpath and an open porch approach.
        for j in 0..252 {
            let a = r.next() * 11. - 5.5;
            let z = 1.44 + r.next() * 2.52;
            if a < -4.04 || (a - door).abs() < 1.48 || z > 3.52 {
                patch.excluded += 1;
                continue;
            }
            let k = if j % 3 == 0 { flower(&mut r) } else { GRASS };
            patch.add(k, [x + a, 0.53, z], 0.67 + r.next() * 0.52, &mut r);
        }
        for j in 0..4 {
            for k in 0..12 {
                let kind = if (i + j) % 3 == 0 { WHEAT } else { GREENS };
                patch.add(
                    kind,
                    [x - 3.81 + k as f32 * 0.456, 0.65, -11. - j as f32 * 0.78],
                    0.76 + r.next() * 0.34,
                    &mut r,
                );
            }
        }
        for j in 0..7 {
            for k in 0..34 {
                let kind = if i % 3 == 1 { GREENS } else { WHEAT };
                patch.add(
                    kind,
                    [
                        x - 5. + k as f32 * 0.301,
                        0.565,
                        8.6 + j as f32 * 0.79 + 0.13 * r.next(),
                    ],
                    0.77 + r.next() * 0.35,
                    &mut r,
                );
            }
        }
        for _ in 0..88 {
            let a = r.next() * 11.8 - 5.9;
            let z = 7.62 + r.next() * 0.54;
            patch.add(
                if r.next() < 0.4 {
                    flower(&mut r)
                } else {
                    GRASS
                },
                [x + a, 0.54, z],
                0.82,
                &mut r,
            )
        }
    }
    patch
}
fn cluster(m: &mut Mesh, [x, y, z]: Color, r: f32, col: Color, n: usize) {
    m.ring(
        [x, y - r * 0.72, z],
        0.12 * r,
        r,
        r * 0.76,
        n,
        col.map(|c| c * 0.78),
    );
    m.ring([x, y + 0.04 * r, z], r, 0.42 * r, r * 0.79, n, col);
}
fn model(kind: usize, near: bool) -> Mesh {
    let mut m = Mesh::default();
    let n = if near { 7 } else { 4 };
    let bark = [0.22, 0.095, 0.036];
    match kind {
        OAK => {
            m.ring([0., -0.48, 0.], 0.33, 0.14, 4.26, n, bark);
            if near {
                for i in 0..7 {
                    let (s, c) = (i as f32 * 2.4).sin_cos();
                    cluster(
                        &mut m,
                        [s * 1.07, 3.42 + (i % 3) as f32 * 0.39, c * 1.07],
                        1.12,
                        [0.124 + 0.015 * i as f32, 0.32 + 0.023 * i as f32, 0.051],
                        n,
                    );
                }
                cluster(&mut m, [0., 4.99, 0.], 1.48, [0.21, 0.491, 0.06], n)
            } else {
                cluster(&mut m, [0., 4.08, 0.], 2.2, [0.17, 0.405, 0.048], n)
            }
        }
        FIR => {
            m.ring([0., -0.5, 0.], 0.21, 0.085, 3.6, n, bark);
            let layers = if near { 5 } else { 2 };
            for i in 0..layers {
                let k = i as f32 / layers as f32;
                m.ring(
                    [0., 0.68 + k * 4., 0.],
                    1.44 - k * 1.05,
                    0.,
                    if near { 2.01 } else { 3.16 },
                    n,
                    [0.034 + k * 0.052, 0.163 + k * 0.219, 0.093 + k * 0.056],
                );
            }
        }
        GRASS | GREENS | WHEAT => {
            let blades = if near { 8 } else { 3 };
            for i in 0..blades {
                let a = i as f32 * 2.4;
                let (s, c) = a.sin_cos();
                let (h, w, lean, col) = match kind {
                    WHEAT => (0.72 + 0.11 * c, 0.038, 0.108, [0.74, 0.465, 0.082]),
                    GREENS => (0.26 + 0.1 * c, 0.103, 0.19, [0.125, 0.43, 0.059]),
                    _ => (0.23 + 0.087 * c, 0.041, 0.173, [0.23, 0.46, 0.055]),
                };
                let w = if near { w } else { w * 1.6 };
                let tip = [s * lean, h, c * lean];
                let a = [s * 0.05 - c * w, -0.045, c * 0.05 + s * w];
                let b = [s * 0.05 + c * w, -0.045, c * 0.05 - s * w];
                m.tri(a, b, tip, col);
                if kind == WHEAT && (i % 2 == 0 || !near) {
                    let [x, y, z] = tip;
                    m.tri(
                        [x - 0.046, y - 0.055, z],
                        [x + 0.046, y - 0.055, z],
                        [x + 0.025, y + 0.133, z + 0.029],
                        [1., 0.74, 0.21],
                    );
                }
                if kind == GREENS && near {
                    m.tri(a, tip, [s * 0.24, h * 0.68, c * 0.24], [0.255, 0.55, 0.09]);
                }
            }
        }
        _ => {
            let (h, col) = match kind {
                DAISY => (0.44, [0.99, 0.89, 0.61]),
                POPPY => (0.39, [0.95, 0.065, 0.035]),
                _ => (0.6, [0.46, 0.19, 0.87]),
            };
            m.tri(
                [-0.024, -0.04, 0.],
                [0.024, -0.04, 0.],
                [0., h, 0.],
                [0.055, 0.235, 0.026],
            );
            if near {
                m.tri(
                    [0., 0.09, 0.],
                    [0.1, 0.25, 0.04],
                    [0., 0.19, 0.],
                    [0.124, 0.36, 0.036],
                );
                if kind == SPIRE {
                    for i in 0..3 {
                        cluster(
                            &mut m,
                            [0., h - i as f32 * 0.065, 0.],
                            0.047 + i as f32 * 0.01,
                            col,
                            4,
                        )
                    }
                } else {
                    for i in 0..6 {
                        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
                        m.tri(
                            [0., h, 0.],
                            [s * 0.098 - c * 0.046, h + 0.037, c * 0.098 + s * 0.046],
                            [s * 0.098 + c * 0.046, h + 0.043, c * 0.098 - s * 0.046],
                            col,
                        )
                    }
                    m.ring([0., h, 0.], 0.038, 0.026, 0.047, 5, [0.99, 0.59, 0.035]);
                }
            } else {
                m.tri([-0.105, h, 0.], [0.105, h, 0.], [0., h + 0.104, 0.082], col)
            }
        }
    }
    m
}

struct Group {
    mesh: Buffer,
    vertices: u32,
    instances: Buffer,
    records: Vec<Instance>,
    uploaded: Vec<Instance>,
}
pub struct Foliage {
    groups: Vec<Group>,
    pub identity: Buffer,
    rows: Patch,
    tiles: BTreeMap<Cell, Patch>,
    pub counts: [u32; TYPES * 2],
    pub excluded: u32,
    pub wind: bool,
}
fn instance_buffer(device: &Device, n: usize) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("Plant transforms"),
        size: n as u64 * 48,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
impl Foliage {
    pub fn evict(&mut self) {
        self.tiles.clear();
    }
    pub fn new(device: &Device) -> Self {
        let groups = (0..TYPES * 2)
            .map(|i| {
                let m = model(i % TYPES, i < TYPES);
                Group {
                    mesh: device.create_buffer_init(&util::BufferInitDescriptor {
                        label: Some("Species geometry"),
                        contents: bytemuck::cast_slice(&m.0),
                        usage: BufferUsages::VERTEX,
                    }),
                    vertices: m.0.len() as u32,
                    instances: instance_buffer(device, 64),
                    records: vec![],
                    uploaded: vec![],
                }
            })
            .collect();
        let identity = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Static mesh"),
            contents: bytemuck::cast_slice(&[0f32; 12]),
            usage: BufferUsages::VERTEX,
        });
        Self {
            groups,
            identity,
            rows: Patch::default(),
            tiles: BTreeMap::new(),
            counts: [0; TYPES * 2],
            excluded: 0,
            wind: true,
        }
    }
    pub fn workshop(&mut self, row: &Row, seed: u32) {
        self.rows = gardens(row, seed)
    }
    pub fn update(
        &mut self,
        device: &Device,
        queue: &Queue,
        t: &Terrain,
        eye: Vec3,
        studio: bool,
    ) -> u32 {
        if !studio {
            let (x, z) = scene::cell(eye);
            self.tiles
                .retain(|&(i, j), _| (x - i).abs() <= 2 && (z - j).abs() <= 2);
            for i in x - 2..=x + 2 {
                for j in z - 2..=z + 2 {
                    self.tiles
                        .entry((i, j))
                        .or_insert_with(|| valley(t, (i, j)));
                }
            }
        }
        for g in &mut self.groups {
            g.records.clear()
        }
        self.excluded = 0;
        for patch in self
            .tiles
            .values()
            .filter(|_| !studio)
            .chain(studio.then_some(&self.rows))
        {
            self.excluded += patch.excluded;
            for plant in &patch.plants {
                let d = plant.data;
                let distance = eye.distance_squared(Vec3::new(d[0], d[1], d[2]));
                let tree = plant.kind <= FIR;
                let limit = if tree {
                    if studio {
                        166.
                    } else {
                        71.
                    }
                } else if plant.kind == GRASS {
                    39.
                } else if studio {
                    135.
                } else {
                    62.
                };
                if distance > limit * limit {
                    continue;
                }
                let switch =
                    t.vegetation.detail_m * (0.94 + d[10] * 0.18) * if tree { 1.65 } else { 1. };
                let index = plant.kind + if distance > switch * switch { TYPES } else { 0 };
                self.groups[index].records.push(d);
            }
        }
        let mut triangles = 0;
        for (g, count) in self.groups.iter_mut().zip(&mut self.counts) {
            *count = g.records.len() as u32;
            if *count == 0 {
                continue;
            }
            if changed(&g.records, &g.uploaded) {
                if g.instances.size() < u64::from(*count) * 48 {
                    g.instances = instance_buffer(device, g.records.len().next_power_of_two());
                }
                queue.write_buffer(&g.instances, 0, bytemuck::cast_slice(&g.records));
                std::mem::swap(&mut g.records, &mut g.uploaded);
            }
            triangles += *count * (g.vertices / 3);
        }
        triangles
    }
    pub fn draw<'a>(&'a self, pass: &mut RenderPass<'a>) {
        for (g, &n) in self.groups.iter().zip(&self.counts) {
            if n == 0 {
                continue;
            }
            pass.set_vertex_buffer(0, g.mesh.slice(..));
            pass.set_vertex_buffer(1, g.instances.slice(..));
            pass.draw(0..g.vertices, 0..n);
        }
    }
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({"species":["oak","fir","grass","wheat","greens","daisy","poppy","spire"],"near":self.counts[..TYPES],"far":self.counts[TYPES..],"batches":self.counts.iter().filter(|&&v|v>0).count(),"excluded_candidates":self.excluded,"visible_instances":self.counts.iter().sum::<u32>()})
    }
}

// Bound the swept footprint of both meshes at maximum wind, independent of camera culling.
pub fn audit(t: &Terrain, row: &Row) -> Result<serde_json::Value, String> {
    let bounds: Vec<_> = (0..TYPES)
        .map(|k| {
            model(k, true)
                .0
                .into_iter()
                .chain(model(k, false).0)
                .fold((0_f32, 0_f32), |(r, h), [x, y, z, ..]| {
                    (r.max(x.hypot(z)), h.max(y))
                })
        })
        .collect();
    let radius = |p: &Plant| {
        let (r, h) = bounds[p.kind];
        (r + 1.06 * h * p.data[7]) * p.data[3]
    };
    let mut checked = 0;
    for cell in (-1..=4).map(|j| (0, j)).chain([(-1, 0), (-1, 1)]) {
        for p in valley(t, cell).plants {
            let [x, _, z, ..] = p.data;
            let r = radius(&p);
            if (x + r >= -39. && x - r <= 1. && (z - 10.).abs() - r < 2.10)
                || (z + r >= 0. && x.abs() - r < 1.38)
                || (x.abs() - r < 3.4 && z.abs() - r < 2.)
            {
                return Err(format!("Valley obstruction at {x},{z} radius {r}"));
            }
            checked += 1;
        }
    }
    let garden = gardens(row, t.vegetation.seed);
    for p in &garden.plants {
        let [x, _, z, ..] = p.data;
        let r = radius(p);
        let slot = ((x / 12.).round() + 5.) as usize;
        let local = x - center(slot);
        if (z + r >= 4. && z - r <= 7.1)
            || (z > 0.
                && z < 4.
                && (local - r < -4.5
                    || (local - row.plots[slot].door_cm as f32 / 100.).abs() - r < 0.97))
        {
            return Err(format!("Workshop obstruction at {x},{z} radius {r}"));
        }
    }
    Ok(
        serde_json::json!({"valley_instances_checked":checked,"workshop_instances_checked":garden.plants.len(),"obstructions":0}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_and_clearance() {
        let mut t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let row = Row::new(&t.cottage, &t.materials);
        let records = |t: &Terrain| {
            valley(t, (0, 0))
                .plants
                .into_iter()
                .map(|p| (p.kind, p.data))
                .collect::<Vec<_>>()
        };
        let original = records(&t);
        assert_eq!(original, records(&t));
        for seed in 0..32 {
            t.vegetation.seed = seed;
            assert_ne!(original, records(&t));
            audit(&t, &row).unwrap();
        }
        t.vegetation.wind = 1.1;
        assert!(t.vegetation.validate().is_err());
    }
    #[test]
    fn all_species_have_cheaper_distant_meshes() {
        let row = Row::new(&Default::default(), &Default::default());
        let patch = gardens(&row, 606);
        for k in 0..TYPES {
            assert!(patch.plants.iter().any(|p| p.kind == k));
            let far = model(k, false).0.len();
            assert!(far > 0 && far < model(k, true).0.len(), "species {k}");
        }
    }
}

fn changed(next: &[Instance], previous: &[Instance]) -> bool {
    bytemuck::cast_slice::<_, u8>(next) != bytemuck::cast_slice::<_, u8>(previous)
}
#[test]
fn detect_position_material_and_lod_changes() {
    let a = [0.; 12];
    for i in 0..12 {
        let mut b = a;
        b[i] = 0.1;
        assert!(changed(&[a, b], &[b, a]));
    }
    assert!(!changed(&[a, a], &[a, a]));
    assert!(changed(&[a], &[a, a]));
}
