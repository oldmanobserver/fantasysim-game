//! Skyball's public approach runs north between the stalls. Each team has
//! its own unobstructed route between the road and the pitch.
use super::*;

const SCARLET: Color = [0.91, 0.035, 0.11];
const AZURE: Color = [0.025, 0.28, 0.84];
const PAVING: Color = [0.48, 0.402, 0.319];
const HALL: f32 = 7.7;
const LOCKERS: [f32; 7] = [-1.71, -1.22, -0.73, 0.56, 0.97, 1.38, 1.79];

pub(super) fn draw(m: &mut Mesh) {
    // A continuous paved crosswalk behind the stands. All colored edging
    // is flush with the floor, even where players cross the public paths.
    rect(m, V::new(0., 0.082, 7.88), 19.84, 4.10, PAVING);
    rect(m, V::new(0., 0.086, 7.525), 11.06, 0.674, ROCK);
    for i in 0..10 {
        let z = 6.025 + i as f32 * 0.412;
        rect(
            m,
            V::new(0., 0.087, z),
            1.521,
            0.405,
            if i % 2 == 0 {
                ROCK
            } else {
                [0.61, 0.54, 0.431]
            },
        );
    }
    for (sign, team) in [(-1., SCARLET), (1., AZURE)] {
        let x = sign * HALL;
        rect(m, V::new(sign * 0.724, 0.089, 7.88), 0.047, 4.08, team);
        rect(m, V::new(sign * 5.19, 0.085, 7.88), 0.56, 4.08, ROCK);
        locker_room(m, x, team);
        stall(
            m,
            sign * 1.943,
            team,
            if sign < 0. { Goods::Bread } else { Goods::Mugs },
        );
        stall(
            m,
            sign * 3.976,
            team,
            if sign < 0. {
                Goods::Colors
            } else {
                Goods::Stew
            },
        );
        yard(m, sign, team);
    }
}

// Hanging shirts have two short sleeves, cuffs, a collar and a stitched
// individual number in seven segments. The open cubbies also hold boots.
fn shirt(m: &mut Mesh, p: V, team: Color, index: usize) {
    block(m, p, 0.192, 0.261, 0.034, team);
    block(m, p + V::new(0., 0.229, 0.006), 0.084, 0.035, 0.039, IVORY);
    for side in [-1., 1.] {
        block(
            m,
            p + V::new(side * 0.128, 0.133, 0.),
            0.074,
            0.107,
            0.032,
            team,
        );
        block(
            m,
            p + V::new(side * 0.128, 0.136, 0.001),
            0.074,
            0.02,
            0.036,
            IVORY,
        );
    }
    let mask = [0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07][index];
    for (bit, (x, y)) in [(0, 2), (1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1), (0, 0)]
        .into_iter()
        .enumerate()
    {
        if mask & (1 << bit) != 0 {
            let center = p + V::new(x as f32 * 0.027, 0.108 + y as f32 * 0.029, 0.019);
            let (w, h) = if x == 0 {
                (0.063, 0.013)
            } else {
                (0.014, 0.059)
            };
            block(m, center, w, h, 0.005, IVORY);
        }
    }
}

pub(super) fn locker(m: &mut Mesh, slot: usize) {
    let n = slot / 2;
    let Some(&dx) = LOCKERS.get(n) else { return };
    let (x, team) = if slot.is_multiple_of(2) {
        (-HALL, SCARLET)
    } else {
        (HALL, AZURE)
    };
    let q = V::new(x + dx, 0.122, 6.178);
    for s in [-1., 1.] {
        let boot = q + V::new(s * 0.063, 0.091, 0.168);
        block(m, boot, 0.074, 0.084, 0.123, COPPER);
        block(m, boot + V::Y * 0.084, 0.077, 0.029, 0.085, team);
    }
    shirt(m, q + V::new(0., 0.344, 0.163), team, n);
}
fn locker_room(m: &mut Mesh, x: f32, team: Color) {
    let center = V::new(x, 0.091, 7.84);
    let at = |dx, z| V::new(x + dx, 0.122, z);
    block(m, center, 4.28, 0.028, 3.808, WOOD);
    for i in 0..19 {
        let wood = if i % 3 == 0 {
            OAK
        } else {
            [0.535, 0.303, 0.136]
        };
        rect(
            m,
            at(0., 6.04 + i as f32 * 0.2) - V::Y * 0.002,
            4.245,
            0.197,
            wood,
        );
    }
    rect(m, at(0., 7.84), 0.623, 3.793, team);
    for sign in [-1., 1.] {
        rect(
            m,
            at(sign * 0.277, 7.84) + V::Y * 0.001,
            0.019,
            3.785,
            BRASS,
        );
        let side = at(sign * 2.098, 7.84);
        block(m, side, 0.077, 0.452, 3.785, PLASTER);
        block(m, side + V::Y * 0.452, 0.083, 0.052, 3.785, OAK);
        for (z, h) in [(5.993, 0.906), (9.698, 0.174)] {
            let wall = at(sign * 1.255, z);
            block(m, wall, 1.667, h, 0.083, PLASTER);
            block(m, wall + V::Y * (h - 0.089), 1.671, 0.071, 0.092, team);
            block(m, wall + V::Y * h, 1.671, 0.037, 0.101, WOOD);
            for u in [0.414, 2.093] {
                let post = at(sign * u, z);
                block(m, post, 0.091, h + 0.065, 0.094, OAK);
                block(m, post + V::Y * (h + 0.058), 0.099, 0.027, 0.099, BRASS);
            }
        }
        // Long low benches leave room to stand directly before every kit.
        let bench = at(sign * 1.193, 7.099);
        table(m, bench, 1.423, 0.221, 0.163);
        block(m, bench + V::Y * 0.163, 1.434, 0.026, 0.222, team);
        for i in 0..3 {
            let towel = bench
                + V::new(
                    sign * (0.462 + 0.037 * i as f32),
                    0.19 + 0.029 * i as f32,
                    0.,
                );
            block(
                m,
                towel,
                0.207,
                0.028,
                0.154,
                if i == 1 { team } else { IVORY },
            );
        }
    }
    for dx in LOCKERS {
        let q = at(dx, 6.178);
        block(m, q, 0.393, 0.805, 0.244, WOOD);
        block(m, q + V::new(0., 0.088, 0.124), 0.361, 0.643, 0.015, INK);
        for y in [0.062, 0.249, 0.718] {
            block(m, q + V::new(0., y, 0.147), 0.385, 0.029, 0.128, OAK);
        }

        block(m, q + V::new(0., 0.752, 0.124), 0.173, 0.034, 0.019, BRASS);
    }

    // Tactical board and a coach's table, with a rack of practice balls.
    let board = at(-1.246, 8.876);
    for side in [-1., 1.] {
        block(m, board + V::X * (side * 0.456), 0.041, 0.695, 0.062, OAK);
    }
    block(m, board + V::Y * 0.282, 1.047, 0.502, 0.054, WOOD);
    let pitch = board + V::new(0., 0.321, 0.027);
    block(m, pitch, 0.968, 0.423, 0.008, [0.021, 0.121, 0.102]);
    block(m, pitch + V::Z * 0.009, 0.012, 0.421, 0.004, IVORY);
    for side in [-1., 1.] {
        for i in 0..7 {
            let q = pitch
                + V::new(
                    side * (0.389 - 0.109 * (i / 2) as f32),
                    0.045 + 0.31 * ((i * 3) % 7) as f32 / 6.,
                    0.014,
                );
            block(
                m,
                q,
                0.044,
                0.041,
                0.013,
                if side < 0. { IVORY } else { BRICK },
            );
        }
    }
    let desk = at(-1.25, 9.284);
    table(m, desk, 1.007, 0.389, 0.287);
    book(m, desk + V::Y * 0.287);
    for j in 0..3 {
        let ball = desk + V::new(0.179 + j as f32 * 0.127, 0.287, 0.);
        m.ring(ball.to_array(), 0.025, 0.061, 0.053, 8, COPPER);
        m.ring(
            (ball + V::Y * 0.053).to_array(),
            0.061,
            0.018,
            0.057,
            8,
            IVORY,
        );
    }
    // Tiled wash area with tubs, water cask and a linen rack.
    rect(m, at(1.23, 8.763), 1.567, 1.553, [0.37, 0.495, 0.495]);
    for side in [-1., 1.] {
        let tub = at(1.246 + side * 0.351, 9.164);
        m.ring(tub.to_array(), 0.254, 0.301, 0.242, 12, OAK);
        m.ring(
            (tub + V::Y * 0.242).to_array(),
            0.306,
            0.306,
            0.035,
            12,
            BRASS,
        );
        m.ring(
            (tub + V::Y * 0.277).to_array(),
            0.277,
            0.277,
            0.004,
            12,
            WATER,
        );
    }
    barrel(m, at(1.831, 8.216), OAK);
    let linen = at(0.878, 8.192);
    table(m, linen, 0.633, 0.273, 0.292);
    for j in 0..4 {
        block(
            m,
            linen + V::new(-0.149, 0.292 + j as f32 * 0.039, 0.),
            0.24,
            0.037,
            0.198,
            if j % 2 == 0 { IVORY } else { team },
        );
    }
    bottle(m, linen + V::new(0.148, 0.292, 0.), JADE);
}

#[derive(Clone, Copy)]
enum Goods {
    Bread,
    Mugs,
    Colors,
    Stew,
}

fn stall(m: &mut Mesh, x: f32, team: Color, goods: Goods) {
    let p = V::new(x, 0.087, 6.398);
    let color = match goods {
        Goods::Bread => [0.813, 0.451, 0.068],
        Goods::Stew => JADE,
        _ => team,
    };
    block(m, p, 1.798, 0.027, 1.022, WOOD);
    block(
        m,
        p + V::new(0., 0.027, -0.462),
        1.778,
        0.687,
        0.069,
        PLASTER,
    );
    for side in [-1., 1.] {
        for z in [-0.458, 0.446] {
            block(
                m,
                p + V::new(side * 0.846, 0.027, z),
                0.065,
                0.878,
                0.065,
                WOOD,
            );
        }
    }
    let counter = p + V::new(0., 0.027, 0.426);
    block(m, counter, 1.636, 0.243, 0.208, WOOD);
    block(m, counter + V::Y * 0.243, 1.724, 0.041, 0.285, OAK);
    for i in -4..=4 {
        let cloth = if i % 2 == 0 { color } else { IVORY };
        let end = p + V::X * (i as f32 * 0.208);
        block(
            m,
            end + V::new(0., 0.887, -0.268),
            0.207,
            0.054,
            0.545,
            cloth,
        );
        block(
            m,
            end + V::new(0., 0.835, 0.295),
            0.207,
            0.055,
            0.591,
            cloth,
        );
        block(
            m,
            end + V::new(0., 0.717, 0.578),
            0.207,
            0.123,
            0.024,
            cloth,
        );
        block(
            m,
            end + V::new(0., 0.059, 0.538),
            0.163,
            0.105,
            0.026,
            cloth,
        );
    }
}
pub(super) fn market(m: &mut Mesh, open: bool) {
    for (sign, team) in [(-1., SCARLET), (1., AZURE)] {
        stock(
            m,
            sign * 1.943,
            team,
            if sign < 0. { Goods::Bread } else { Goods::Mugs },
            open,
        );
        stock(
            m,
            sign * 3.976,
            team,
            if sign < 0. {
                Goods::Colors
            } else {
                Goods::Stew
            },
            open,
        );
    }
}
fn stock(m: &mut Mesh, x: f32, team: Color, goods: Goods, open: bool) {
    let p = V::new(x, 0.087, 6.398);
    let counter = p + V::new(0., 0.027, 0.426);
    if !open {
        block(m, p + V::new(0., 0.309, 0.319), 1.632, 0.526, 0.049, WOOD);
        block(m, p + V::new(0., 0.529, 0.35), 1.61, 0.054, 0.028, BRASS);
        return;
    }
    let top = counter + V::Y * 0.284;
    match goods {
        Goods::Bread => {
            for j in -3..=3 {
                let loaf = top + V::X * (j as f32 * 0.208);
                m.ring(loaf.to_array(), 0.094, 0.077, 0.062, 8, COPPER);
                m.ring(
                    (loaf + V::Y * 0.062).to_array(),
                    0.077,
                    0.037,
                    0.042,
                    8,
                    PLASTER,
                );
            }
            oven(m, p + V::new(-0.537, 0.027, -0.189), true);
        }
        Goods::Mugs => {
            for j in -4..=4 {
                m.ring(
                    (top + V::X * (j as f32 * 0.165)).to_array(),
                    0.045,
                    0.059,
                    0.094,
                    8,
                    IVORY,
                );
            }
            for j in -1..=1 {
                barrel(m, p + V::new(j as f32 * 0.466, 0.027, -0.238), OAK);
            }
        }
        Goods::Colors => {
            for i in 0..7 {
                let q = top + V::X * ((i as f32 - 3.) * 0.216);
                for j in 0..3 {
                    block(
                        m,
                        q + V::Y * (j as f32 * 0.032),
                        0.181,
                        0.031,
                        0.158,
                        if j == 1 { IVORY } else { team },
                    );
                }
            }
        }
        Goods::Stew => {
            for j in -2..=2 {
                pot(
                    m,
                    top + V::X * (j as f32 * 0.306),
                    COPPER,
                    if j % 2 == 0 { JADE } else { BRICK },
                );
            }
        }
    }
}

fn yard(m: &mut Mesh, sign: f32, team: Color) {
    for z in [8.438, 9.397] {
        let bay = V::new(sign * 3.714, 0.087, z);
        rect(m, bay, 2.071, 0.844, ROCK);
        for side in [-1., 1.] {
            rect(
                m,
                bay + V::new(0., 0.001, side * 0.397),
                2.033,
                0.028,
                IVORY,
            );
        }
    }
    for x in [1.151, 2.25] {
        for z in [8.071, 9.757] {
            let post = V::new(sign * x, 0.085, z);
            block(m, post, 0.055, 0.431, 0.058, WOOD);
            m.ring(
                (post + V::Y * 0.431).to_array(),
                0.063,
                0.021,
                0.083,
                6,
                BRASS,
            );
        }
        block(m, V::new(sign * x, 0.443, 8.914), 0.054, 0.065, 1.699, OAK);
        block(m, V::new(sign * x, 0.26, 8.914), 0.046, 0.048, 1.693, team);
    }
    pot(m, V::new(sign * 1.709, 0.087, 8.92), OAK, WATER);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_and_closed_forecourts_keep_the_public_and_team_routes_clear() {
        let mut counts = vec![];
        for open in [false, true] {
            let mut m = Mesh::default();
            draw(&mut m);
            market(&mut m, open);
            assert!(!m.0.is_empty() && m.0.len().is_multiple_of(3));
            for v in &m.0 {
                let [x, y, z, _, _, _] = *v;
                assert!(
                    v.iter().all(|v| v.is_finite())
                        && x.abs() <= 9.96
                        && (5.8..=9.96).contains(&z)
                        && y >= 0.079,
                    "{v:?}"
                );
                if y > 0.13 {
                    assert!(x.abs() >= 0.75 && (x.abs() - HALL).abs() >= 0.32, "{v:?}");
                }
            }
            counts.push(m.0.len());
        }
        assert!(counts[1] > counts[0]);
    }
}
