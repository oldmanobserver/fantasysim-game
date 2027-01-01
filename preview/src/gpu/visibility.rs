//! Static geometry has no plant transform. Conservative clip-plane tests
//! preserve batches straddling the eye or any screen edge.
use glam::{Mat4, Vec3};
// Keep mixed triangles and every possible clip-space override. The terrain
// builder appends immutable bedrock after all surface terrain.
pub(super) fn surface_count(vertices: &[[f32; 6]]) -> u32 {
    let buried = vertices
        .rchunks_exact(3)
        .take_while(|tri| {
            tri.iter()
                .all(|&[_, y, _, tag, _, _]| y < -2.51 && tag - 8192. > -1.49)
        })
        .count();
    (vertices.len() - 3 * buried) as u32
}
#[test]
fn bedrock_suffix_leaves_mixed_cables_and_openings() {
    let mut v = [[0., -8., 0., 8193., 0., 0.]; 12];
    assert_eq!(surface_count(&v), 0);
    v[1][3] = 1.;
    assert_eq!(surface_count(&v), 3);
    v[5][1] = -2.5;
    assert_eq!(surface_count(&v), 6);
    v[8][3] = 8190.;
    assert_eq!(surface_count(&v), 9);
}

pub(super) struct Bounds {
    lo: Vec3,
    hi: Vec3,
    buried: bool,
}
impl Bounds {
    pub fn new(vertices: &[[f32; 6]]) -> Option<Self> {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        let mut buried = true;
        for &[x, y, z, r, _, _] in vertices {
            // Negative material tags can override clip position in the shader.
            let below = r > 8000.;
            let tint = if below { r - 8192. } else { r };
            buried &= below && y < -2.51 && tint > -1.49;
            if tint < -1.5 {
                return None;
            }
            let p = Vec3::new(x, y, z);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Some(Self { lo, hi, buried })
    }
    pub fn exposed(&self, focus: f32) -> bool {
        // Mirror the surface inspection mask in view.wgsl.
        !self.buried || !(0.0..100.).contains(&focus)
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

#[test]
fn never_hide_open_cellars_or_mixed_batches() {
    let under = [0., -3., 0., 8193., 0., 0.];
    let b = Bounds::new(&[under]).unwrap();
    assert!(b.exposed(-0.1) && b.exposed(100.));
    assert!(!b.exposed(0.));
    assert!(Bounds::new(&[under, [0.; 6]]).unwrap().exposed(0.));
    assert!(Bounds::new(&[[0., -3., 0., 8190., 0., 0.]]).is_none());
}

#[derive(Default)]
pub(super) struct Buildings(Option<Box<[u8]>>);
impl Buildings {
    pub fn reuse(&mut self, bytes: &[u8]) -> bool {
        if self.0.as_deref() == Some(bytes) {
            return true;
        }
        // Bound CPU copies even if the player zooms out over a metropolis.
        self.0 = (bytes.len() <= 16 * 1024 * 1024).then(|| bytes.into());
        false
    }
}
#[test]
fn changing_even_one_material_invalidates_the_layer() {
    let mut b = Buildings::default();
    assert!(!b.reuse(&[]));
    assert!(!b.reuse(&[1, 2]));
    assert!(b.reuse(&[1, 2]));
    assert!(!b.reuse(&[1, 3]));
    assert!(!b.reuse(&[1]));
    assert!(!b.reuse(&[]));
}
