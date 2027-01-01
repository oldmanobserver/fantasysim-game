//! Compact runs of architectural blocks without changing triangle order.
//! Use absolute endpoints rather than a scale matrix to preserve all f32
//! coordinates through both the shadow and color shaders.
use super::*;
use std::ops::Range;

type Vertex = [f32; 6];
type Block = [f32; 12];
const COUNT: usize = 30;
const MIN: usize = 12;
// Four walls and top emitted by valley::block. Bits are X,Y,Z endpoints.
const CORNERS: [usize; COUNT] = [
    0, 4, 6, 0, 6, 2, 4, 5, 7, 4, 7, 6, 5, 1, 3, 5, 3, 7, 1, 0, 2, 1, 2, 3, 2, 6, 7, 2, 7, 3,
];
fn block(v: &[Vertex]) -> Option<Block> {
    let a = v[0];
    let b = v[8];
    if a[1] != v[1][1] || a[1] == b[1] || a[0] == b[0] || a[2] == b[2] || a[3..] != b[3..] {
        return None;
    }
    let swap = v[1][0] != a[0];
    for (p, bits) in v.iter().zip(CORNERS) {
        let x = if swap { 4 } else { 1 };
        let z = if swap { 1 } else { 4 };
        if p[0] != if bits & x == 0 { a[0] } else { b[0] }
            || p[1] != if bits & 2 == 0 { a[1] } else { b[1] }
            || p[2] != if bits & z == 0 { a[2] } else { b[2] }
            || p[3..] != a[3..]
        {
            return None;
        }
    }
    Some([
        a[0],
        a[1],
        a[2],
        -1.,
        b[0],
        b[1],
        b[2],
        u8::from(swap) as f32,
        a[3],
        a[4],
        a[5],
        0.,
    ])
}

#[derive(Default)]
struct Packed {
    vertices: Vec<Vertex>,
    data: Vec<Block>,
    draws: Vec<(Range<u32>, Range<u32>)>,
}
impl Packed {
    fn ordinary(&mut self, src: &[Vertex]) {
        if !src.is_empty() {
            let first = self.vertices.len() as u32;
            self.vertices.extend_from_slice(src);
            self.draws.push((first..self.vertices.len() as u32, 0..1));
        }
    }
    fn pack(src: &[Vertex]) -> Option<Self> {
        let mut packed = Self::default();
        let mut pending = 0;
        let mut i = 0;
        while i + COUNT * MIN <= src.len() {
            // Cheap rejects before examining all thirty vertices.
            if src[i][1] != src[i + 1][1] || src[i][1] == src[i + 2][1] || src[i] != src[i + 3] {
                i += 3;
                continue;
            }
            let start = i;
            while i + COUNT <= src.len() && block(&src[i..]).is_some() {
                i += COUNT;
            }
            if i - start < COUNT * MIN {
                i = i.max(start + 3);
                continue;
            }
            if packed.data.is_empty() {
                packed.data.push([0.; 12]);
                packed.vertices.extend(CORNERS.map(|c| {
                    [
                        (c & 1) as f32,
                        ((c >> 1) & 1) as f32,
                        ((c >> 2) & 1) as f32,
                        0.,
                        0.,
                        0.,
                    ]
                }));
            }
            packed.ordinary(&src[pending..start]);
            let offset = packed.data.len() as u32;
            packed.data.extend(
                src[start..i]
                    .as_chunks::<COUNT>()
                    .0
                    .iter()
                    .map(|v| block(v).unwrap()),
            );
            packed
                .draws
                .push((0..COUNT as u32, offset..packed.data.len() as u32));
            pending = i;
        }
        if packed.data.is_empty() {
            return None;
        }
        packed.ordinary(&src[pending..]);
        Some(packed)
    }
}
pub(super) struct Plan {
    instances: Buffer,
    draws: Vec<(Range<u32>, Range<u32>)>,
}
pub(super) type Layer = (Batch, Option<Plan>);
pub(super) fn stream(
    device: &Device,
    queue: &Queue,
    slot: Option<Layer>,
    vertices: &[Vertex],
    enabled: bool,
) -> Layer {
    let mut buf = slot.map(|s| s.0);
    let packed = enabled.then(|| Packed::pack(vertices)).flatten();
    stream_vertices(
        device,
        queue,
        &mut buf,
        packed.as_ref().map_or(vertices, |p| p.vertices.as_slice()),
    );
    let plan = packed.map(|p| Plan {
        instances: device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Building instances"),
            contents: bytemuck::cast_slice(&p.data),
            usage: BufferUsages::VERTEX,
        }),
        draws: p.draws,
    });
    (buf.unwrap(), plan)
}
pub(super) fn draw<'a>(
    pass: &mut RenderPass<'a>,
    identity: &'a Buffer,
    (buf, n): &'a Batch,
    plan: Option<&'a Plan>,
) {
    pass.set_vertex_buffer(0, buf.slice(..));
    if let Some(plan) = plan {
        pass.set_vertex_buffer(1, plan.instances.slice(..));
        for (vertices, instances) in &plan.draws {
            pass.draw(vertices.clone(), instances.clone());
        }
        pass.set_vertex_buffer(1, identity.slice(..));
    } else {
        pass.draw(0..*n, 0..1);
    }
}

#[test]
fn preserve_mixed_runs_reversed_axes_and_materials() {
    let mut v = vec![[0.; 6]; 3];
    for i in 0..32 {
        v.extend(CORNERS.map(|c| {
            let (x, z) = if i % 2 == 0 {
                (c & 1, c & 4)
            } else {
                (c & 4, c & 1)
            };
            [
                x as f32 + i as f32,
                -(c as i32 & 2) as f32,
                z as f32,
                8193.,
                i as f32,
                0.,
            ]
        }));
    }
    v[3 + COUNT * 16 + 27][4] += 1.;
    let p = Packed::pack(&v).unwrap();
    assert!(p.vertices.len() < v.len() / 3);
    let mut out = Vec::new();
    for (range, instances) in p.draws {
        for i in instances {
            let a = p.data[i as usize];
            for j in range.clone() {
                let mut q = p.vertices[j as usize];
                if i > 0 {
                    if a[7] > 0. {
                        q.swap(0, 2);
                    }
                    for k in 0..3 {
                        q[k] = if q[k] == 0. { a[k] } else { a[4 + k] };
                    }
                    q[3..].copy_from_slice(&a[8..11]);
                }
                out.push(q);
            }
        }
    }
    assert_eq!(out, v);
    assert!(Packed::pack(&v[..COUNT * MIN]).is_none());
}
