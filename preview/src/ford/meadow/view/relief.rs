//! Heights at tile corners. The two triangles used for rendering are also
//! used for mouse picking. Roads and lots retain the underlying slope.
use super::*;

const N: usize = SIDE as usize + 1;
#[derive(Default, PartialEq)]
pub(crate) struct Relief(Vec<f32>);

impl Relief {
    pub(crate) fn bake(g: &Meadow) -> Self {
        let water = channel(g);
        let phase = (g.city.landscape_seed() % 997) as f32 * 0.13;
        let shift =
            if g.city.region_independent() && g.city.district_number() != g.city.capital_number() {
                phase
            } else {
                0.
            };
        let mut heights = vec![0.; N * N];
        for (i, h) in heights.iter_mut().enumerate() {
            let x = (i % N) as f32 * 2. - SIDE as f32;
            let z = (i / N) as f32 * 2. - SIDE as f32;
            let u = (x * 0.079 + z * 0.048 + shift).sin();
            let v = (z * 0.121 - x * 0.035 - shift).cos();
            let meadow = ((x.abs().max(z.abs()) - 8.) / 32.).clamp(0., 1.);
            *h = (1.48 + 1.1 * u + 0.98 * v + 0.31 * (x * 0.23 + z * 0.17).sin()).max(0.)
                * (0.29 + 0.71 * meadow);
            // Vary the contours before applying common bank and grade constraints.
            match g.city.world.landform {
                Landform::Vale => {}
                Landform::Ridges => {
                    let fold = (x * 0.106 + z * 0.038 + phase + v * 0.65).sin();
                    *h = (*h * 0.42 + 3.1 * fold * fold).min(3.95);
                }
                Landform::Lowlands => *h = 0.14 * *h + 0.38 * (1. + (z * 0.05 + phase + u).sin()),
            }
        }
        // Keep the banks at the water datum. Roads, parcels, trees and civic
        // reservations never participate in this mask.
        for id in 0..PLANE {
            let p = point(id);
            let (x, w) = landscape::reach(p.z);
            if (p.x - x).abs() < w + 4.
                || p.x.abs().max(p.z.abs()) >= SIDE as f32 - 1.
                || water.is_some_and(|(q, lo, hi)| {
                    (p.x - q.x).abs() < 4.
                        && (lo as f32 * 2. - 1. ..=hi as f32 * 2. + 1.).contains(&(p.z - q.z))
                })
            {
                let k = id as usize + usize::from(id / SIDE);
                for i in [k, k + 1, k + N, k + N + 1] {
                    heights[i] = 0.;
                }
            }
        }
        // Two distance-transform sweeps bound each axis. Even diagonally,
        // the steepest rendered triangle rises less than 0.35 per tile.
        const STEP: f32 = 0.24;
        for i in N..N * N {
            heights[i] = heights[i].min(heights[i - N] + STEP);
            if i % N != 0 {
                heights[i] = heights[i].min(heights[i - 1] + STEP);
            }
        }
        for i in (0..N * N - N).rev() {
            heights[i] = heights[i].min(heights[i + N] + STEP);
            if i % N != N - 1 {
                heights[i] = heights[i].min(heights[i + 1] + STEP);
            }
        }
        Self(heights)
    }
    pub(crate) fn rise(&self, p: V) -> f32 {
        let x = (p.x + SIDE as f32) * 0.5;
        let z = (p.z + SIDE as f32) * 0.5;
        if self.0.is_empty() || !(0. ..SIDE as f32).contains(&x) || !(0. ..SIDE as f32).contains(&z)
        {
            return 0.;
        }
        let i = z as usize * N + x as usize;
        let (a, b) = (x.fract(), z.fract());
        let mid = if b > a { self.0[i + N] } else { self.0[i + 1] };
        self.0[i] * (1. - a.max(b)) + self.0[i + N + 1] * a.min(b) + mid * (a - b).abs()
    }
    pub(crate) fn pick(&self, eye: V, ray: V) -> V {
        let end = (0.55 - eye.y) / ray.y;
        if self.0.is_empty() {
            return eye + ray * end;
        }
        let mut t = ((4.6 - eye.y) / ray.y).max(0.);
        let mut last = t;
        while t < end {
            let p = eye + ray * t;
            if p.y <= 0.55 + self.rise(p) {
                break;
            }
            last = t;
            t += 0.24;
            if t > 4. * SIDE as f32 {
                return eye + ray * end;
            }
        }
        let mut hi = t.min(end);
        for _ in 0..13 {
            let k = (last + hi) * 0.5;
            let p = eye + ray * k;
            if p.y > 0.55 + self.rise(p) {
                last = k
            } else {
                hi = k
            }
        }
        eye + ray * hi
    }
    pub(super) fn hills(&self, m: &mut Mesh) {
        if self.0.is_empty() {
            return;
        }
        let at = |i: usize| {
            V::new(
                (i % N) as f32 * 2. - SIDE as f32,
                0.5 + self.0[i],
                (i / N) as f32 * 2. - SIDE as f32,
            )
        };
        for z in 0..N - 1 {
            for x in 0..N - 1 {
                let i = z * N + x;
                if [i, i + 1, i + N, i + N + 1].iter().any(|&k| self.0[k] > 0.) {
                    quad(
                        m,
                        [at(i), at(i + N), at(i + N + 1), at(i + 1)],
                        [16., 1., 0.22],
                    );
                }
            }
        }
    }
}
#[test]
fn hill_pick_and_permanent_grades() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let r = Relief::bake(&g);
    let id = (0..PLANE).find(|&i| r.rise(point(i)) > 2.5).unwrap();
    let p = point(id) + V::Y * r.rise(point(id));
    let ray = V::new(0.3, -1., 0.65).normalize();
    assert!(r.pick(p - ray * 15., ray).distance(p) < 0.001);
    assert_eq!(g.city.edit(id, id, Stone), 1);
    let home = adjacent(id).next().unwrap();
    assert_eq!(g.city.edit(home, home, Homes), 1);
    for _ in 0..8 {
        g.city.step();
    }
    assert!(g.city.world.lots[&home].built());
    let developed = Relief::bake(&g);
    assert_eq!(developed.0, r.0);
    assert!(developed.pick(p - ray * 15., ray).distance(p) < 0.001);
    for i in 0..N * N - N {
        if i % N != N - 1 {
            assert!((r.0[i] - r.0[i + 1]).abs() < 0.241);
        }
        assert!((r.0[i] - r.0[i + N]).abs() < 0.241);
    }
    assert!((0..PLANE)
        .filter(|&i| river_tile(i))
        .all(|i| r.rise(point(i)) == 0.));
    assert!((0..PLANE).any(|i| i % SIDE > 96 && i / SIDE > 96 && r.rise(point(i)) > 1.));
}

#[test]
fn landscapes_survive_reload_and_keep_banks_clear() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    let mut previous = Relief::bake(&g);
    for form in [Landform::Ridges, Landform::Lowlands] {
        g.city.world.landform = form;
        let bytes = g.city.encode()?;
        g.city.world.landform = Landform::Vale;
        g.city.restore(&bytes)?;
        assert_eq!(g.city.world.landform, form);
        let r = Relief::bake(&g);
        assert!(r != previous);
        assert!((0..PLANE)
            .filter(|&i| river_tile(i))
            .all(|i| r.rise(point(i)) == 0.));
        assert!(r
            .0
            .iter()
            .zip(r.0.iter().skip(N))
            .all(|(a, b)| (a - b).abs() < 0.241));
        previous = r;
    }
    Ok(())
}
