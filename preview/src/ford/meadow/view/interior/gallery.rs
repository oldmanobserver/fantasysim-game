//! Stacked flights above the rear store. The landing, treads and
//! approach use identical coordinates in the mesh and the walk.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Stairs {
    pub half: V,
}
impl Stairs {
    pub const RISE: f32 = 0.836;
    pub fn bottom(self) -> V {
        V::new(0.142, 0., 1.414 - self.half.z)
    }
    pub fn top(self) -> V {
        V::new(-1.134, Self::RISE, self.bottom().z)
    }
    pub fn passage(self) -> V {
        V::new(self.top().x, Self::RISE, 0.992 - self.half.z)
    }

    pub fn draw(self, m: &mut Mesh) {
        // Open underneath, so people can climb the preceding flight.
        let y = Self::RISE;
        let z = self.bottom().z;
        for i in 0..12 {
            let height = y * (i + 1) as f32 / 12.;
            let at = V::new(-(i as f32 + 0.5) / 12., 0., z);
            rect(
                m,
                at + V::Y * (height - 0.083).max(0.),
                -1. / 12.,
                0.378,
                WOOD,
            );
            block(
                m,
                at + V::Y * (height - 0.083).max(0.),
                1. / 12.,
                height.min(0.083) - 0.014,
                0.378,
                WOOD,
            );
            block(m, at + V::Y * (height - 0.014), 0.092, 0.014, 0.39, OAK);
            block(
                m,
                at + V::new(0.042, height - 0.014, 0.),
                0.009,
                0.014,
                0.38,
                BRASS,
            );
        }
        for side in [-1., 1.] {
            // Attach ceiling supports to the room below so they don't hang
            // from the underside of an isolated upper floor.
            let joist = V::new(0., y - 0.101, z + side * 0.242);
            block(m, joist, 2. * self.half.x, 0.055, 0.068, WOOD);
            rect(m, joist, -2. * self.half.x, 0.068, WOOD);
            let a = V::new(-0.029, 0.071, z + side * 0.189);
            let b = V::new(-0.976, y, z + side * 0.189);
            for i in 0..=5 {
                let foot = a.lerp(b, i as f32 / 5.);
                block(m, foot - V::Y * 0.056, 0.024, 0.303, 0.024, WOOD);
            }
            crate::actors::rod(m, a + V::Y * 0.241, b + V::Y * 0.241, 0.021, 0.021, OAK);
        }
    }

    pub fn deck(self, m: &mut Mesh, seed: u32) {
        let (w, d) = (self.half.x, self.half.z);
        let z = self.bottom().z;
        // Both the ceiling below and the walking surface above use the same opening.
        for (x0, x1, z0, z1) in [
            (-w, w, -d, z - 0.206),
            (-w, w, z + 0.206, d),
            (-w, -1.01, z - 0.206, z + 0.206),
            (0.01, w, z - 0.206, z + 0.206),
        ] {
            let x = (x0 + x1) * 0.5;
            // Valley blocks have no underside. Give this ceiling a downward face.
            rect(
                m,
                V::new(x, -0.047, (z0 + z1) * 0.5),
                x0 - x1,
                z1 - z0,
                WOOD,
            );
            block(
                m,
                V::new(x, -0.047, (z0 + z1) * 0.5),
                x1 - x0,
                0.036,
                z1 - z0,
                WOOD,
            );
            let n = ((z1 - z0) * 9.).ceil() as u32;
            let spacing = (z1 - z0) / n as f32;
            for i in 0..n {
                let q = V::new(x, -0.011, z0 + spacing * (i as f32 + 0.5));
                block(
                    m,
                    q,
                    x1 - x0,
                    0.012,
                    spacing - 0.001,
                    OAK.map(|c| c * (0.81 + 0.32 * noise(seed + i))),
                );
            }
        }
        for sign in [-1., 1.] {
            let p = V::new(-0.5, 0., z + sign * 0.224);

            for x in [-1., 0.] {
                let q = V::new(x, 0., p.z);
                block(m, q, 0.039, 0.219, 0.039, WOOD);
                block(m, q + V::Y * 0.219, 0.048, 0.016, 0.048, BRASS);
            }
            for i in -4..=4 {
                block(m, p + V::X * (i as f32 * 0.122), 0.021, 0.181, 0.023, WOOD);
            }
            block(m, p + V::Y * 0.176, 1.02, 0.026, 0.033, OAK);
        }
    }
}
