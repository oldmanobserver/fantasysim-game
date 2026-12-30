use super::*;
impl Meadow {
    pub(super) fn frontier_draw(&self, c: &mut Canvas<Action>, w: &Realm) {
        let m = &w.book.members[w.book.active];
        let f = &m.frontier;
        let btn = |c: &mut Canvas<Action>, r, label: &str, op| {
            c.button(
                r,
                label,
                RealmOp(op),
                self.menu.focus == Some(c.buttons.len()),
            );
        };
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(86., 60., 3, "Living Frontiers", GOLD);
        c.text(
            823.,
            76.,
            1,
            &format!("Map {}   /   World day {}", m.id, 1 + w.book.tick / DAY),
            WHITE,
        );
        c.text(86., 133., 1, "Households", GOLD);
        btn(
            c,
            [86., 173., 386., 42.],
            if f.migration {
                "Stop new migrations"
            } else {
                "Allow migration"
            },
            Migration,
        );
        c.text(
            86.,
            236.,
            0,
            "Enable on both maps. Open borders and link",
            WHITE,
        );
        c.text(
            86.,
            262.,
            0,
            "each customs gate to its east exit by road.",
            WHITE,
        );
        c.text(
            86.,
            301.,
            0,
            &format!(
                "Waiting families {}   /   Arrivals {}   /   Left {}",
                self.city.world.society.waiting_families(),
                f.arrived,
                f.left
            ),
            SOFT,
        );
        let journey = w
            .book
            .journeys
            .iter()
            .find(|j| j.from == m.id || j.to == m.id);
        let msg = journey.map_or_else(
            || f.note.clone(),
            |j| {
                format!(
                    "{} to {}   /   {} people   /   {}",
                    j.from,
                    j.to,
                    j.roots().len(),
                    if j.held {
                        "Route closed".into()
                    } else {
                        format!("{} ticks left", 720 - j.elapsed)
                    }
                )
            },
        );
        c.text(86., 336., 0, &msg, GOLD);
        if !f.settlers.is_empty() {
            c.text(86., 382., 1, "Latest arrivals", GOLD);
            for (i, id) in f.settlers.iter().enumerate() {
                let home = self
                    .city
                    .world
                    .economy
                    .residents
                    .iter()
                    .find(|(rid, _)| w.citizen(&self.city, w.book.active, **rid) == Some(*id))
                    .map(|(_, r)| format!("Home {}", r.home))
                    .unwrap_or("Away or waiting".into());
                c.text(
                    86.,
                    419. + i as f32 * 26.,
                    0,
                    &format!("Map {}   /   #{}   /   {}", id.map, id.person, home),
                    WHITE,
                );
            }
        }
        c.text(575., 133., 1, "Frontier territory", GOLD);
        let site = f.site.as_ref();
        if site.is_none_or(|s| s.owner.is_none()) {
            btn(
                c,
                [575., 173., 255., 40.],
                if site.is_some() {
                    "Next site"
                } else {
                    "Find clear land"
                },
                Land(Policy::Find),
            );
        }
        if let Some(s) = site {
            btn(c, [850., 173., 300., 40.], "View boundary", Look);
            c.text(
                575.,
                230.,
                0,
                &format!(
                    "{}   /   East {}   South {}   /   15 x 5",
                    s.status(),
                    s.anchor % SIDE,
                    s.anchor / SIDE
                ),
                WHITE,
            );
            if s.survey == 0 {
                btn(
                    c,
                    [575., 268., 255., 40.],
                    "Send surveyor",
                    Land(Policy::Survey),
                );
                c.text(
                    575.,
                    330.,
                    0,
                    "Quarter day   /   Requires residents and road access",
                    SOFT,
                );
            } else if s.survey < 181 {
                c.text(
                    575.,
                    280.,
                    0,
                    &format!(
                        "Survey {} / 180   {}",
                        s.survey - 1,
                        if s.access(&self.city) {
                            "Resume time to continue"
                        } else {
                            "Restore access road"
                        }
                    ),
                    GOLD,
                );
            } else if s.owner.is_none() {
                btn(
                    c,
                    [575., 268., 255., 40.],
                    "Claim for 120",
                    Land(Policy::Claim),
                );
            } else {
                c.text(
                    575.,
                    188.,
                    0,
                    &format!(
                        "Map {}   /   Claim day {}",
                        m.id,
                        1 + s.claimed.unwrap_or_default() / DAY
                    ),
                    WHITE,
                );
                if s.zoned.is_none() {
                    btn(
                        c,
                        [575., 268., 255., 40.],
                        if s.outpost.is_some() {
                            "Abandon post"
                        } else {
                            "Release claim"
                        },
                        Land(Policy::Release),
                    );
                } else {
                    c.text(
                        575.,
                        280.,
                        1,
                        &format!("{} residents", s.population(&self.city)),
                        WHITE,
                    );
                }
                if s.outpost.is_some() && s.zoned.is_none() {
                    btn(
                        c,
                        [850., 268., 300., 40.],
                        if s.charter {
                            "Pause settlement"
                        } else {
                            "Allow village   30"
                        },
                        Land(Policy::Charter),
                    );
                    c.text(
                        575.,
                        395.,
                        0,
                        "Needs 18 residents or housing pressure.",
                        WHITE,
                    );
                }
                if let Some(day) = s.founded {
                    c.text(
                        575.,
                        363.,
                        0,
                        &format!(
                            "Founded day {}   /   {} pioneers   /   First: Map {} #{}",
                            1 + day / DAY,
                            s.founders.len(),
                            s.founders[0].map,
                            s.founders[0].person
                        ),
                        GOLD,
                    );
                } else {
                    c.text(575., 363., 0, &s.reason, GOLD);
                }
                if s.outpost.is_none() {
                    btn(
                        c,
                        [850., 268., 300., 40.],
                        "Build outpost   180",
                        Land(Policy::Outpost),
                    );
                }
                c.text(
                    575.,
                    327.,
                    0,
                    "Upkeep   2 crowns per day   /   Needs road access",
                    SOFT,
                );
            }
        } else {
            c.text(
                575.,
                237.,
                0,
                "Extend a road beyond town to open new sites.",
                SOFT,
            );
        }
        c.text(86., 625., 0, &self.menu.note, GOLD);
        c.button(
            [963., 609., 201., 42.],
            "World Atlas",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
}
