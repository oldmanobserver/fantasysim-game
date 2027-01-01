//! Keep the camera visible in the middle while following a resident.
use super::*;
const MINT: [f32; 3] = [0.37, 0.83, 0.65];

fn portrait(c: &mut Canvas<Button>, id: u64, heritage: u8, elder: bool) {
    // Layer a silhouette, cloak, woven collar, face and ancestry details on
    // a 24-cell miniature. Family colors and hair stay fixed between frames.
    let mut block = |x: i32, y: i32, w: i32, h: i32, tint: [f32; 3]| {
        c.rect(
            [
                58. + x as f32 * 5.,
                104. + y as f32 * 5.,
                w as f32 * 5.,
                h as f32 * 5.,
            ],
            tint,
        );
    };
    let seed = id.wrapping_mul(0x9e3779b97f4a7c15);
    let cloak = [
        [0.33, 0.055, 0.024],
        [0.035, 0.24, 0.18],
        [0.06, 0.14, 0.38],
        [0.24, 0.07, 0.29],
    ][(seed >> 43) as usize % 4];
    let skin = [
        [0.93, 0.53, 0.28],
        [0.58, 0.29, 0.13],
        [0.34, 0.14, 0.07],
        [0.78, 0.39, 0.20],
    ][(seed >> 33) as usize % 4];
    let hair = if elder {
        [0.54, 0.55, 0.49]
    } else {
        [
            [0.09, 0.032, 0.014],
            [0.45, 0.115, 0.026],
            [0.5, 0.29, 0.065],
            [0.028, 0.014, 0.011],
        ][(seed >> 46) as usize % 4]
    };
    let (cloak, skin, roots_hair) = match 1_u8 << heritage.max(1).ilog2() {
        8 => (
            [0.024, 0.284, 0.288],
            [0.756, 0.373, 0.212],
            [0.74, 0.668, 0.498],
        ),
        16 => (
            [0.602, 0.244, 0.039],
            [0.579, 0.25, 0.126],
            [0.395, 0.141, 0.051],
        ),
        32 => (
            [0.263, 0.062, 0.269],
            [0.634, 0.204, 0.071],
            [0.259, 0.04, 0.017],
        ),
        64 => (
            [0.136, 0.181, 0.382],
            [0.246, 0.412, 0.218],
            [0.043, 0.028, 0.019],
        ),
        128 => (
            [0.498, 0.098, 0.075],
            [0.37, 0.531, 0.113],
            [0.06, 0.027, 0.019],
        ),
        _ => (cloak, skin, hair),
    };
    let hair = if elder { hair } else { roots_hair };
    let ink = [0.016, 0.011, 0.013];
    block(-1, -1, 26, 26, [0.25, 0.17, 0.064]);
    block(0, 0, 24, 24, [0.03, 0.096, 0.118]);
    for (y, x) in [
        9, 7, 5, 4, 3, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 4, 5, 7, 9,
    ]
    .iter()
    .enumerate()
    {
        block(*x, y as i32 + 1, 24 - 2 * x, 1, [0.076, 0.19, 0.195]);
    }
    block(6, 4, 12, 15, hair);
    block(4, 19, 16, 5, cloak);
    block(2, 21, 20, 3, cloak);
    block(9, 15, 6, 5, skin);
    block(6, 18, 3, 2, GOLD);
    block(8, 20, 3, 2, GOLD);
    block(15, 18, 3, 2, GOLD);
    block(13, 20, 3, 2, GOLD);
    block(11, 22, 2, 2, WHITE);
    if heritage & 4 != 0 {
        for i in 0..3 {
            block(2 + i, 8 + i, 4, 2, skin);
            block(18 - i, 8 + i, 4, 2, skin);
        }
    } else {
        block(5, 10, 14, 3, skin);
    }
    block(7, 7, 10, 8, skin);
    block(8, 15, 8, 1, skin);
    block(9, 16, 6, 1, skin);
    block(7, 3, 10, 4, hair);
    block(9, 2, 6, 2, hair);
    block(6, 6, 4, 3, hair);
    block(10, 6, 3, 2, hair);
    if id.is_multiple_of(2) {
        block(15, 6, 3, 3, hair);
    }
    for x in [8, 13] {
        block(x, 9, 3, 1, hair);
        block(x + 1, 10, 2, 2, ink);
        block(x + 1, 10, 1, 1, WHITE);
    }
    block(11, 12, 2, 1, [0.37, 0.11, 0.05]);
    block(10, 14, 4, 1, [0.19, 0.05, 0.025]);
    if heritage & 2 != 0 {
        block(6, 13, 3, 4, hair);
        block(15, 13, 3, 4, hair);
        block(8, 15, 8, 3, hair);
        block(10, 18, 4, 2, hair);
        block(11, 19, 2, 1, GOLD);
    }
    // Retain recognizable inherited features when more than one people is
    // represented, using the same visual language as the street figures.
    let bone = [0.95, 0.798, 0.531];
    if heritage & 8 != 0 {
        block(8, 2, 8, 2, [0.51, 0.10, 0.046]);
        block(6, 4, 12, 2, [0.51, 0.10, 0.046]);
        for x in [7, 13] {
            block(x, 8, 5, 1, GOLD);
            block(x, 12, 5, 1, GOLD);
            block(x, 9, 1, 3, GOLD);
            block(x + 4, 9, 1, 3, GOLD);
        }
        block(11, 10, 3, 1, GOLD);
        block(10, 16, 4, 2, hair);
        block(11, 18, 2, 1, hair);
    }
    if heritage & 16 != 0 {
        for x in [5, 8, 11, 14, 17] {
            let y = if x == 5 || x == 17 { 6 } else { 3 };
            block(x - 1, y, 3, 3, hair);
            block(x, y - 1, 2, 1, hair);
            block(x, y, 1, 1, if elder { WHITE } else { [0.69, 0.32, 0.081] });
        }
        block(5, 13, 1, 2, GOLD);
        block(18, 13, 1, 2, GOLD);
    }
    if heritage & 32 != 0 {
        for i in 0..4 {
            block(6 - i, 5 - i, 2, 2, bone);
            block(16 + i, 5 - i, 2, 2, bone);
            block(5 - i, 9 + i, 2, 1, skin);
            block(17 + i, 9 + i, 2, 1, skin);
        }
        block(3, 1, 1, 2, bone);
        block(20, 1, 1, 2, bone);
        block(10, 7, 4, 1, GOLD);
        block(11, 8, 2, 1, GOLD);
        block(9, 12, 6, 2, [0.46, 0.127, 0.046]);
        block(10, 12, 1, 1, ink);
        block(13, 12, 1, 1, ink);
    }
    if heritage & 64 != 0 {
        block(10, 1, 4, 3, hair);
        block(10, 3, 4, 1, GOLD);
        for x in [6, 16] {
            block(x, 12, 2, 5, hair);
            block(x, 15, 2, 1, GOLD);
        }
        block(9, 14, 1, 2, bone);
        block(14, 14, 1, 2, bone);
        block(8, 13, 1, 2, bone);
        block(15, 13, 1, 2, bone);
    }
    if heritage & 128 != 0 {
        for i in 0..4 {
            block(1 + i, 6 + i, 1 + i, 2, skin);
            block(22 - 2 * i, 6 + i, 1 + i, 2, skin);
            block(1 + i, 7 + i, 1, 1, [0.498, 0.303, 0.146]);
            block(22 - i, 7 + i, 1, 1, [0.498, 0.303, 0.146]);
        }
        block(4, 11, 1, 2, GOLD);
        block(19, 11, 1, 2, GOLD);
    }
}

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let city = &g.city;
    let Some(who) = city.journal_id(g.selected, g.resident_index) else {
        actions(c, g, "Residents", &[("Council", Tray(9))]);
        ledger(
            c,
            "Resident journal",
            &["No residents yet".into(), "Connect homes to a road.".into()],
        );
        return;
    };
    let r = &city.world.economy.residents[&who];
    let [identity, goal, progress] = city.resident_profile(who).unwrap();
    let focus = Focus::Person(who);
    let following = g.follow == Some(focus);
    let place = city.workplace_site(who);
    let name = city.resident_name(who);
    frame(c, [14., 65., 208., 522.]);
    c.center(118., 75., 1, "Resident journal", GOLD);
    portrait(c, who, r.ancestry, identity.contains(" Elder "));
    c.center(118., 240., 2, &name, WHITE);
    for (i, (title, button)) in [
        ("Next resident", NextResident),
        ("Find resident", Directory(0)),
        ("Family tree", Family(0)),
        (
            if following {
                "Stop following"
            } else {
                "Follow resident"
            },
            Follow(focus),
        ),
        ("View home", Locate(r.home)),
        ("View workplace", Locate(place.unwrap_or(r.home))),
        ("Council", Tray(9)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 277. + 42. * i as f32;
        if i == 5 && place.is_none() {
            c.center(118., y + 9., 0, "No current workplace", SOFT);
        } else {
            c.button([24., y, 188., 35.], title, button, i == 3 && following);
        }
    }
    frame(c, [907., 65., 354., 522.]);
    c.text(922., 81., 2, &name, GOLD);
    if r.ancestry.count_ones() > 1 {
        c.fitted(
            922.,
            105.,
            322.,
            0,
            identity.trim_start_matches(r.heritage()).trim_start(),
            WHITE,
        );
        c.fitted(922., 123., 322., 0, r.heritage(), SOFT);
    } else {
        c.fitted(922., 112., 322., 0, &identity, WHITE);
    }
    c.panel([919., 143., 327., 61.], PANEL);
    c.fitted(928., 151., 307., 1, city.daily_action(who), MINT);
    let cargo = city
        .carrying_line(who)
        .unwrap_or_else(|| format!("Outings   {}", r.leisure_visits));
    c.text(928., 179., 0, &cargo, WHITE);
    c.fitted(922., 208., 321., 0, &city.club_line(who), MINT);
    c.text(922., 234., 1, "Home", GOLD);
    c.text(922., 258., 0, &city.street_address(r.home), WHITE);
    c.text(922., 283., 1, "Occupation", GOLD);
    c.text(922., 312., 0, &city.workplace_label(who), WHITE);
    if let Some(site) = place {
        c.text(922., 338., 0, &city.street_address(site), SOFT);
    }
    if let Some(hours) = city.working_hours(who) {
        c.text(
            922.,
            364.,
            0,
            &format!(
                "Shift   {:02}:00 - {:02}:00",
                hours.start / 60,
                hours.end / 60
            ),
            MINT,
        );
        let x = 923.;
        c.rect([x, 396., 327., 4.], PANEL);
        c.rect(
            [
                x + 327. * hours.start as f32 / 1440.,
                396.,
                327. * (hours.end - hours.start) as f32 / 1440.,
                4.,
            ],
            MINT,
        );
        c.rect(
            [x + 327. * city.minute() as f32 / 1440., 392., 2., 12.],
            WHITE,
        );
        c.text(x, 408., 0, "0h", SOFT);
        c.center(x + 163., 408., 0, "Noon", SOFT);
        c.text(x + 297., 408., 0, "24h", SOFT);
    }
    c.text(922., 449., 1, "Ambition", GOLD);
    c.text(922., 477., 0, &goal, WHITE);
    c.text(922., 503., 0, &progress, SOFT);
    if let Some(friend) = city.journal_friend(who) {
        c.button(
            [920., 537., 328., 34.],
            &format!("Friend   {}", city.resident_name(friend)),
            Journal(friend),
            false,
        );
    } else {
        c.text(922., 548., 0, "No close friend yet", SOFT);
    }
    if following {
        return;
    }
    let y = if g.lesson.is_some() { 188. } else { 65. };
    frame(
        c,
        [
            267.,
            y,
            610.,
            if g.lesson.is_some() { 472. } else { 587. } - y,
        ],
    );
    c.text(289., y + 15., 2, "Personal history", GOLD);
    c.fitted(292., y + 52., 570., 0, &city.rest_line(who), MINT);
    c.fitted(292., y + 74., 570., 0, &city.tastes_line(who), WHITE);
    c.fitted(292., y + 96., 570., 0, &city.friendship_line(who), SOFT);
    let entries = city.resident_history(who);
    for (i, event) in entries
        .iter()
        .take(if g.lesson.is_some() { 5 } else { 9 })
        .enumerate()
    {
        let row = y + 120. + i as f32 * 26.;
        if i % 2 == 0 {
            c.panel([281., row, 580., 25.], PANEL);
        } else {
            c.panel([281., row, 580., 25.], BG);
        }
        c.text(292., row + 4., 0, event, WHITE);
    }
    if g.lesson.is_none() {
        c.text(289., 433., 1, "Family connections", GOLD);
        let links = city.family_links(who);
        if links.is_empty() {
            c.text(
                289.,
                474.,
                0,
                "Family links appear as relationships form.",
                SOFT,
            );
        }
        for (i, (relation, person)) in links.iter().take(4).enumerate() {
            c.button(
                [
                    283. + 291. * (i % 2) as f32,
                    467. + 43. * (i / 2) as f32,
                    285.,
                    37.,
                ],
                &format!("{relation}   {}", city.resident_name(*person)),
                Journal(*person),
                false,
            );
        }
        if links.len() > 4 {
            c.text(291., 553., 0, "Open Family tree to see everyone.", SOFT);
        }
    }
}

#[test]
fn portraits_show_distinct_faces_within_the_journal_frame() {
    let mut faces = Vec::new();
    for mask in [1, 2, 4, 8, 16, 32, 64, 128, 8 | 128, 32 | 64] {
        let mut canvas = Canvas::<Button>::new(1., 1.);
        portrait(&mut canvas, 20, mask, false);
        assert!(!canvas.mesh.is_empty());
        assert!(canvas.mesh.iter().all(|v| {
            let (x, y) = (v[0] + 640., 360. - v[1]);
            (53.0..=183.0).contains(&x) && (99.0..=229.0).contains(&y)
        }));
        assert!(!faces.contains(&canvas.mesh));
        faces.push(canvas.mesh);
    }
}
