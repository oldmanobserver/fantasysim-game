//! Site programs occupy two wings. The left wing faces the public and
//! the right supports the work. Keep object dimensions independent of
//! the footprint so a grand building doesn't have giant furniture.
use super::*;
use services::Wing;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum Station {
    Desk,
    Ledger,
    Strongbox,
    Scale,
    Press,
    Chart,
    Tools,
    Anvil,
    Hearth,
    Rune,
    Crystal,
    Stacks,
    Lectern,
    Pew,
    Candle,
    Memorial,
    Bed,
    Exam,
    Herbs,
    Well,
    Tree,
    Water,
    Arms,
    Rations,
    Grain,
    Bowl,
    Places,
    Wardrobe,
    Rock,
    Samples,
}
use Station::*;

pub(super) fn wings(k: Kind) -> [[Station; 4]; 2] {
    use Kind::*;
    match k {
        TownHall => [[Desk, Ledger, Pew, Pew], [Chart, Stacks, Desk, Desk]],
        Bank => [
            [Scale, Ledger, Desk, Pew],
            [Strongbox, Strongbox, Ledger, Desk],
        ],
        Granary => [
            [Scale, Ledger, Grain, Rations],
            [Grain, Grain, Grain, Grain],
        ],
        Hospital => [[Exam, Herbs, Pew, Desk], [Bed, Bed, Bed, Bed]],
        University => [
            [Lectern, Chart, Desk, Desk],
            [Stacks, Samples, Desk, Ledger],
        ],
        Guild => [[Chart, Ledger, Pew, Desk], [Tools, Anvil, Samples, Desk]],
        Temple => [
            [Candle, Lectern, Pew, Pew],
            [Memorial, Stacks, Desk, Rations],
        ],
        Library => [[Stacks, Stacks, Desk, Ledger], [Stacks, Stacks, Desk, Desk]],
        Academy => [
            [Crystal, Lectern, Desk, Desk],
            [Rune, Stacks, Samples, Crystal],
        ],
        Forge => [[Anvil, Tools, Pew, Ledger], [Hearth, Water, Anvil, Tools]],
        Grove => [[Tree, Well, Herbs, Pew], [Herbs, Exam, Tree, Water]],
        Watch => [[Chart, Arms, Desk, Pew], [Arms, Wardrobe, Tools, Ledger]],
        Fire => [[Chart, Water, Desk, Tools], [Water, Tools, Water, Wardrobe]],
        Kitchen => [
            [Bowl, Rations, Places, Places],
            [Hearth, Grain, Water, Bowl],
        ],
        Shelter => [[Wardrobe, Water, Pew, Desk], [Bed, Bed, Bed, Bed]],
        Exchange => [
            [Scale, Samples, Desk, Ledger],
            [Stacks, Strongbox, Scale, Ledger],
        ],
        Mint => [
            [Scale, Press, Ledger, Samples],
            [Hearth, Strongbox, Press, Tools],
        ],
        Engineering => [[Chart, Tools, Desk, Desk], [Press, Anvil, Tools, Samples]],
        Merchants => [[Ledger, Chart, Pew, Pew], [Stacks, Stacks, Ledger, Ledger]],
        Cathedral => [[Candle, Candle, Pew, Pew], [Memorial, Lectern, Pew, Pew]],
        GreatForge => [[Anvil, Anvil, Tools, Water], [Hearth, Hearth, Anvil, Anvil]],
        Runes => [[Rune, Stacks, Desk, Tools], [Crystal, Anvil, Rune, Water]],
        Vault => [
            [Scale, Ledger, Arms, Desk],
            [Strongbox, Strongbox, Strongbox, Strongbox],
        ],
        Masons => [[Chart, Rock, Tools, Desk], [Rock, Press, Rock, Tools]],
        Ancestors => [
            [Memorial, Memorial, Pew, Pew],
            [Candle, Stacks, Ledger, Pew],
        ],
        SacredGrove => [[Tree, Tree, Well, Pew], [Herbs, Candle, Tree, Exam]],
        Moonwell => [[Well, Crystal, Pew, Ledger], [Well, Stacks, Crystal, Desk]],
        Archive => [
            [Stacks, Memorial, Desk, Ledger],
            [Stacks, Stacks, Ledger, Ledger],
        ],
        Druids => [[Tree, Lectern, Herbs, Pew], [Well, Herbs, Bowl, Exam]],
        LifeTree => [[Tree, Memorial, Tree, Pew], [Well, Tree, Herbs, Tree]],
        Stadium | Arena | Archery | RuneField | RaceTrack | Pavilion => {
            unreachable!("Open grounds have no cutaway")
        }
    }
}

pub(super) fn service(m: &mut Mesh, room: Room, k: Kind, staffed: bool, cloth: Color, seed: u32) {
    let stations = wings(k)[usize::from(room.origin.x > 0.)];
    let sx = room.scale.x;
    let sz = room.scale.z;
    let rows = if sz > 2.5 { 2 } else { 1 };
    for (i, (station, p)) in stations
        .iter()
        .zip([LEFT, RIGHT, NEAR, COUNTER])
        .enumerate()
    {
        // Use the extra depth of the larger halls for a second bank of stations.
        for row in 0..rows {
            let start = m.0.len();
            let at = V::new(
                p.x * sx,
                0.,
                p.z * sz
                    + if rows == 1 {
                        0.
                    } else {
                        (row as f32 - 0.5) * 0.766
                    },
            );
            station.draw(m, at, cloth, staffed, seed + i as u32);
            for v in &mut m.0[start..] {
                for (axis, scale) in room.scale.to_array().into_iter().enumerate() {
                    v[axis] /= scale;
                }
            }
        }
    }
}
pub(super) fn clinic(m: &mut Mesh, wing: Option<Wing>, cloth: Color) {
    bed(m, V::new(-0.445, 0., 0.), JADE);
    match wing {
        Some(Wing::Ward) => bed(m, V::new(0.445, 0., 0.), cloth),
        Some(Wing::Trauma) => {
            Exam.draw(m, RIGHT, BRICK, true, 0);
            Water.draw(m, COUNTER, BRICK, true, 0);
        }
        None => {
            Herbs.draw(m, RIGHT, cloth, true, 0);
            seat(m, COUNTER, cloth);
        }
    }
    block(m, V::new(0., 0., -0.494), 0.314, 0.426, 0.068, JADE);
    for (w, h) in [(0.232, 0.047), (0.047, 0.232)] {
        block(m, V::new(0., 0.269 - h * 0.5, -0.455), w, h, 0.014, IVORY);
    }
}
pub(super) fn school(m: &mut Mesh, extension: bool, cloth: Color) {
    block(m, V::new(0., 0., -0.487), 0.396, 0.601, 0.051, WOOD);
    block(m, V::new(0., 0.316, -0.455), 0.354, 0.258, 0.021, SLATE);
    for i in 0..5 {
        block(
            m,
            V::new((i as f32 - 2.) * 0.057, 0.349, -0.442),
            0.029,
            0.058 + i as f32 * 0.028,
            0.009,
            IVORY,
        );
    }
    for p in [LEFT, RIGHT, NEAR, COUNTER] {
        if extension {
            for x in [-0.102, 0.102] {
                let q = p + V::X * x;
                table(m, q - V::Z * 0.096, 0.198, 0.211, 0.231);
                book(m, q + V::new(0., 0.231, -0.096));
                seat(m, q + V::Z * 0.136, cloth);
            }
        } else {
            desk(m, p, cloth);
        }
    }
}

impl Station {
    pub(super) fn draw(self, m: &mut Mesh, p: V, c: Color, staffed: bool, seed: u32) {
        match self {
            Bed => bed(m, p, c),
            Desk => desk(m, p, c),
            Pew => {
                table(m, p, 0.38, 0.165, 0.148);
                block(m, p + V::new(0., 0.148, 0.07), 0.38, 0.151, 0.034, WOOD);
                block(m, p + V::Y * 0.148, 0.38, 0.014, 0.104, c);
            }
            Hearth => oven(m, p, staffed),
            Anvil => anvil(m, p),
            Grain => barrel(m, p, OAK),
            Water => pot(m, p, COPPER, WATER),
            Tree => {
                m.ring(p.to_array(), 0.104, 0.132, 0.16, 9, COPPER);
                m.ring((p + V::Y * 0.16).to_array(), 0.053, 0.038, 0.251, 7, WOOD);
                for i in 0..3 {
                    m.ring(
                        (p + V::Y * (0.32 + i as f32 * 0.105)).to_array(),
                        0.187 - i as f32 * 0.034,
                        0.012,
                        0.197,
                        8,
                        [JADE, [0.22, 0.51, 0.16], JADE][i],
                    );
                }
            }
            Well => {
                m.ring(p.to_array(), 0.189, 0.197, 0.175, 12, ROCK);
                m.ring(
                    (p + V::Y * 0.175).to_array(),
                    0.178,
                    0.178,
                    0.006,
                    12,
                    WATER,
                );
                for i in -1..=1 {
                    gem(
                        m,
                        p + V::new(i as f32 * 0.103, 0.181, 0.),
                        [0.37, 0.79, 0.91],
                    );
                }
            }
            Chart => {
                block(m, p, 0.361, 0.57, 0.041, WOOD);
                block(m, p + V::new(0., 0.204, 0.024), 0.331, 0.331, 0.015, LINEN);
                for i in -2..=2 {
                    block(
                        m,
                        p + V::new(i as f32 * 0.051, 0.249, 0.034),
                        0.031,
                        0.032 * (i + 4) as f32,
                        0.014,
                        if i < 0 { JADE } else { BRICK },
                    );
                }
            }
            Stacks => {
                for i in 0..3 {
                    let q = p + V::Y * (0.154 * i as f32);
                    block(m, q, 0.389, 0.027, 0.168, OAK);
                    for j in -2..=2 {
                        let col = [BRICK, SLATE, LINEN, JADE, BRASS]
                            [(hash(seed + i * 5 + (j + 2) as u32) % 5) as usize];
                        block(
                            m,
                            q + V::new(j as f32 * 0.071, 0.027, 0.),
                            0.059,
                            0.127,
                            0.139,
                            col,
                        );
                    }
                }
            }
            Wardrobe | Strongbox => {
                let dye = if self == Strongbox { SLATE } else { WOOD };
                block(m, p, 0.346, 0.425, 0.28, dye);
                for x in [-0.079, 0.079] {
                    block(m, p + V::new(x, 0.04, 0.138), 0.15, 0.34, 0.017, INK);
                    block(m, p + V::new(x, 0.189, 0.153), 0.04, 0.04, 0.034, BRASS);
                }
                if self == Strongbox {
                    for y in [0.024, 0.361] {
                        block(m, p + V::Y * y, 0.36, 0.039, 0.308, BRASS);
                    }
                }
            }
            Arms => {
                block(m, p, 0.38, 0.18, 0.15, WOOD);
                for i in -1..=1 {
                    let q = p + V::X * (i as f32 * 0.114);
                    block(m, q, 0.026, 0.544, 0.023, OAK);
                    m.ring((q + V::Y * 0.544).to_array(), 0.05, 0., 0.132, 5, SLATE);
                }
            }
            Memorial => {
                block(m, p, 0.349, 0.112, 0.256, ROCK);
                block(m, p + V::Y * 0.112, 0.246, 0.412, 0.095, SLATE);
                for y in [0.218, 0.267, 0.316] {
                    block(m, p + V::new(0., y, 0.047), 0.168, 0.013, 0.009, LINEN);
                }
                gem(m, p + V::Y * 0.524, BRASS);
            }
            Places => {
                table(m, p - V::Z * 0.089, 0.382, 0.234, 0.236);
                place(m, p + V::new(0., 0.236, -0.089), BRASS);
                seat(m, p + V::Z * 0.122, c);
            }
            other => {
                let q = bench(m, p);
                match other {
                    Ledger => {
                        book(m, q);
                        bottle(m, q + V::X * 0.131, INK);
                    }
                    Lectern => {
                        block(m, q, 0.221, 0.087, 0.158, OAK);
                        book(m, q + V::Y * 0.087);
                    }
                    Scale => {
                        block(m, q, 0.032, 0.241, 0.032, BRASS);
                        block(m, q + V::Y * 0.214, 0.295, 0.02, 0.021, BRASS);
                        for x in [-0.115, 0.115] {
                            block(m, q + V::new(x, 0.059, 0.), 0.009, 0.162, 0.009, WOOD);
                            m.ring(
                                (q + V::new(x, 0.059, 0.)).to_array(),
                                0.026,
                                0.066,
                                0.041,
                                8,
                                BRASS,
                            );
                        }
                    }
                    Press => {
                        for x in [-0.123, 0.123] {
                            block(m, q + V::X * x, 0.042, 0.29, 0.045, INK);
                        }
                        block(m, q + V::Y * 0.29, 0.322, 0.044, 0.056, WOOD);
                        block(m, q + V::Y * 0.055, 0.055, 0.342, 0.055, INK);
                        block(m, q + V::Y * 0.044, 0.163, 0.034, 0.132, ROCK);
                    }
                    Tools => hammer(m, q, SLATE),
                    Rune => {
                        block(m, q, 0.22, 0.059, 0.22, SLATE);
                        for i in -2..=2 {
                            block(
                                m,
                                q + V::new(
                                    i as f32 * 0.034,
                                    0.059,
                                    if i % 2 == 0 { 0. } else { 0.048 },
                                ),
                                0.029,
                                0.005,
                                0.094,
                                WATER,
                            );
                        }
                    }
                    Crystal | Samples => {
                        for i in -1..=1 {
                            gem(
                                m,
                                q + V::X * (i as f32 * 0.114),
                                if other == Crystal {
                                    WATER
                                } else {
                                    [BRICK, JADE, BRASS][(i + 1) as usize]
                                },
                            );
                        }
                    }
                    Candle => {
                        for i in -1..=1 {
                            let at = q + V::X * (i as f32 * 0.102);
                            m.ring(at.to_array(), 0.032, 0.032, 0.128, 7, IVORY);
                            if staffed {
                                m.ring((at + V::Y * 0.128).to_array(), 0.023, 0., 0.052, 6, GLOW);
                            }
                        }
                    }
                    Exam => {
                        block(m, q, 0.268, 0.033, 0.352, LINEN);
                        block(m, q + V::new(0., 0.033, -0.122), 0.181, 0.044, 0.085, IVORY);
                        block(m, q + V::new(0., 0.033, 0.066), 0.263, 0.008, 0.191, c);
                    }
                    Herbs => {
                        for i in -1..=1 {
                            bottle(
                                m,
                                q + V::X * (i as f32 * 0.111),
                                [JADE, BRICK, WATER][(i + 1) as usize],
                            );
                        }
                    }
                    Rations => produce(m, q, [BRASS, BRICK]),
                    Bowl => pot(m, q, INK, COPPER),
                    Rock => {
                        for i in 0..3 {
                            block(m, q + V::Y * (i as f32 * 0.084), 0.24, 0.081, 0.142, ROCK);
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

#[test]
fn municipal_programs_are_distinct_with_clear_routes() {
    let mut seen = Vec::new();
    for kind in services::ALL.into_iter().chain(services::SIGNATURES) {
        let program = wings(kind);
        assert!(!seen.contains(&program), "{kind:?}");
        seen.push(program);
        for side in [-1., 1.] {
            let r = kind.size() as f32;
            let room = Room::new(V::X * side, V::new(r * 0.574, 1.28, r * 0.974), Commerce, 0);
            for staffed in [false, true] {
                let mut mesh = Mesh::default();
                service(&mut mesh, room, kind, staffed, JADE, 27);
                check_aisle(&mesh);
            }
        }
    }
    assert_eq!(seen.len(), 30);
}
#[test]
fn schools_and_clinics_show_the_actual_upgrade() {
    let mut base = Mesh::default();
    school(&mut base, false, JADE);
    check_aisle(&base);
    let mut expanded = Mesh::default();
    school(&mut expanded, true, JADE);
    check_aisle(&expanded);
    assert_ne!(base.0, expanded.0);
    let mut models = Vec::new();
    for wing in [None, Some(Wing::Ward), Some(Wing::Trauma)] {
        let mut m = Mesh::default();
        clinic(&mut m, wing, JADE);
        check_aisle(&m);
        assert!(!models.contains(&m.0));
        models.push(m.0);
    }
}
