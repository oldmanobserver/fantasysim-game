//! Street edits use the live map. Time comparisons never advance the city.
use super::*;

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let menu = &g.lantern;
    if !menu.look && !menu.editing {
        tools(c, g);
    }
    let city = &g.city;
    let at = if menu.editing { g.hover } else { g.selected };
    let minute = menu.phase.unwrap_or_else(|| city.minute());
    let status = city.street_status(at.unwrap_or_default(), minute);
    c.text(922., 80., 2, "Market streets", GOLD);
    let report = |c: &mut Canvas<Button>, y, label: &str| c.fitted(922., y, 326., 0, label, WHITE);
    let mode = if menu.phase.is_some() {
        "Preview"
    } else {
        "Live"
    };
    report(
        c,
        116.,
        &format!("{mode}   {}   /   {}", clock(minute), status.phase),
    );
    let place = at.map_or_else(
        || "No section selected".to_owned(),
        |id| {
            let kind = if status.designated {
                "Market road"
            } else {
                "Outside market roads"
            };
            format!("{kind}   /   {}, {}", id % SIDE, id % PLANE / SIDE)
        },
    );
    c.fitted(922., 146., 326., 1, &place, GOLD);
    if at.is_some() && status.designated {
        let lock = if status.locked {
            "Protected"
        } else {
            "Unlocked"
        };
        report(
            c,
            177.,
            &format!("Width   {} m      Frontage   {lock}", status.width),
        );
        report(
            c,
            201.,
            &format!(
                "Stalls   {} of {}      Noise   {}",
                status.occupied, status.pitches, status.noise
            ),
        );
        report(
            c,
            225.,
            &format!(
                "Stock   {}      Sales   {}      Packing   {}",
                status.stock, status.sales, status.pack
            ),
        );
    } else {
        report(c, 177., "Mark a surface road to host stalls.");
        report(c, 201., "Inspect a market section to compare");
        report(c, 225., "its stalls and noise at different hours.");
    }
    c.text(922., 257., 1, "Town operations", GOLD);
    let crew = if status.crew {
        "Repairing"
    } else {
        "Send a crew"
    };
    let wagon = if status.repair > 0 {
        format!("Axle fault   /   {crew}   /   {} min", status.repair)
    } else {
        format!("Flour delivered   {}     No axle fault", status.flour)
    };
    report(c, 287., &wagon);
    let funds = if city.world.finance.unlimited {
        "Unlimited funds".into()
    } else {
        format!("{} crowns", city.world.finance.cash)
    };
    report(
        c,
        312.,
        &format!("{} stone available     {funds}", city.world.strata.stone),
    );
    c.rect([922., 346., 326., 1.], SOFT);
    match menu.pending {
        Some(PaveRange(a, b)) => review(
            c,
            city.street_preview(a, b, StreetAction::Pave).map(|parts| {
                let n = parts.len();
                let cost = if city.world.finance.unlimited {
                    "No charge with unlimited funds".into()
                } else {
                    format!("Crew fee   {} crowns", 3 * n)
                };
                [
                    format!("Pave {n} road sections"),
                    format!("Reserve {} stone including one spare", n + 1),
                    cost,
                    "Crew fees cannot be refunded.".into(),
                ]
            }),
        ),
        Some(Paving(sell)) => review(
            c,
            match city.paving_state() {
                Some((_, true)) if sell => Ok([
                    "Sell the spare stone?".into(),
                    "Receive 2 crowns now.".into(),
                    "Paving continues as planned.".into(),
                    "No spare will be returned.".into(),
                ]),
                Some((n, spare)) if !sell => Ok([
                    "Cancel remaining paving?".into(),
                    format!("Return {} stone to storage", n + usize::from(spare)),
                    "Finished sections stay paved.".into(),
                    "Crew fees cannot be refunded.".into(),
                ]),
                _ => Err("The work or spare is no longer available.".into()),
            },
        ),
        _ => {
            let advice = if menu.editing {
                use StreetAction::*;
                match menu.street {
                    Pave => [
                        "Drag along unlocked dirt roads.",
                        "Allow one stone per section",
                        "and one extra for the crew.",
                        "Review the order before paying.",
                    ],
                    Widen | Narrow => [
                        "Drag along an unlocked market road.",
                        "Width ranges from 14 to 18 metres.",
                        "Widening needs a free verge.",
                        "Every two metres adds a stall.",
                    ],
                    Lock | Unlock => [
                        "Drag along a market road.",
                        "Locking protects its frontage.",
                        "Unlock before changing width",
                        "or starting work on the surface.",
                    ],
                    _ => [
                        "Drag along a straight surface road.",
                        "Market streets host stalls and music.",
                        "Ordinary roads remove the stalls",
                        "and lift street schedule limits.",
                    ],
                }
            } else {
                [
                    "04:00   Stock arrives for delivery",
                    "09:00   Market stalls replace carts",
                    "18:00   Carts return after packing",
                    "20:00   Evening music begins",
                ]
            };
            c.text(
                922.,
                366.,
                1,
                if menu.editing {
                    "Editing a road"
                } else {
                    "Daily schedule"
                },
                GOLD,
            );
            for (i, line) in advice.iter().enumerate() {
                report(c, 400. + 29. * i as f32, line);
            }
        }
    }
}

fn review(c: &mut Canvas<Button>, result: Result<[String; 4], String>) {
    c.text(922., 361., 1, "Pending change", GOLD);
    c.button([922., 521., 153., 39.], "Cancel", Lantern(Cancel), false);
    match result {
        Ok(lines) => {
            for (i, line) in lines.iter().enumerate() {
                c.fitted(922., 392. + 27. * i as f32, 326., 0, line, WHITE);
            }
            c.button([1087., 521., 161., 39.], "Apply", Lantern(Apply), true);
        }
        Err(reason) => c.fitted(922., 392., 326., 0, &reason, WHITE),
    }
}

fn tools(c: &mut Canvas<Button>, g: &Meadow) {
    use StreetAction::*;
    for (i, (name, options)) in [
        (
            "Designation",
            [("Market road", Designate), ("Ordinary road", Remove)],
        ),
        (
            "Frontage",
            [("Protect frontage", Lock), ("Unlock frontage", Unlock)],
        ),
        (
            "Width",
            [("Widen by 2 m", Widen), ("Narrow by 2 m", Narrow)],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 178. + 44. * i as f32;
        c.text(245., y + 9., 1, name, GOLD);
        for (j, (label, action)) in options.into_iter().enumerate() {
            c.button(
                [406. + 234. * j as f32, y, 226., 37.],
                label,
                Lantern(Street(action)),
                false,
            );
        }
    }
    c.text(245., 321., 1, "Maintenance", GOLD);
    c.button(
        [406., 310., 226., 37.],
        "Send repair crew",
        Lantern(Street(Repair)),
        false,
    );
    if let Some((n, spare)) = g.city.paving_state() {
        c.button(
            [640., 310., 226., 37.],
            "Cancel paving",
            Lantern(Paving(false)),
            false,
        );
        c.fitted(
            245.,
            360.,
            379.,
            0,
            &format!("Paving in progress   /   {n} sections left"),
            WHITE,
        );
        if spare {
            c.button(
                [640., 352., 226., 34.],
                "Sell spare for 2 crowns",
                Lantern(Paving(true)),
                false,
            );
        } else {
            c.text(640., 360., 0, "Spare stone sold", SOFT);
        }
    } else {
        c.button(
            [640., 310., 226., 37.],
            "Plan paving",
            Lantern(Street(Pave)),
            false,
        );
        let fee = if g.city.world.finance.unlimited {
            "No charge"
        } else {
            "3 crowns per section"
        };
        c.fitted(
            245.,
            360.,
            621.,
            0,
            &format!("Paving   /   {fee}     One stone per section plus one spare"),
            SOFT,
        );
    }
    c.text(245., 400., 1, "Town events", GOLD);
    for (i, (label, action)) in [
        ("Founding Day", Procession),
        ("Emergency", Emergency),
        ("End override", Resume),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [406. + 156. * i as f32, 390., 148., 37.],
            label,
            Lantern(Street(action)),
            false,
        );
    }
    c.rect([245., 444., 621., 1.], SOFT);
    c.text(245., 459., 1, "Compare hours", GOLD);
    c.fitted(
        406.,
        462.,
        460.,
        0,
        "Preview a schedule without changing the town clock.",
        SOFT,
    );
    for (i, time) in [None, Some(480), Some(600), Some(1200)]
        .into_iter()
        .enumerate()
    {
        c.button(
            [245. + 157. * i as f32, 495., 150., 39.],
            &time.map_or_else(|| "Live".into(), clock),
            Lantern(Phase(time)),
            g.lantern.phase == time,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paving_requires_review_before_committing_funds_and_stone() {
        let terrain = serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&terrain);
        let a = tile(40, 48).unwrap();
        g.commit(a, a + 4);
        g.city.world.strata.stone = 10;
        g.city.world.finance.unlimited = false;
        let cash = g.city.world.finance.cash;
        g.act(Lantern(Page(Tab::Street)));
        for accept in [false, true] {
            g.act(Lantern(Street(StreetAction::Pave)));
            g.commit(a, a + 4);
            assert!(g.lantern.pending == Some(PaveRange(a, a + 4)));
            assert_eq!(g.city.paving_state(), None);
            assert_eq!(g.city.world.strata.stone, 10);
            assert_eq!(g.city.world.finance.cash, cash);
            g.act(Lantern(if accept { Apply } else { Cancel }));
        }
        assert_eq!(g.city.paving_state(), Some((5, true)));
        assert_eq!(g.city.world.finance.cash, cash - 15);
        assert_eq!(g.city.world.strata.stone, 4);
        g.act(Lantern(Paving(true)));
        assert_eq!(g.city.paving_state(), Some((5, true)));
        g.act(Lantern(Apply));
        assert_eq!(g.city.paving_state(), Some((5, false)));
        g.act(Lantern(Paving(false)));
        g.act(Lantern(Apply));
        assert_eq!(g.city.paving_state(), None);
        assert_eq!(g.city.world.strata.stone, 9);
        assert_eq!(g.city.world.finance.cash, cash - 13);
    }
}
