//! A travel chart over the shared simulation. Only the visible strip is generated.
use super::*;
const RIVER: [f32; 3] = [0.035, 0.20, 0.26];
pub(super) fn chart(c: &mut Canvas<Button>, g: &Meadow) {
    let town = &g.city;
    let r = &town.world.neighbors.circuit;
    let sea = &town.world.realms;
    frame(c, [233., 67., 655., 510.]);
    c.button([246., 76., 180., 30.], "Back to towns", RouteDetail, false);
    c.text(515., 84., 1, town.circuit_state(), WHITE);
    c.text(
        250.,
        115.,
        0,
        "Alder Vale 80     /     East gate 0     /     Copperdeep 20",
        WHITE,
    );
    c.rect([242., 145., 637., 143.], [0.09, 0.21, 0.29]);
    c.rect([242., 218., 637., 70.], [0.10, 0.19, 0.095]);
    c.rect([242., 247., 637., 10.], [0.55, 0.34, 0.12]);
    let shift = f32::from(r.longitude() % 4) * 6.;
    for (i, s) in town.region_window().iter().enumerate() {
        let x = 560. + (i as f32 - 12.) * 24. - shift;
        let h = s.height as f32;
        c.rect(
            [x - 12., 214. - h, 24., 5. + h],
            [0.09 + h / 700., 0.24, 0.18],
        );
        if h > 39. {
            c.rect([x - 10., 213. - h, 20., 7.], WHITE);
        }
        if s.town || s.copper || s.haven {
            let color = if s.town {
                GOLD
            } else if s.copper {
                [0.82, 0.26, 0.075]
            } else {
                [0.06, 0.59, 0.57]
            };
            for (dx, height) in [(-11., 18.), (-3., 29.), (5., 12.)] {
                c.rect([x + dx, 241. - height, 7., height], WHITE);
                c.rect([x + dx - 1., 237. - height, 9., 5.], color);
                c.rect([x + dx + 2., 238. - height * 0.5, 3., 4.], BG);
            }
        } else if s.longitude == 0 {
            for dx in [-8., 6.] {
                c.rect([x + dx, 198., 4., 44.], GOLD)
            }
            c.rect([x - 10., 196., 22., 6.], GOLD);
        } else {
            c.rect([x - 2., 226. - h / 6., 4., 14.], BG);
            c.rect([x - 5., 221. - h / 6., 10., 13.], [0.045, 0.29, 0.11]);
        }
        if s.longitude.is_multiple_of(4) {
            c.center(x, 265., 0, &s.longitude.to_string(), WHITE);
        }
    }
    c.rect([548., 229., 23., 23.], BG);
    c.rect([550., 231., 19., 13.], GOLD);
    for x in [549., 563.] {
        c.rect([x, 248., 6., 7.], WHITE);
    }
    c.text(
        250.,
        301.,
        0,
        &format!(
            "Train 1    Trips {}    Crossings {}    Sales {}",
            r.trips,
            r.crossed(),
            r.sold()
        ),
        WHITE,
    );
    c.text(
        250.,
        327.,
        0,
        "Pay shop 12 crowns    Copperdeep pays 18    One trip each week",
        GOLD,
    );
    c.text(250., 366., 2, "HAVEN    /    River Lark", GOLD);
    let river = &sea.river;
    let ship = sea.sailing(town.day());
    let status = ship.map_or_else(
        || "Docked".into(),
        |(days, n, shallow)| {
            format!(
                "{n} crates   {days}d   {}",
                if sea.waiting() {
                    "Waiting"
                } else if shallow {
                    "Light"
                } else {
                    "Sailing"
                }
            )
        },
    );
    c.text(607., 369., 1, &status, WHITE);
    let depth = 12. + river.flow.min(8) as f32 * 4.;
    c.rect([249., 404., 621., 44.], [0.37, 0.23, 0.12]);
    c.rect([249., 448. - depth, 621., depth], RIVER);
    for i in 0..18 {
        let x = 255. + i as f32 * 33.;
        c.rect(
            [
                x,
                444. - ((i * 13 + town.day() % 23) % (depth as u64 - 5)) as f32,
                16.,
                2.,
            ],
            [0.14, 0.42, 0.45],
        );
    }
    let x = ship.map_or(272., |(days, _, _)| 842. - 47.5 * days as f32);
    let y = 444. - depth * 0.55;
    c.rect([x - 12., y, 25., 8.], WOOD_COLOR);
    c.rect([x, y - 25., 2., 26.], GOLD);
    c.rect([x + 2., y - 22., 10., 17.], WHITE);
    c.text(
        250.,
        460.,
        0,
        &format!(
            "Snow {}   In {}   Store {}/60   Farms {}/3   Flow {}   Heavy ships need 5",
            river.snow, river.inflow, river.store, river.irrigation, river.flow
        ),
        GOLD,
    );
    for (i, (day, sold, aid, shallow)) in sea.landfalls().enumerate() {
        c.text(
            250. + i as f32 * 153.,
            489.,
            0,
            &format!("Day {day} {}", if shallow { "Low" } else { "" }),
            WHITE,
        );
        c.text(
            250. + i as f32 * 153.,
            512.,
            0,
            &format!("{sold} sold   {aid} aid"),
            WHITE,
        );
    }
    if let Some(setting) = river.setting {
        for (i, (label, value)) in [("Fill 5", 5), ("Fill 1", 1), ("Hold", 0), ("Release 4", -4)]
            .into_iter()
            .enumerate()
        {
            c.button(
                [249. + i as f32 * 156., 537., 150., 32.],
                label,
                River(value),
                setting == value,
            );
        }
    } else {
        c.button(
            [249., 537., 237., 32.],
            "Reservoir 160 crowns",
            River(0),
            false,
        );
        c.text(499., 545., 0, "Store wet season flow for drought", WHITE);
    }
}
const WOOD_COLOR: [f32; 3] = [0.45, 0.15, 0.05];
