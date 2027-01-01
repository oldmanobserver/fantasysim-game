//! Regional guests and a single reference stage for door, garment and body
//! clearance checks. A guest is a visitor, never a synthetic town resident.
use super::*;

pub(in crate::ford::meadow) const CALIBRATION_NAMES: [&str; 8] = [
    "Human",
    "Dwarf",
    "Elf",
    "Gnome",
    "Halfling",
    "Draconian",
    "Orc",
    "Goblin",
];

const SEA: Color = [0.024, 0.284, 0.288];
const PLUM: Color = [0.263, 0.062, 0.269];
const BONE: Color = [0.95, 0.798, 0.531];

/// Outfit, complexion, hair, shoulder height and breadth in the walking rig.
/// The short profiles have their own limb lengths and adult proportions.
fn attire(profile: usize) -> (Costume, f32, f32) {
    let (cloth, skin, hair, h, w) = match profile {
        3 => (
            SEA,
            [0.756, 0.373, 0.212],
            [0.74, 0.668, 0.498],
            1.073,
            0.196,
        ),
        4 => (
            [0.602, 0.244, 0.039],
            [0.579, 0.25, 0.126],
            RUSSET,
            1.123,
            0.224,
        ),
        5 => (
            PLUM,
            [0.634, 0.204, 0.071],
            [0.259, 0.04, 0.017],
            1.473,
            0.232,
        ),
        6 => (
            [0.136, 0.181, 0.382],
            [0.246, 0.412, 0.218],
            INK,
            1.494,
            0.277,
        ),
        7 => (
            [0.498, 0.098, 0.075],
            [0.37, 0.531, 0.113],
            [0.062, 0.042, 0.019],
            1.123,
            0.183,
        ),
        _ => unreachable!(),
    };
    let costume = Costume {
        cloth,
        skin,
        hair,
        dye: (4 << 12) | ((profile as u32) << 16) | if profile == 4 { 64 } else { 0 },
        dwarf: false,
        elf: false,
        gown: false,
        close: true,
    };
    (costume, h, w)
}

fn headwear(m: &mut Mesh, c: &Costume, h: V, profile: usize, phase: f32) {
    let first = m.0.len();
    for s in [-1., 1.] {
        let pt = |x, y, z| h + V::new(x, y, s * z);
        match profile {
            3 => {
                // Twin brass-rimmed lenses and a turned-up cap.
                let center = pt(0.174, 0.017, 0.077);
                let rim = |i: usize| {
                    let (sn, cs) = (i as f32 * TAU / 10.).sin_cos();
                    center + V::new(-cs * 0.013, sn * 0.052, s * cs * 0.052)
                };
                for i in 0..10 {
                    rod(m, rim(i), rim(i + 1), 0.009, 0.009, BRASS);
                }
                rod(m, rim(0), pt(-0.056, 0.039, 0.197), 0.009, 0.012, BRASS);
                lobe(
                    m,
                    pt(0.03, -0.166, 0.148),
                    V::new(0.085, 0.113, 0.057),
                    c.hair,
                );
            }
            4 => {
                for i in 0..4 {
                    let t = i as f32;
                    lobe(
                        m,
                        pt(0.087 - 0.086 * t, 0.099 + (t * 1.15).sin() * 0.036, 0.164),
                        V::new(0.101, 0.132, 0.084),
                        if i % 2 == 0 {
                            RUSSET
                        } else {
                            [0.395, 0.141, 0.051]
                        },
                    );
                }
                lobe(m, pt(-0.028, -0.063, 0.193), V::splat(0.024), BRASS);
            }
            5 => {
                // Swept horns, cheek fans, scaled brow and a broad muzzle.
                let a = pt(-0.057, 0.149, 0.129);
                let b = pt(-0.161, 0.268, 0.193);
                rod(m, a, b, 0.087, 0.053, LEATHER);
                rod(m, b, pt(-0.271, 0.378, 0.211), 0.053, 0.002, BONE);
                for i in 0..3 {
                    let t = i as f32;
                    rod(
                        m,
                        pt(-0.006, 0.065 - t * 0.065, 0.134),
                        pt(-0.138, 0.131 - t * 0.096, 0.265 - t * 0.015),
                        0.06,
                        0.004,
                        c.skin,
                    );
                }
                lobe(
                    m,
                    pt(0.238, -0.033, 0.051),
                    V::new(0.017, 0.013, 0.017),
                    INK,
                );
            }
            6 => {
                // Wide jaw, paired upward tusks and bound braids.
                rod(
                    m,
                    pt(0.185, -0.124, 0.084),
                    pt(0.219, -0.018, 0.106),
                    0.032,
                    0.004,
                    BONE,
                );
                for i in 0..4 {
                    let a = pt(-0.136, 0.022 - i as f32 * 0.071, 0.149);
                    lobe(m, a, V::splat(0.071), if i == 2 { BRASS } else { INK });
                }
            }
            7 => {
                let ear = pt(-0.01, 0., 0.119);
                let tip = pt(-0.135, 0.136, 0.395);
                rod(m, ear, tip, 0.102, 0.006, c.skin);
                rod(
                    m,
                    ear + V::X * 0.064,
                    tip + V::new(0.047, -0.018, -s * 0.049),
                    0.056,
                    0.003,
                    [0.498, 0.303, 0.146],
                );
                lobe(m, pt(-0.035, -0.042, 0.212), V::splat(0.029), BRASS);
            }
            _ => unreachable!(),
        }
    }
    match profile {
        3 => {
            rod(
                m,
                h + V::new(0.191, 0.017, -0.027),
                h + V::new(0.191, 0.017, 0.027),
                0.009,
                0.009,
                BRASS,
            );
            let p = h + V::Y * 0.144;
            m.ring(p.to_array(), 0.226, 0.218, 0.073, 12, BRICK);
            rod(
                m,
                p + V::Y * 0.066,
                p + V::new(-0.145, 0.365, 0.),
                0.219,
                0.023,
                BRICK,
            );
            lobe(m, p + V::new(-0.149, 0.369, 0.), V::splat(0.046), BRASS);
        }
        5 => lobe(
            m,
            h + V::new(0.152, -0.074, 0.),
            V::new(0.117, 0.078, 0.125),
            c.skin,
        ),
        6 => {
            lobe(
                m,
                h + V::new(0.107, -0.139, 0.),
                V::new(0.096, 0.069, 0.144),
                c.skin,
            );
            lobe(
                m,
                h + V::new(-0.098, 0.231, 0.),
                V::new(0.139, 0.123, 0.126),
                INK,
            );
        }
        7 => rod(
            m,
            h + V::new(0.159, -0.003, 0.),
            h + V::new(0.259, -0.066, 0.),
            0.054,
            0.011,
            c.skin,
        ),
        _ => {}
    }
    // Match the neutral head turn in Costume::face, including the idle motion.
    let (sn, cs) = (0.06 * (phase * TAU).sin()).sin_cos();
    for v in &mut m.0[first..] {
        smooth::turn(v, sn, cs, 1., 1.);
        let (x, z) = (v[0], v[2]);
        v[0] = cs * x - sn * z;
        v[2] = sn * x + cs * z;
    }
}

/// Use the same adult mesh, animation and eye reference for a day visitor
/// and a permanent resident. Existing human/elf/dwarf blends stay unchanged.
pub(in crate::ford::meadow::view) fn profile(ancestry: u8) -> Option<usize> {
    if ancestry < 8 {
        None
    } else {
        Some(ancestry.ilog2() as usize)
    }
}

pub(in crate::ford::meadow::view) fn dimensions(profile: usize) -> (f32, f32) {
    [
        (0.225, 0.202),
        (0.249, 0.226),
        (0.313, 0.313),
        (0.331, 0.313),
        (0.232, 0.214),
    ][profile - 3]
}

pub(in crate::ford::meadow::view) fn short(ancestry: u8) -> bool {
    profile(ancestry).map_or(ancestry & 2 != 0, |i| matches!(i, 3 | 4 | 7))
}
pub(in crate::ford::meadow::view) fn eyes(ancestry: u8) -> f32 {
    profile(ancestry).map_or_else(
        || if short(ancestry) { 1.361 } else { 1.665 },
        |i| attire(i).1 + 0.231,
    )
}

#[derive(Default)]
struct Motion {
    moving: bool,
    reach: Option<V>,
    seed: u32,
    range: f32,
    tucked: bool,
}

pub(in crate::ford::meadow::view) fn resident(
    m: &mut Mesh,
    phase: f32,
    ancestry: u8,
    seed: u32,
    range: f32,
    moving: bool,
    pose: Option<interior::visit::Pose>,
) {
    let reach = pose.and_then(|p| p.reach);
    if let Some(i) = profile(ancestry) {
        regional(
            m,
            i,
            phase,
            Motion {
                moving,
                reach,
                seed,
                range,
                tucked: pose.is_some(),
            },
        );
    } else {
        draw_walker(
            m,
            phase,
            (ancestry & 2 != 0, ancestry & 4 != 0),
            seed,
            range,
            moving,
            reach,
        );
    }
}

fn regional(m: &mut Mesh, profile: usize, phase: f32, motion: Motion) {
    let (mut c, h, w) = attire(profile);
    let shoulder = h + 0.013 * (phase * TAU).cos();
    if motion.seed != 0 {
        c.cloth = match hash(motion.seed) % 4 {
            0 => c.cloth,
            i => DYES[(i as usize + profile) % DYES.len()],
        };
        c.dye |= hash(motion.seed) & 0xfff00000;
    }
    if motion.range > 26. {
        m.ring([0., 0., 0.], w * 1.31, w, shoulder, 5, c.cloth);
        band(m, V::Y * shoulder, 0.126, 0.165, 0.33, 5, c.skin);
        m.ring([0., shoulder + 0.29, 0.], 0.204, 0., 0.184, 5, c.hair);
        return;
    }
    c.close = motion.range < 9.;
    c.dress(m, shoulder, w, phase);
    let head = V::Y * (shoulder + 0.217);
    c.face(m, head, phase);
    if c.close {
        headwear(m, &c, head, profile, phase);
    }
    let short = h < 1.2;
    for s in [-1.0_f32, 1.] {
        let cycle = (phase + s.max(0.) * 0.5).rem_euclid(1.);
        let foot = step_ankle(cycle, s, s * w * 0.55, motion.moving, short, false);
        boot(m, foot, shoulder, false, short, c.close);
        if profile == 4 {
            lobe(
                m,
                foot + V::new(0.101, -0.014, 0.),
                V::new(0.176, 0.073, 0.117),
                RUSSET,
            );
        }
        let arm = V::new(0., shoulder - 0.069, s * w * 1.13);
        let (elbow, hand) = if let Some(grip) = motion.reach {
            let point = V::new(grip.x, grip.y, grip.z * s);
            (
                arm.lerp(point, 0.5) + V::new(-0.064, -0.041, s * 0.037),
                point,
            )
        } else {
            let swing = if motion.moving {
                -(TAU * cycle).cos() * 0.377
            } else {
                0.
            };
            let elbow = arm
                + V::new(
                    -0.028 + 0.254 * swing.sin(),
                    -(if short { 0.211 } else { 0.266 }) * swing.cos(),
                    s * 0.067,
                );
            let hand = elbow
                + V::new(
                    0.14 + 0.023 * (phase * TAU + s).sin() + 0.188 * swing.sin(),
                    -(if short { 0.132 } else { 0.195 }) * swing.cos(),
                    -s * 0.022,
                );
            (elbow, hand)
        };

        rod(m, arm, elbow, 0.118, 0.095, c.cloth);
        lobe(m, arm, V::new(0.124, 0.119, 0.111), c.cloth);
        rod(m, elbow, hand, 0.085, 0.055, c.skin);
        rod(
            m,
            elbow.lerp(hand, 0.4),
            elbow.lerp(hand, 0.8),
            0.081,
            0.072,
            LEATHER,
        );
        rod(
            m,
            elbow.lerp(hand, 0.78),
            elbow.lerp(hand, 0.88),
            0.076,
            0.071,
            BRASS,
        );
        lobe(m, hand, V::new(0.069, 0.082, 0.059), c.skin);
    }
    if profile == 5 {
        let base = V::new(-0.196, shoulder - 0.49, 0.);
        let mid = if motion.tucked {
            V::new(-0.233, 0.549, 0.141)
        } else {
            V::new(-0.479, 0.353, 0.)
        };
        let tip = if motion.tucked {
            V::new(0.076, 0.303, 0.294)
        } else {
            V::new(-0.815, 0.156, 0.114 * (phase * TAU).sin())
        };
        rod(m, base, mid, 0.147, 0.088, c.skin);
        rod(m, mid, tip, 0.088, 0.009, c.skin);
        for i in 1..5 {
            let p = base.lerp(mid, i as f32 / 5.) - V::X * 0.077;
            rod(m, p, p + V::new(-0.104, 0.058, 0.), 0.049, 0.005, BONE);
        }
    }
}

pub(in crate::ford::meadow) fn guest(
    m: &mut Mesh,
    position: V,
    facing: V,
    profile: usize,
    seconds: f32,
) {
    let start = m.0.len();
    let phase = seconds * 0.213 + profile as f32 * 0.391;
    let (width, height) = match profile {
        0..=2 => {
            walker(
                m,
                phase,
                profile == 1,
                profile == 2,
                17 + profile as u32,
                2.,
                false,
            );
            (0.308, height_scale(profile == 1))
        }
        3..=7 => {
            regional(m, profile, phase, Motion::default());
            dimensions(profile)
        }
        _ => return,
    };
    let dir = V::new(facing.x, 0., facing.z)
        .try_normalize()
        .unwrap_or(V::Z);
    let side = V::new(-dir.z, 0., dir.x);
    for v in &mut m.0[start..] {
        smooth::turn(v, dir.z, dir.x, 1., height / width);
        let point = position + (dir * v[0] + side * v[2]) * width + V::Y * v[1] * height;
        v[..3].copy_from_slice(&point.to_array());
    }
}

#[cfg(test)]
pub(in crate::ford::meadow) fn calibration(m: &mut Mesh, center: V, seconds: f32) {
    // Broad raised deck, inlaid lane markers and a full-size doorway behind
    // each adult. The crosspieces all share the same clear height.
    block(m, center, 3.84, 0.041, 1.12, LEATHER);
    for i in 0..=8 {
        let at = center + V::X * ((i as f32 - 4.) * 0.46);
        let post = at + V::new(0., 0.041, -0.381);
        block(m, post, 0.05, 0.766, 0.053, WOOD);
        for tick in 1..=7 {
            block(
                m,
                post + V::new(0., tick as f32 * 0.1, 0.028),
                0.043,
                0.011,
                0.013,
                BRASS,
            );
        }
        if i < 8 {
            let lane = at + V::new(0.23, 0.041, 0.);
            block(m, lane, 0.451, 0.009, 1.033, [0.386, 0.192, 0.064]);
            block(
                m,
                lane + V::new(0., 0.009, 0.409),
                0.282,
                0.006,
                0.055,
                DYES[i % 6],
            );
            guest(m, lane + V::new(0., 0.009, 0.052), V::Z, i, seconds);
        }
    }
    block(
        m,
        center + V::new(0., 0.781, -0.381),
        3.81,
        0.069,
        0.084,
        WOOD,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_guest_stays_inside_an_adult_doorway() {
        for (i, name) in CALIBRATION_NAMES.iter().enumerate() {
            for tick in 0..12 {
                let mut m = Mesh::default();
                guest(&mut m, V::ZERO, V::Z, i, tick as f32 / 3.);
                assert!(
                    m.0.len() > 3000 && m.0.len() < 12000 && m.0.len().is_multiple_of(3),
                    "{name} {}",
                    m.0.len()
                );
                assert!(
                    m.0.iter().all(|v| v.iter().all(|f| f.is_finite())
                        && v[0].abs() < 0.188
                        && v[1] < 0.735
                        && v[1] > -0.01
                        && v[2].abs() < 0.29),
                    "{name}"
                );
                assert!(m.0.iter().any(|v| v[1].abs() < 0.003));
                let height = m.0.iter().map(|v| v[1]).fold(0., f32::max);
                let (low, high) = [
                    (0.53, 0.63),
                    (0.39, 0.49),
                    (0.53, 0.63),
                    (0.34, 0.39),
                    (0.34, 0.39),
                    (0.63, 0.69),
                    (0.63, 0.69),
                    (0.33, 0.385),
                ][i];
                assert!((low..high).contains(&height), "{name} {height}");
            }
        }
    }
    #[test]
    fn region_specific_costumes_and_calibration_stage() {
        let mut stage = Mesh::default();
        calibration(&mut stage, V::ZERO, 0.);
        assert!(stage
            .0
            .iter()
            .all(|v| v[0].abs() < 1.93 && v[1] < 0.86 && v[2].abs() < 0.57));
        for i in 3..8 {
            let (c, _, _) = attire(i);
            let mut m = Mesh::default();
            guest(&mut m, V::ZERO, V::X, i, 0.);
            for color in [c.skin, c.cloth, LEATHER, BRASS] {
                assert!(m.0.iter().any(|v| v[3..6] == color), "{i} {color:?}");
            }
        }
    }
}

#[test]
fn regional_residents_walk_and_scale_at_every_detail() {
    for profile_id in 3..8 {
        let ancestry = 1u8 << profile_id;
        assert_eq!(profile(ancestry), Some(profile_id));
        let (w, h) = interior::body_scale(ancestry, 56, 1.);
        let (base_w, base_h) = dimensions(profile_id);
        assert_eq!(w, base_w);
        assert!((h - base_h).abs() < 0.02);
        assert_eq!(interior::body_scale(ancestry, 56, 0.5), (w * 0.5, h * 0.5));
        for range in [1., 14., 28.] {
            let mut before = Mesh::default();
            resident(&mut before, 0., ancestry, 56, range, true, None);
            let mut after = Mesh::default();
            resident(&mut after, 0.25, ancestry, 56, range, true, None);
            assert!(!before.0.is_empty() && before.0 != after.0);
            let head = after.0.iter().map(|v| v[1] * h).fold(0., f32::max);
            assert!(eyes(ancestry) * h < head && head < 0.745);
            assert!(after
                .0
                .iter()
                .all(|v| v.iter().all(|n| n.is_finite()) && v[1] > -0.02));
            if range > 26. {
                assert!(after.0.len() < 200);
            }
        }
    }
}
