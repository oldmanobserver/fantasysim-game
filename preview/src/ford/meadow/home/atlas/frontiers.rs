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
        c.text(86., 625., 0, &self.menu.note, GOLD);
        c.button(
            [963., 609., 201., 42.],
            "World Atlas",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
}
