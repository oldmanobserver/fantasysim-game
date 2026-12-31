//! Shared inspection and siting card. Values come directly from the live clinic rules.
use super::super::super::ui::{width, PANEL, WHITE};
use super::*;
use services::Wing;
const JADE: [f32; 3] = [0.24, 0.82, 0.59];
const INK: [f32; 3] = [0.012, 0.045, 0.05];
const AMBER: [f32; 3] = [0.94, 0.42, 0.13];

fn emblem(c: &mut Canvas<Button>, x: f32, y: f32) {
    // A gilded shield with a crossed sprig and the healers' cross.
    for (inset, tint) in [(0., GOLD), (2., INK), (4., [0.024, 0.25, 0.20])] {
        let left = x + inset;
        let right = x + 40. - inset;
        c.rect([left, y + inset, right - left, 25. - inset], tint);
        c.triangle(
            [
                [left, y + 25.],
                [right, y + 25.],
                [x + 20., y + 40. - inset],
            ],
            tint,
        );
    }
    for (a, b, dx, dy) in [(16., 8., 8., 21.), (9., 14., 22., 7.)] {
        c.rect([x + a, y + b, dx, dy], WHITE);
    }
    c.triangle(
        [[x + 4., y + 4.], [x + 17., y + 4.], [x + 4., y + 13.]],
        JADE,
    );
}

fn help(c: &mut Canvas<Button>, x: f32, y: f32, lines: [&str; 2]) {
    c.rect([x + 10., y, 298., 49.], PANEL);
    c.rect([x + 10., y, 3., 49.], JADE);
    for (i, s) in lines.iter().enumerate() {
        c.text(x + 18., y + 5. + 20. * i as f32, 0, s, SOFT);
    }
}

pub(super) fn card(c: &mut Canvas<Button>, g: &Meadow, selected: Option<Id>) {
    let city = &g.city;
    let preview = selected.is_none();
    let (x, y) = if preview { (938., 77.) } else { (14., 181.) };
    let data = city.care_report(selected.or(g.hover), preview.then_some(g.civic));
    ribbon::frame(c, [x, y, 318., 423.]);
    emblem(c, x + 13., y + 13.);
    c.text(
        x + 64.,
        y + 10.,
        1,
        if preview { "Plan a clinic" } else { "Clinic" },
        GOLD,
    );
    c.text(x + 64., y + 34., 0, "2 x 2   /   5 crowns per day", SOFT);
    let Some(r) = data else {
        for (i, label) in [
            "Auto chooses a local design.",
            "Point to a site for an estimate.",
            "",
            "Choose a specialty",
            "Human and mixed designs",
            "expand care capacity.",
            "Dwarf and Elf designs",
            "speed up injury recovery.",
            "",
            "Styles and access are separate.",
            "You can serve everyone.",
        ]
        .iter()
        .enumerate()
        {
            c.text(
                x + 18.,
                y + 78. + i as f32 * 26.,
                0,
                label,
                if i == 3 { GOLD } else { WHITE },
            )
        }
        return;
    };
    let bonus = if r.recovery_design {
        r.speed
    } else {
        r.rate + 50 * u32::from(r.wing == Some(Wing::Ward))
    };
    let total = if r.recovery_design {
        100 + r.speed
    } else {
        r.places
    };
    let base = if r.recovery_design {
        100
    } else {
        r.base_places
    };
    let hero = if r.active {
        if r.recovery_design {
            format!("Healing  {total} per day  (+{bonus}%)")
        } else {
            format!("{total} care places  (+{bonus}%)")
        }
    } else {
        "Inactive".into()
    };
    c.rect([x + 10., y + 62., 298., 72.], INK);
    c.text(
        x + 20.,
        y + 68.,
        2,
        &hero,
        if r.active { JADE } else { AMBER },
    );
    let subtitle = if !r.active {
        selected
            .and_then(|id| city.bonus_lines(id).last().cloned())
            .unwrap_or_else(|| "Check staff, roads and utilities".into())
    } else if r.recovery_design {
        format!("Per injured household   /   Base {base}")
    } else {
        format!("Base capacity   {base}")
    };
    c.text(x + 20., y + 109., 0, &subtitle, WHITE);
    let (mx, my) = g.cursor;
    let hover = |dy: f32, h: f32| (x..x + 318.).contains(&mx) && (y + dy..y + dy + h).contains(&my);
    let mut hint = if preview {
        [
            "Estimate assumes one worker.",
            "Hover each factor for details.",
        ]
    } else if r.recovery_design {
        [
            "Units per injured household.",
            "Best rate on connected roads.",
        ]
    } else {
        [
            "Places on the road network.",
            "Hover each factor for details.",
        ]
    };
    let i = r.plan.style as usize - 1;
    let place = [
        "Nearby market",
        "Mine or tunnel",
        "Trees or water",
        "Mixed neighbors",
    ][i];
    let crew = [
        "Human majority",
        "Dwarf majority",
        "Elf majority",
        "Mixed crew",
    ][i];
    let design = format!("{} design", r.plan.architecture());
    for (slot, (title, n, max)) in [
        (design.as_str(), r.design, r.design),
        (place, r.terrain, 10),
        (crew, r.staff, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let dy = 142. + slot as f32 * 28.;
        if hover(dy, 28.) {
            c.rect([x + 10., y + dy, 298., 27.], [0.05, 0.13, 0.14]);
            hint = match slot {
                0 => [
                    "Design sets the base benefit.",
                    "Access controls who can use it.",
                ],
                1 if i == 2 => [
                    "Trees, canopy homes or a river",
                    "within five tiles give +10%.",
                ],
                1 if i == 1 => [
                    "A mine or underground terrain",
                    "within five tiles gives +10%.",
                ],
                1 if i == 3 => ["Two heritages within five tiles", "give +10%."],
                1 => ["A built market within five tiles", "gives +10%."],
                _ if i == 3 => ["A crew with two heritages", "earns the extra 5%."],
                _ => [
                    "Over half the staff must share",
                    "the design heritage for +5%.",
                ],
            };
        }
        c.text(x + 15., y + dy + 4., 0, title, WHITE);
        c.rect([x + 172., y + dy + 10., 54., 7.], PANEL);
        if n > 0 {
            c.rect(
                [x + 172., y + dy + 10., 54. * n as f32 / max as f32, 7.],
                if slot == 0 { GOLD } else { JADE },
            );
        }
        let caption = if slot == 2 && preview {
            "Up to 5%".into()
        } else if n == 0 {
            format!("0 / {max}%")
        } else {
            format!("+{n}%")
        };
        c.text(
            x + 300. - width(0, &caption),
            y + dy + 4.,
            0,
            &caption,
            if n == 0 { SOFT } else { GOLD },
        );
    }
    let status = if preview {
        format!("Design limit +{}%   /   1 worker", r.limit)
    } else {
        format!("Design cap +{}%   /   Staff {} of 1", r.limit, r.workers)
    };
    c.text(x + 15., y + 231., 0, &status, SOFT);
    let secondary = if r.recovery_design {
        format!(
            "{} places   /   {} daily maximum",
            r.places,
            100 + r.limit + 20 * u32::from(r.wing == Some(Wing::Trauma))
        )
    } else {
        format!(
            "Recovery   {} units per day",
            if r.active { 100 + r.speed } else { 100 }
        )
    };
    c.text(x + 15., y + 254., 0, &secondary, WHITE);
    let affinity = if i == 3 { "All" } else { r.plan.architecture() };
    c.text(
        x + 15.,
        y + 277.,
        0,
        &format!("{affinity} families   +5 joy if eligible"),
        GOLD,
    );
    if hover(273., 25.) {
        hint = [
            "Eligible families gain joy once",
            "from a matching school or clinic.",
        ];
    }
    if let Some(wing) = r.wing {
        c.text(
            x + 16.,
            y + 374.,
            1,
            if wing == Wing::Ward {
                "Ward   +50% places"
            } else {
                "Trauma   +20% recovery"
            },
            JADE,
        );
    } else if let Some(id) = selected.filter(|id| city.world.lots[id].built() && g.lesson.is_none())
    {
        for (slot, w) in [Wing::Ward, Wing::Trauma].into_iter().enumerate() {
            let dx = x + 10. + slot as f32 * 151.;
            let hot = hover(363., 43.) && (dx..dx + 147.).contains(&mx);
            c.button(
                [dx, y + 363., 147., 43.],
                &format!("{} {} crowns", w.label(), w.cost()),
                Civic(Action::Wing(id, w)),
                hot,
            );
            if hot {
                hint = if w == Wing::Ward {
                    ["Adds 50% of base places.", "Only one wing per clinic."]
                } else {
                    [
                        "Adds 20 recovery units per day.",
                        "Only one wing per clinic.",
                    ]
                };
            }
        }
    } else {
        c.text(
            x + 15.,
            y + 366.,
            0,
            if preview {
                "Choose a wing after construction"
            } else {
                "Wings available in free play"
            },
            GOLD,
        );
        c.text(
            x + 15.,
            y + 390.,
            0,
            "Ward for beds or trauma for speed",
            SOFT,
        );
    }
    help(c, x, y + 302., hint);
}
