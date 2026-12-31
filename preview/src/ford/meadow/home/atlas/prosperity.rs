use super::*;

impl Meadow {
    pub(super) fn prosperity_draw(&self, c: &mut Canvas<Action>, w: &Realm) {
        let id = w.book.members[w.book.active].id;
        let cycle = self.city.cycle();
        let button = |c: &mut Canvas<Action>, rect, label: &str, action| {
            c.button(
                rect,
                label,
                action,
                self.menu.focus == Some(c.buttons.len()),
            )
        };
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(86., 62., 3, "Regional prosperity", GOLD);
        c.text(86., 112., 1, &format!("Map {id}   /   Local policy"), WHITE);
        button(
            c,
            [635., 55., 264., 42.],
            if cycle.is_some() {
                "Crises / On"
            } else if self.city.world.finance.market.is_none() {
                "Start crises + markets"
            } else {
                "Start crises"
            },
            RealmOp(Crises),
        );
        if let Some(s) = cycle {
            button(
                c,
                [920., 55., 260., 42.],
                if s.aid {
                    "Mutual aid / On"
                } else {
                    "Mutual aid / Off"
                },
                RealmOp(Mutual),
            );
            c.text(
                635.,
                110.,
                0,
                "Turning crises off resets the cycle and aid history.",
                SOFT,
            );
        } else {
            c.text(
                635.,
                110.,
                0,
                "Opt in per map for harvest failures and demand crashes.",
                SOFT,
            );
        }
        for (x, label) in [
            (86., "Town"),
            (190., "Score"),
            (380., "Conditions"),
            (642., "Days left"),
            (773., "Sites resting"),
            (925., "Aid today"),
            (1040., "Poor"),
            (1120., "Gini"),
        ] {
            c.text(x, 158., 0, label, GOLD);
        }
        for (i, m) in w.book.members.iter().enumerate() {
            let town = w.town(&self.city, i);
            let score = town.prosperity().iter().sum::<u32>() / 4;
            let y = 191. + i as f32 * 36.;
            let color = if m.id == id { GOLD } else { WHITE };
            c.text(86., y, 0, &format!("Map {}", m.id), color);
            c.text(190., y, 0, &score.to_string(), color);
            c.panel([235., y + 3., 111., 8.], [0.05, 0.13, 0.14]);
            if score > 0 {
                c.panel(
                    [235., y + 3., 1.11 * score as f32, 8.],
                    if score < 50 {
                        [0.82, 0.34, 0.18]
                    } else {
                        [0.18, 0.62, 0.48]
                    },
                );
            }
            if let Some((poor, gini)) = town.world.wealth.inequality() {
                c.text(1040., y, 0, &format!("{poor}%"), color);
                c.text(1120., y, 0, &gini.to_string(), color);
            }
            if let Some(s) = town.cycle() {
                c.text(380., y, 0, s.state(), color);
                let days = if s.remaining() == 0 {
                    "Open".to_string()
                } else {
                    s.remaining().to_string()
                };
                c.text(642., y, 0, &days, color);
                c.text(773., y, 0, &s.resting().to_string(), color);
                c.text(
                    925.,
                    y,
                    0,
                    &if s.aid {
                        format!("{:+} crowns", s.transfer)
                    } else {
                        "Off".into()
                    },
                    color,
                );
            } else {
                c.text(380., y, 0, "Crises off", SOFT);
            }
        }
        let [food, jobs, open, paid] = self.city.prosperity();
        let (_, paused, failed) = self.city.world.enterprises.health();
        c.text(86.,422.,1,&format!("Map {id}   /   Food {food}%    Jobs {jobs}%    Firms open {open}%    Bills paid {paid}%"),GOLD);
        c.text(86.,465.,0,&format!("Temporary closures {paused}    Bankrupt {failed}    Missed meals {}    Basket {} crowns",self.city.world.economy.relief.missed,self.city.world.finance.price),WHITE);
        if let Some(s) = cycle {
            c.text(86.,501.,0,&format!("Harvest {}%    Shop and workshop orders {}%    Lowest daily score {}    Aid received {} crowns    Sent {} crowns",s.crop(),s.demand(),s.low.map_or("-".to_string(),|v|v.to_string()),s.received,s.sent),WHITE);
            button(
                c,
                [352., 96., 244., 39.],
                if s.dynamic() {
                    "Events / Dynamic"
                } else {
                    "Events / Scheduled"
                },
                RealmOp(EventMode),
            );
            c.text(86.,542.,0,if s.cause()=="Input shortage"{"Import missing inputs or reconnect extraction sites to help workshops recover."}else if s.crop()<100{"Import grain or delegate supply. Keep the market road and customs open."}else if s.demand()<100{"Inspect Enterprises. Firms with sustained losses can reopen when orders recover."}else if s.resting()>0{"Import matching raw materials while extraction sites rest."}else{"Keep a grain reserve and diversify suppliers before the next shock."},SOFT);
        } else {
            c.text(86.,510.,0,"The score averages food coverage, formal employment, operating firms and household payments.",SOFT);
        }
        c.text(
            86.,
            593.,
            0,
            &format!(
                "Weather {}    Cause {}    Opportunity {}    Arrived {}    Left {}",
                self.city.weather(),
                cycle.map_or("Off", |s| s.cause()),
                self.city.opportunity(),
                w.book.members[w.book.active].frontier.arrived,
                w.book.members[w.book.active].frontier.left
            ),
            WHITE,
        );
        c.text(
            86.,
            624.,
            0,
            "Poor is below 8 crowns per person. Higher Gini means a wider cash gap.",
            SOFT,
        );
        button(c, [935., 603., 245., 43.], "World Atlas", Back);
    }
}
