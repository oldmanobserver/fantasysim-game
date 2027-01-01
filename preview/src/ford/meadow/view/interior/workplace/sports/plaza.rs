//! Admission court in front of the playing surface. All dimensions are
//! physical spectator scale. Positive Z faces the road.
use super::*;
use crate::actors::rod;

pub(super) fn steed(m: &mut Mesh, p: V) {
    let bay = [0.43, 0.154, 0.055];
    let mane = [0.078, 0.037, 0.019];
    let quarters = p + V::new(-0.174, 0.345, 0.);
    let chest = p + V::new(0.143, 0.356, 0.);
    let poll = p + V::new(0.236, 0.565, 0.);
    let muzzle = p + V::new(0.365, 0.486, 0.);
    rod(m, quarters, chest, 0.105, 0.115, bay);
    rod(m, quarters - V::X * 0.052, quarters, 0.073, 0.106, bay);
    rod(m, chest, poll, 0.106, 0.057, bay);
    rod(
        m,
        chest + V::Y * 0.029,
        poll - V::X * 0.041,
        0.093,
        0.039,
        mane,
    );
    rod(m, poll, muzzle, 0.069, 0.039, bay);
    rod(m, muzzle, muzzle + V::X * 0.039, 0.041, 0.035, mane);
    rod(
        m,
        quarters - V::X * 0.046,
        p + V::new(-0.303, 0.149, 0.),
        0.029,
        0.044,
        mane,
    );
    for side in [-1., 1.] {
        let ear = poll + V::Z * (side * 0.036);
        rod(
            m,
            ear,
            ear + V::new(-0.022, 0.112, side * 0.018),
            0.026,
            0.003,
            bay,
        );
        block(
            m,
            ear + V::new(0.049, 0.002, side * 0.021),
            0.018,
            0.015,
            0.011,
            INK,
        );
        let bit = muzzle + V::Z * (side * 0.039);
        rod(m, ear + V::Z * (side * 0.027), bit, 0.009, 0.009, INK);
        rod(m, bit, chest + V::Z * (side * 0.101), 0.006, 0.006, INK);
        for (hip, offset) in [(quarters, -0.043), (chest, 0.025)] {
            let knee = hip + V::new(offset, -0.168, side * 0.063);
            let foot = V::new(hip.x + side * 0.024, p.y + 0.031, knee.z);
            rod(m, hip + V::Z * (side * 0.058), knee, 0.048, 0.022, bay);
            rod(m, knee, foot, 0.022, 0.017, IVORY);
            block(m, foot - V::Y * 0.031, 0.049, 0.039, 0.041, mane);
        }
    }
    block(m, p + V::Y * 0.411, 0.138, 0.059, 0.209, JADE);
    block(m, p + V::Y * 0.463, 0.124, 0.012, 0.173, mane);
}

pub(super) fn carriage(m: &mut Mesh, r: f32) {
    let p = V::new(0.663, 0.096, r - 0.346);
    block(m, p + V::new(0.404, -0.016, 0.), 1.419, 0.016, 0.566, ROCK);
    figures::cart(m, p, V::X, 0., false, true);
    for x in [-0.181, 0.181] {
        for z in [-0.143, 0.143] {
            block(m, p + V::new(x, 0.27, z), 0.024, 0.248, 0.024, OAK);
        }
    }
    block(m, p + V::Y * 0.505, 0.452, 0.045, 0.378, BRICK);
    block(m, p + V::Y * 0.55, 0.421, 0.039, 0.254, COPPER);
    let hitch = p + V::X * 1.069;
    for z in [-0.21, 0.21] {
        block(m, hitch + V::Z * z, 0.043, 0.391, 0.043, WOOD);
    }
    block(m, hitch + V::Y * 0.372, 0.054, 0.049, 0.467, OAK);
    steed(m, p + V::X * 0.626);
    rod(
        m,
        hitch + V::Y * 0.397,
        hitch + V::new(-0.064, 0.49, 0.),
        0.008,
        0.008,
        INK,
    );
    if r > 2. {
        let post = hitch + V::X * 0.88;
        block(m, post, 0.051, 0.39, 0.052, WOOD);
        block(
            m,
            hitch + V::new(0.441, 0.324, 0.),
            0.883,
            0.059,
            0.055,
            OAK,
        );
        pot(m, hitch + V::new(0.359, 0., 0.115), OAK, WATER);
    }
}

fn concessions(m: &mut Mesh, r: f32, c: Color, staffed: bool) {
    let p = V::new(-1.036, 0.08, r - 0.35);
    let counter = p - V::Z * 0.148;
    block(m, counter, 1.14, 0.25, 0.203, WOOD);
    block(m, counter + V::Y * 0.25, 1.19, 0.035, 0.232, OAK);
    for i in -3..=3 {
        let tint = if i % 2 == 0 { IVORY } else { c };
        let edge = p + V::X * (i as f32 * 0.182);
        block(m, edge + V::new(0., 0.876, 0.12), 0.182, 0.044, 0.332, tint);
        block(
            m,
            edge + V::new(0., 0.826, -0.184),
            0.182,
            0.053,
            0.286,
            tint,
        );
        block(
            m,
            edge + V::new(0., 0.728, -0.31),
            0.182,
            0.106,
            0.035,
            tint,
        );
        block(
            m,
            edge + V::new(0., 0.052, -0.254),
            0.145,
            0.155,
            0.021,
            tint,
        );
    }
    for x in [-0.548, 0.548] {
        block(m, p + V::new(x, 0., 0.135), 0.04, 0.886, 0.04, WOOD);
        block(m, p + V::new(x, 0.783, -0.02), 0.056, 0.047, 0.531, OAK);
    }
    if staffed {
        let top = counter + V::Y * 0.285;
        pot(m, top - V::X * 0.356, COPPER, [0.73, 0.329, 0.057]);
        for i in 0..3 {
            m.ring(
                (top + V::X * (i as f32 * 0.086 - 0.097)).to_array(),
                0.029,
                0.039,
                0.082,
                8,
                IVORY,
            );
            m.ring(
                (top + V::X * (i as f32 * 0.093 + 0.224)).to_array(),
                0.058,
                0.027,
                0.062,
                7,
                PLASTER,
            );
        }
    } else {
        block(m, p + V::new(0., 0.26, 0.029), 1.06, 0.55, 0.044, WOOD);
    }
}

// Raised gangways run outside the playing surface and through the ends
// of the rows. The balcony has its own flight beside the lower stairs.
fn steps(m: &mut Mesh, from: V, to: V, width: f32) {
    let count = ((to.y - from.y) / 0.098).ceil().max(1.) as u32;
    let run = (to.z - from.z).abs() / count as f32;
    for i in 0..count {
        let at = from.lerp(to, (i as f32 + 0.5) / count as f32);
        block(
            m,
            at - V::Y * 0.077,
            width,
            0.078,
            run + 0.004,
            if i % 2 == 0 { OAK } else { WOOD },
        );
    }
    let hand = V::X * from.x.signum() * width * 0.49;
    for q in [from, to] {
        block(
            m,
            V::new(q.x, 0.08, q.z) + hand,
            0.026,
            q.y + 0.195,
            0.026,
            WOOD,
        );
    }
    rod(
        m,
        from + hand + V::Y * 0.196,
        to + hand + V::Y * 0.196,
        0.017,
        0.017,
        BRASS,
    );
}

pub(super) fn draw(m: &mut Mesh, k: Kind, expanded: bool, staffed: bool) {
    let r = k.size() as f32;
    let color = match k {
        Arena => BRICK,
        Archery => [0.364, 0.112, 0.6],
        RaceTrack => COPPER,
        RuneField => JADE,
        _ => SLATE,
    };
    for i in 0..(k.size() as i32 * 6) {
        block(
            m,
            V::new((i as f32 + 0.5) / 3. - r, 0.08, r - 0.84),
            0.324,
            0.017,
            0.315,
            if i % 2 == 0 {
                ROCK
            } else {
                [0.462, 0.405, 0.307]
            },
        );
    }
    for x in [-0.323, 0.323] {
        let post = V::new(x, 0.08, r - 0.265);
        block(m, post, 0.064, 1.04, 0.067, OAK);
        block(m, post, 0.112, 0.193, 0.111, ROCK);
        m.ring((post + V::Y * 1.04).to_array(), 0.091, 0., 0.168, 6, BRASS);
    }
    block(m, V::new(0., 0.953, r - 0.265), 0.768, 0.144, 0.105, color);
    for i in -1..=1 {
        m.ring(
            [i as f32 * 0.151, 1.095, r - 0.265],
            0.056,
            0.032,
            0.046,
            6,
            BRASS,
        );
    }
    block(m, V::new(0., 0.08, r - 0.345), 0.518, 0.012, 0.655, color);
    concessions(m, r, color, staffed);
    carriage(m, r);
    for sign in [-1., 1.] {
        if k == Archery {
            steps(
                m,
                V::new(sign * 1.32, 0.1, 1.19),
                V::new(sign * 1.32, 0.34, 0.803),
                0.299,
            );
            if expanded {
                steps(
                    m,
                    V::new(sign * 1.864, 0.104, 1.16),
                    V::new(sign * 1.864, 1.57, -1.559),
                    0.218,
                );
                block(
                    m,
                    V::new(sign * 1.784, 1.503, -1.559),
                    0.302,
                    0.067,
                    0.19,
                    OAK,
                );
            }
            continue;
        }
        if k == Arena {
            steps(
                m,
                V::new(sign * 2.56, 0.1, 1.791),
                V::new(sign * 2.56, 1.135, -0.54),
                0.251,
            );
        }
        for z in [-1., 1.] {
            if k != Arena {
                steps(
                    m,
                    V::new(sign * 2.485, 0.103, -0.54),
                    V::new(sign * 2.485, 0.34, -0.54 + 1.47 * z),
                    0.237,
                );
                let rows = if k == RaceTrack { 3 } else { 2 };
                for row in 0..rows {
                    let y = 0.34 + row as f32 * 0.22;
                    let d = 0.78 * (2.74 - (rows - row - 1) as f32 * 0.32);
                    block(
                        m,
                        V::new(sign * 2.404, y - 0.073, -0.54 + z * d),
                        0.269,
                        0.073,
                        0.254,
                        OAK,
                    );
                }
            }
            if expanded {
                let y = Gallery::new(k).height;
                let x = sign * 2.727;
                steps(
                    m,
                    V::new(x, 0.105, -0.54),
                    V::new(x, y, -0.54 + z * 2.008),
                    0.227,
                );
                block(
                    m,
                    V::new(sign * 2.504, y - 0.068, -0.54 + z * 2.177),
                    0.498,
                    0.068,
                    0.32,
                    WOOD,
                );
            }
        }
    }
}
