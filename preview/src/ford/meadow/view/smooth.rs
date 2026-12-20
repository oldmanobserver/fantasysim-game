//! Preserve the existing six-float mesh stride. Each component reserves the
//! low five integer bits and fraction for material data. Bits above those
//! hold a signed direction biased by 64. Decode before raster interpolation.
//! Keep this layout in sync with vs() in view.wgsl.
use super::*;
type Vertex = [f32; 6];

fn encode(v: &mut Vertex, n: V) {
    for (slot, x) in v[3..].iter_mut().zip(n.to_array()) {
        debug_assert!((0. ..32.).contains(slot));
        *slot += ((x * 62.).round() + 64.) * 32.;
    }
}
fn unpack(v: &mut Vertex) -> V {
    let mut n = V::ZERO;
    for (i, slot) in v[3..].iter_mut().enumerate() {
        let packed = (*slot / 32.).floor();
        *slot -= packed * 32.;
        n[i] = (packed - 64.) / 62.;
    }
    n
}
pub(super) fn turn(v: &mut Vertex, s: f32, c: f32, mirror: f32, vertical: f32) {
    if v[3] < 64. {
        return;
    }
    let n = unpack(v);
    let rotated = V::new(
        c * mirror * n.x - s * n.z,
        n.y / vertical,
        s * mirror * n.x + c * n.z,
    );
    encode(v, rotated.normalize_or_zero());
}
pub(super) fn round(mesh: &mut Mesh, first: usize, p: V, axes: V) {
    let inv = V::ONE / (axes * axes);
    for v in &mut mesh.0[first..] {
        let offset = V::new(v[0], v[1], v[2]) - p;
        encode(v, (offset * inv).normalize_or_zero());
    }
}

#[test]
fn pigment_and_direction_survive_mirroring() {
    for tag in [[15., 1.14, 3.], [0.806, 0.201, 0.111]] {
        let mut v = [0., 0., 0., tag[0], tag[1], tag[2]];
        encode(&mut v, V::new(0.6, 0.8, 0.));
        turn(&mut v, 1., 0., -1., 1.);
        let n = unpack(&mut v);
        assert!(n.distance(V::new(0., 0.8, -0.6)) < 0.02);
        for i in 0..3 {
            assert!((v[i + 3] - tag[i]).abs() < 0.00026);
        }
    }
}
