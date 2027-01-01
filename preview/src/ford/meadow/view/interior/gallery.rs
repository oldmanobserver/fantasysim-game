//! A sleeping gallery over the rear store. The landing, treads and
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

    pub fn draw(self, m: &mut Mesh, view: V, seed: u32) {
        let (w, d) = (self.half.x, self.half.z);
        let y = Self::RISE;
        let z = self.bottom().z;
        for i in 0..12 {
            let height = y * (i + 1) as f32 / 12.;
            let at = V::new(-(i as f32 + 0.5) / 12., 0., z);
            block(m, at, 1. / 12., height - 0.014, 0.378, WOOD);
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
            let a = V::new(-0.029, 0.071, z + side * 0.189);
            let b = V::new(-0.976, y, z + side * 0.189);
            for i in 0..=5 {
                let foot = a.lerp(b, i as f32 / 5.);
                block(m, foot - V::Y * 0.056, 0.024, 0.303, 0.024, WOOD);
            }
            crate::actors::rod(m, a + V::Y * 0.241, b + V::Y * 0.241, 0.021, 0.021, OAK);
        }
        let landing = V::new(-(w + 1.) * 0.5, y - 0.064, z);
        block(m, landing, w - 1., 0.064, 0.412, WOOD);
        block(
            m,
            V::new(0., y - 0.064, 0.606 - d),
            2. * w,
            0.051,
            1.212,
            WOOD,
        );
        for i in 0..12 {
            let q = V::new(0., y - 0.013, -d + (i as f32 + 0.5) * 0.101);
            block(
                m,
                q,
                2. * w,
                0.013,
                0.1,
                OAK.map(|c| c * (0.8 + 0.33 * noise(seed + i))),
            );
        }
        // Leave an opening in the railing for the top of the stairs.
        for i in 0..=10 {
            let post = V::new(-0.962 + (w + 0.962) * i as f32 / 10., y, 1.191 - d);
            block(m, post, 0.023, 0.209, 0.024, WOOD);
        }
        block(
            m,
            V::new((w - 0.962) * 0.5, y + 0.204, 1.191 - d),
            w + 0.99,
            0.026,
            0.034,
            OAK,
        );
        block(
            m,
            landing + V::new(0., 0.064, 0.184),
            w - 1.,
            0.187,
            0.031,
            WOOD,
        );
        block(
            m,
            V::new(0., y, -d + 0.433),
            0.045,
            if view == V::ZERO { 0.711 } else { 0.148 },
            0.823,
            PLASTER,
        );
        for x in [-w + 0.347, -w + 0.897, w - 0.373] {
            shelf(m, V::new(x, 0., 0.167 - d), seed, false);
        }
        let high = view.z >= -0.01;
        for x in [-w + 0.065, w - 0.065] {
            block(m, V::new(x, 0., 1.155 - d), 0.083, y - 0.064, 0.083, WOOD);
            let h = if view.x * x > 0.01 { 0.123 } else { 0.712 };
            block(m, V::new(x, y, 0.606 - d), 0.056, h, 1.212, PLASTER);
            block(m, V::new(x, y + h, 0.606 - d), 0.069, 0.034, 1.212, WOOD);
        }
        let h = if high { 0.711 } else { 0.115 };
        let back = V::new(0., y, 0.025 - d);
        block(m, back, 2. * w, h, 0.046, PLASTER);
        block(m, back + V::Y * h, 2. * w, 0.033, 0.061, WOOD);
        if high {
            for x in [-0.53 * w, 0.53 * w] {
                let q = back + V::new(x, 0.353, 0.031);
                block(m, q, 0.452, 0.281, 0.027, WOOD);
                block(
                    m,
                    q + V::new(0., 0.027, 0.017),
                    0.411,
                    0.224,
                    0.014,
                    [0.27, 0.49, 0.54],
                );
                block(m, q + V::Z * 0.028, 0.018, 0.27, 0.012, OAK);
                block(m, q + V::new(0., 0.146, 0.028), 0.439, 0.019, 0.012, OAK);
            }
        }
        if view == V::ZERO {
            block(m, V::Y * (y + 0.747), 2. * w, 0.036, 2. * d, WOOD);
            block(m, V::new(0., y, d - 0.025), 2. * w, 0.749, 0.051, PLASTER);
            for sign in [-1., 1.] {
                block(
                    m,
                    V::new(sign * (w - 0.03), y, 0.606),
                    0.061,
                    0.749,
                    2. * d - 1.212,
                    PLASTER,
                );
            }
        }
    }
}
