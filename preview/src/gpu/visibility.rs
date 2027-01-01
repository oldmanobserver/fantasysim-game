//! Static geometry has no plant transform. Conservative clip-plane tests
//! preserve batches straddling the eye or any screen edge.
use glam::{Mat4, Vec3};
pub(super) struct Bounds {
    lo: Vec3,
    hi: Vec3,
}
impl Bounds {
    pub fn new(vertices: &[[f32; 6]]) -> Option<Self> {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for &[x, y, z, r, _, _] in vertices {
            // Negative material tags can override clip position in the shader.
            if r < -1.5 {
                return None;
            }
            let p = Vec3::new(x, y, z);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Some(Self { lo, hi })
    }
    pub fn visible(&self, m: Mat4) -> bool {
        let x = m.row(0);
        let y = m.row(1);
        let z = m.row(2);
        let w = m.row(3);
        // The supporting corner maximizes the signed plane distance.
        [w + x, w - x, w + y, w - y, z, w - z]
            .into_iter()
            .all(|plane| {
                let corner = Vec3::select(plane.truncate().cmpge(Vec3::ZERO), self.hi, self.lo);
                plane.dot(corner.extend(1.)) >= -0.001
            })
    }
}
#[test]
fn reject_only_disjoint_boxes() {
    let m = Mat4::IDENTITY;
    let box_at = |a, b| Bounds::new(&[[a, 0., 0.1, 1., 0., 0.], [b, 0., 0.9, 1., 0., 0.]]).unwrap();
    assert!(!box_at(-3., -2.).visible(m));
    assert!(!box_at(2., 3.).visible(m));
    assert!(box_at(-3., 3.).visible(m));
    assert!(box_at(1., 2.).visible(m));
    assert!(Bounds::new(&[[3., 0., 0., -3., 0., 0.]]).is_none());
}
