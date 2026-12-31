use super::*;
impl Meadow {
    pub(super) fn government_draw(&self, c: &mut Canvas<Action>, w: &Realm) {
        let b = &w.book;
        let active = &b.members[b.active];
        let g = &active.government;
        let day = b.tick / DAY;
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(86., 60., 3, "Government and diplomacy", GOLD);
        c.text(
            86.,
            109.,
            0,
            &format!(
                "Map {}    /    World day {day}    /    Next council day {}",
                active.id,
                day - day % 7 + 7
            ),
            WHITE,
        );
        c.button(
            [885., 58., 295., 44.],
            if g.enabled {
                "End delegation"
            } else {
                "Delegate grants + pacts"
            },
            RealmOp(Elections),
            self.menu.focus == Some(c.buttons.len()),
        );
        for (x, label) in [
            (86., "Town"),
            (202., "Mandate"),
            (417., "Care / Work / Trade"),
            (663., "Vote due"),
            (810., "Relief pact"),
            (1030., "Pact status"),
        ] {
            c.text(x, 155., 0, label, GOLD);
        }
        for (i, m) in b.members.iter().enumerate() {
            let state = &m.government;
            let y = 188. + i as f32 * 31.;
            let ink = if i == b.active { GOLD } else { WHITE };
            if i == b.active {
                c.panel([78., y - 6., 1110., 27.], [0.04, 0.18, 0.19]);
            }
            c.text(86., y, 0, &format!("Map {}", m.id), ink);
            let title = if state.elected.is_some() {
                format!("{:?}", state.mandate)
            } else if state.enabled {
                "Awaiting vote".into()
            } else {
                "Player".into()
            };
            c.text(202., y, 0, &title, ink);
            if let Some(d) = state.elected {
                let [a, h, t] = state.votes;
                c.text(417., y, 0, &format!("{a} / {h} / {t}"), ink);
                c.text(663., y, 0, &format!("Day {}", d + 28), ink);
            }
            if let Some(id) = state.partner {
                c.text(810., y, 0, &format!("Map {id} / {} wk", state.weeks), ink);
            }
            c.text(
                1030.,
                y,
                0,
                w.pact_blocker(&self.city, i).unwrap_or("Eligible"),
                ink,
            );
        }
        c.text(86., 388., 1, "Weekly decisions", GOLD);
        c.text(640., 388., 1, "Local record", GOLD);
        for (i, s) in [
            "28-day terms. Sustained dissent triggers an early vote.",
            "Care helps homes below 8 crowns. Work helps cash-poor firms.",
            "Trade backs profitable firms saving for expansion.",
            "Local grants cost up to 6 crowns per week.",
            "Two councils can agree to send up to 12 crowns a week.",
            "Pacts require open customs and normal funds.",
            "Keep the larger of 500 crowns or 30 days of costs after debt.",
            "Ending delegation cancels the pact immediately.",
        ]
        .iter()
        .enumerate()
        {
            c.text(86., 428. + i as f32 * 26., 0, s, WHITE);
        }
        for (i, s) in g.history.iter().rev().take(8).enumerate() {
            c.text(
                640.,
                428. + i as f32 * 23.,
                0,
                s,
                if i == 0 { GOLD } else { WHITE },
            );
        }
        if g.history.is_empty() {
            c.text(
                640.,
                428.,
                0,
                "Delegate to let households choose a council.",
                SOFT,
            );
        }
        c.button(
            [620., 624., 308., 40.],
            "Council and relations",
            RealmOp(Cabinet),
            self.menu.focus == Some(c.buttons.len()),
        );
        c.button(
            [952., 624., 228., 40.],
            "World Atlas",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
}
