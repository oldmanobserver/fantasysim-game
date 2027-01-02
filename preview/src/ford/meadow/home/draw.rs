use super::super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
type Board = Canvas<Action>;
const PINE: [f32; 3] = [0.012, 0.048, 0.053];
fn crest(c: &mut Board, x: f32, y: f32) {
    for i in 0..24 {
        let angle = i as f32 * std::f32::consts::TAU / 24.;
        let (a, b) = angle.sin_cos();
        let r = if i % 2 == 0 { 36. } else { 26. };
        c.triangle(
            [
                [x + a * r, y + b * r],
                [x - b * 5., y + a * 5.],
                [x + b * 5., y - a * 5.],
            ],
            GOLD,
        );
    }
    for (dx, dy, w) in [(-24., 0., 33.), (23., -6., 36.), (0., -17., 33.)] {
        c.triangle(
            [
                [x + dx - w, y + 26.],
                [x + dx, y + dy],
                [x + dx + w, y + 26.],
            ],
            WHITE,
        );
        c.triangle(
            [
                [x + dx - w + 4., y + 26.],
                [x + dx, y + dy + 6.],
                [x + dx + w - 1., y + 26.],
            ],
            PINE,
        );
    }
    for s in [-1., 1.] {
        c.rect([x + s * 95. - 36., y + 25., 72., 1.], GOLD);
        c.triangle(
            [
                [x + s * 59., y + 25.],
                [x + s * 69., y + 21.],
                [x + s * 69., y + 29.],
            ],
            GOLD,
        );
    }
}
fn row(c: &mut Board, y: f32, text: &str, action: Action, focus: Option<usize>) {
    let hot = focus == Some(c.buttons.len());
    c.button([110., y, 390., 46.], text, action, hot);
    if hot {
        c.triangle([[94., y + 16.], [104., y + 23.], [94., y + 30.]], GOLD);
    }
}
fn landing(c: &mut Board, m: &Menu) {
    let saved = m.latest();
    let top = if saved.is_some() { 86. } else { 146. };
    let h = 720. - 2. * top;
    let x = 82.;
    c.rect([x - 3., top - 3., 406., h + 6.], BG);
    c.rect([x, top, 400., h], GOLD);
    c.panel([x + 2., top + 2., 396., h - 4.], PINE);
    for a in [x + 12., x + 382.] {
        for b in [top + 12., top + h - 18.] {
            c.rect([a, b, 6., 6.], GOLD);
        }
    }
    let mid = x + 200.;
    crest(c, mid, top + 60.);
    c.center(mid, top + 109., 3, "Fantasy Observer", WHITE);
    c.center(mid, top + 161., 1, "A L D E R   V A L E", GOLD);
    let mut y = top + 213.;
    let add = |c: &mut Board, y, label, action| {
        c.button(
            [x + 40., y, 320., 46.],
            label,
            action,
            m.focus == Some(c.buttons.len()),
        )
    };
    if let Some(i) = saved {
        let slot = m.slots.get(i).unwrap_or(&m.autosave);
        add(c, y, "Continue", Read(i));
        c.fitted(
            x + 40.,
            y + 53.,
            320.,
            0,
            &format!("{}   /   {}", slot.name, slot.summary),
            SOFT,
        );
        y += 82.;
    }
    add(c, y, "New Game", Go(NewGame));
    if saved.is_some() {
        y += 55.;
        add(c, y, "Load Game", Go(LoadGame));
    }
    add(c, y + 55., "Settings", Go(Tab(0)));
    add(c, y + 110., "Quit", Quit);
    c.center(mid, top + h - 29., 0, env!("OBSERVER_VERSION"), SOFT);
}
impl Meadow {
    pub(in super::super) fn home_draw(&mut self) -> Vec<[f32; 6]> {
        let mut c = Board::new(
            2. * self.scale() / self.size.0 as f32,
            2. * self.scale() / self.size.1 as f32,
        );
        if self.menu.page == New && !self.menu.expedition_setup {
            self.cache_chart();
        }
        let m = &self.menu;
        let f = m.focus;
        if m.saving.is_some() {
            c.panel([295., 295., 690., 122.], PINE);
            c.text(348., 342., 2, "Saving connected towns...", GOLD);
            self.menu.buttons.clear();
            return c.mesh;
        }
        if m.page == ChooseStart {
            c.rect([79., 111., 426., 498.], BG);
            c.rect([82., 114., 420., 492.], GOLD);
            c.panel([84., 116., 416., 488.], PINE);
            c.center(292., 155., 3, "New Game", WHITE);
            for (y, label, action, subtitle, detail) in [
                (
                    240.,
                    "Tutorial Map",
                    FoundingTour,
                    "Recommended for new players",
                    "Follow the gold highlights to build your first road.",
                ),
                (
                    380.,
                    "Pick a Map",
                    Pick,
                    "Choose your own start",
                    "Select terrain, a campsite and supplies.",
                ),
            ] {
                c.button(
                    [113., y, 358., 50.],
                    label,
                    action,
                    f == Some(c.buttons.len()),
                );
                c.center(292., y + 59., 1, subtitle, GOLD);
                c.center(292., y + 85., 0, detail, SOFT);
            }
            c.button([113., 530., 358., 42.], "Back", Back, f == Some(2));
            self.menu.buttons = c.buttons;
            return c.mesh;
        }
        if m.page == Root && !m.playing {
            if let Some(n) = &m.notice {
                n.draw(&mut c, m.focus);
            } else {
                landing(&mut c, m);
            }
            self.menu.buttons = c.buttons;
            return c.mesh;
        }
        if m.page == Atlas {
            self.atlas_draw(&mut c);
            self.menu.buttons = c.buttons;
            return c.mesh;
        }
        if m.page == Lessons {
            c.rect([150., 33., 980., 670.], GOLD);
            c.panel([152., 35., 976., 666.], PINE);
            c.text(181., 58., 3, "Practice towns", WHITE);
            c.text(
                918.,
                69.,
                1,
                &format!(
                    "{} completed",
                    m.progress.iter().filter(|p| p.completed).count()
                ),
                GOLD,
            );
            let recommended = m
                .progress
                .iter()
                .position(|p| p.step.is_some() && !p.skipped)
                .or_else(|| m.progress.iter().position(|p| !p.completed && !p.skipped));
            if let Some(j) = recommended {
                c.button(
                    [560., 53., 296., 40.],
                    &format!("Continue learning   /   {}", j + 1),
                    Launch(j as u8 + 1, m.progress[j].step.is_some()),
                    f.unwrap_or(0) == 0,
                );
            }
            c.text(
                182.,
                107.,
                0,
                "Choose any subject. You can save your place and resume later.",
                SOFT,
            );
            for (i, ((title, detail), p)) in tutorial::TITLES.iter().zip(&m.progress).enumerate() {
                let n = i as u8 + 1;
                let y = 130. + i as f32 * 41. + if n >= 9 { 24. } else { 0. };
                if n == 9 {
                    c.text(185., y - 22., 1, "OPTIONAL   /   Advanced practice", GOLD)
                };
                c.rect([178., y, 924., 1.], GOLD);
                c.text(183., y + 11., 2, &n.to_string(), GOLD);
                c.text(224., y + 2., 1, title, WHITE);
                c.text(224., y + 22., 0, detail, SOFT);
                let pace = [
                    "Easy   3 minutes",
                    "Medium   5 minutes",
                    "Easy   2 minutes",
                    "Hard   4 minutes",
                    "Medium   3 minutes",
                    "Medium   4 minutes",
                    "Medium   4 minutes",
                    "Hard   5 minutes",
                    "Hard   4 minutes",
                    "Medium   3 minutes",
                    "Hard   5 minutes",
                ];
                c.text(484., y + 3., 0, pace[i], SOFT);
                let state = match p.step {
                    Some(i) => format!(
                        "{} {}",
                        if p.skipped {
                            "Skipped at"
                        } else if p.completed {
                            "Replay"
                        } else {
                            "Step"
                        },
                        i + 1
                    ),
                    None if p.mastered => "Mastered".into(),
                    None if p.completed => "Complete".into(),
                    None if p.skipped => "Skipped".into(),
                    _ => "New".into(),
                };
                c.text(639., y + 12., 0, &state, GOLD);
                let mut add = |x, text, b| {
                    c.button(
                        [x, y + 4., 103., 34.],
                        text,
                        b,
                        f.unwrap_or(0) == c.buttons.len(),
                    );
                };
                if p.step.is_some() {
                    add(766., "Resume", Launch(n, true));
                }
                add(
                    880.,
                    if p.step.is_some() || p.completed {
                        "Replay"
                    } else {
                        "Start"
                    },
                    Launch(n, false),
                );
                if !p.skipped && (!p.completed || p.step.is_some()) {
                    add(994., "Skip", Skip(n));
                }
            }
            c.rect([178., 606., 924., 1.], GOLD);
            c.button(
                [182., 614., 277., 39.],
                "Town planning",
                ExtendedTour,
                f == Some(c.buttons.len()),
            );
            let resume = m.playing
                && !self.guided()
                && (self.city.world.camp.is_some() || self.city.world.pioneers.is_some());
            c.button(
                [475., 614., 465., 39.],
                if resume {
                    "Resume town guide"
                } else {
                    "Settler camp guide"
                },
                if resume { ContinueSettlers } else { GuideStart },
                f == Some(c.buttons.len()),
            );
            if m.note.is_empty() {
                c.text(
                    183.,
                    658.,
                    0,
                    "In free play, compare factions and votes under Council > Peoples > Politics.",
                    SOFT,
                );
                c.text(183., 678., 0, "Skyball starts at 18:00 on day 1 and weekly. Try Council > Neighborhood life > Find arena.", SOFT);
            } else {
                c.text(183., 666., 0, &m.note, GOLD);
            }
            c.button(
                [956., 614., 141., 39.],
                "Back",
                Back,
                f == Some(c.buttons.len()),
            );
            self.menu.buttons = c.buttons;
            return c.mesh;
        }
        if let Settings(tab) = m.page {
            self.preferences(&mut c, tab);
        } else {
            c.rect([65., 26., 480., 668.], BG);
            c.rect([69., 30., 472., 660.], GOLD);
            c.panel([71., 32., 468., 656.], PINE);
            for x in [79., 531.] {
                for y in [40., 680.] {
                    c.rect([x - 3., y - 3., 6., 6.], GOLD);
                }
            }
            let title = match m.page {
                Atlas => "World Atlas",
                Confirm(RealmOp(_)) => "Connected Realms",
                Root => "Alder Vale",
                Visits => "Visit the World",
                ChooseStart => "New Game",
                New if m.expedition_setup => "Choose settlers",
                New => "Pick a Map",
                Load => "Load Game",
                Save => "Save Game",
                Settings(_) => "Settings",
                Confirm(Quit) => "Quit game?",
                Confirm(Write(_)) => "Overwrite save?",
                Confirm(Launch(..)) => "Restart chapter?",
                Confirm(_) => "Leave this town?",
                Lessons | Closed => "",
            };
            if m.page == Root {
                crest(&mut c, 305., 128.);
                c.center(305., 193., 3, "Town menu", WHITE);
                let mut list = vec![("Return to Town", Resume)];
                if self.can_save_town() && !self.in_district && self.studio.draft.is_none() {
                    list.push(("Save Game", Go(SaveGame)));
                }
                list.push(("Field Guide", OpenBook));
                list.push(("New Game", Go(NewGame)));
                if m.latest().is_some() {
                    list.push(("Load Game", Go(LoadGame)));
                }
                list.extend([("Settings", Go(Tab(0))), ("Quit", Quit)]);
                for (i, (text, a)) in list.into_iter().enumerate() {
                    row(&mut c, 265. + i as f32 * 53., text, a, f);
                }
                c.center(
                    305.,
                    634.,
                    0,
                    "Arrow keys to browse    /    Enter to select",
                    SOFT,
                );
            } else {
                c.center(305., 65., 3, title, WHITE);
                c.rect([110., 116., 390., 1.], GOLD);
                match m.page {
                    Visits => {
                        for (i, name) in visits::NAMES.iter().enumerate() {
                            let y = 126. + i as f32 * 56.;
                            c.button(
                                [101., y, 408., 32.],
                                name,
                                FieldTrip(i),
                                f == Some(c.buttons.len()),
                            );
                            c.center(305., y + 36., 0, visits::HINTS[i], SOFT);
                        }
                        c.panel([632., 91., 470., 545.], PINE);
                        c.text(656., 112., 1, "Explore a neighbourhood", GOLD);
                        for (i, (label, action)) in [
                            ("Match Day", Festival),
                            ("House Walk", HouseWalk),
                            ("Living Street", LivingStreet),
                            ("Architecture", Architecture),
                            ("Neighbours", Neighbours),
                            ("The Homestead", FieldTrip(8)),
                            ("Merchant's Journey", FieldTrip(9)),
                            ("The Great City", FieldTrip(10)),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            c.button(
                                [656., 147. + i as f32 * 55., 418., 32.],
                                label,
                                action,
                                f == Some(c.buttons.len()),
                            );
                            c.center(865., 183. + i as f32 * 55., 0, visits::HINTS[8 + i], SOFT);
                        }
                        c.center(
                            865.,
                            596.,
                            0,
                            "Left / Right switch lists. Esc opens menu.",
                            GOLD,
                        );
                    }
                    New if m.expedition_setup => {
                        use observer_sim::meadow::{settlers::Scenario, survey, PEOPLES};
                        row(
                            &mut c,
                            135.,
                            &format!("{}   >", Scenario::ALL[m.origin].label()),
                            Origin,
                            f,
                        );
                        if m.roster {
                            row(
                                &mut c,
                                195.,
                                &format!(
                                    "Founders   /   {}   >",
                                    PEOPLES.get(m.tradition).unwrap_or(&"Mixed")
                                ),
                                Tradition,
                                f,
                            );
                        } else {
                            c.center(305., 209., 0, Scenario::ALL[m.origin].purpose(), GOLD);
                        }
                        row(
                            &mut c,
                            255.,
                            &format!("Terrain   /   {}   >", m.landscape.label()),
                            Landscape,
                            f,
                        );
                        row(
                            &mut c,
                            315.,
                            ["River meadow   >", "Central plain   >", "Eastern trail   >"]
                                [m.campsite],
                            Campsite,
                            f,
                        );
                        match self.prepare_party() {
                            Ok((town, party)) => {
                                if let Some(s) = survey::scout(&town, party.site, party.site, 1) {
                                    c.center(
                                        305.,
                                        376.,
                                        0,
                                        &format!(
                                            "Water {}   Soil {}   Game {}   Wood {}",
                                            s.water, s.soil, s.game, s.timber
                                        ),
                                        GOLD,
                                    );
                                }
                                let a = party.cargo;
                                c.center(
                                    305.,
                                    400.,
                                    0,
                                    &format!(
                                        "{} people   {} kg   {} meals   {} tools",
                                        party.people.len(),
                                        a.kg(),
                                        a.food,
                                        a.tools
                                    ),
                                    WHITE,
                                );
                                c.center(
                                    305.,
                                    424.,
                                    0,
                                    &format!(
                                        "Tents {}   Horses {}   Wagons {}   Seed {}",
                                        a.tents, a.horses, a.wagons, a.seed
                                    ),
                                    WHITE,
                                );
                            }
                            Err(e) => c.center(305., 400., 0, &e, GOLD),
                        }
                        row(&mut c, 453., "Set out", Depart, f);
                        row(
                            &mut c,
                            515.,
                            "Quick Start   /   Town Planning",
                            Start(true),
                            f,
                        );
                    }
                    New => {
                        row(
                            &mut c,
                            140.,
                            &format!("Terrain   /   {}   >", m.landscape.label()),
                            Landscape,
                            f,
                        );
                        row(
                            &mut c,
                            196.,
                            &format!("Site   /   {}   >", chart::NAMES[m.campsite]),
                            Campsite,
                            f,
                        );
                        row(
                            &mut c,
                            252.,
                            &format!(
                                "{}   /   {:.1} km across   >",
                                m.extent.label(),
                                m.extent.metres() as f32 / 1000.
                            ),
                            MapSize,
                            f,
                        );
                        c.rect([110., 321., 390., 1.], GOLD);
                        row(&mut c, 344., "Choose settlers", ExpeditionSetup, f);
                        c.button(
                            [110., 400., 217., 46.],
                            "Start empty town",
                            Start(false),
                            f == Some(c.buttons.len()),
                        );
                        c.button(
                            [335., 400., 165., 46.],
                            if m.all_peoples {
                                "8 peoples   >"
                            } else {
                                "3 peoples   >"
                            },
                            Peoples,
                            f == Some(c.buttons.len()),
                        );
                        if !self.in_district
                            && self.training.previous.is_none()
                            && !self.guided()
                            && self.studio.draft.is_none()
                        {
                            row(&mut c, 456., "World Atlas", RealmOp(atlas::Op::Open), f);
                            if m.playing
                                && self.city.region_independent()
                                && self.city.town_sponsor()
                            {
                                row(&mut c, 512., "Sponsor from current town", Sponsor(None), f);
                            } else if !m.playing {
                                if let Some(i) = m.sponsor() {
                                    let slot = m.slots.get(i).unwrap_or(&m.autosave);
                                    row(&mut c, 512., "Sponsored settlement", Sponsor(Some(i)), f);
                                    c.fitted(
                                        110.,
                                        565.,
                                        390.,
                                        0,
                                        &format!("Open {} to choose new land", slot.name),
                                        SOFT,
                                    );
                                }
                            }
                        }
                    }
                    Load | Save => {
                        let save = m.page == Save;
                        let auto = !save && m.autosave.stamp.is_some();
                        c.center(
                            305.,
                            141.,
                            0,
                            if !save && !auto && m.latest().is_none() {
                                "No verified towns yet"
                            } else {
                                "Local towns    /    Day and time in town"
                            },
                            SOFT,
                        );
                        if auto {
                            c.button(
                                [110., 536., 390., 32.],
                                "Load autosave",
                                Read(6),
                                f == Some(c.buttons.len()),
                            )
                        }
                        for (i, s) in m.slots.iter().enumerate() {
                            let y = 181. + i as f32 * 61.;
                            let text = format!(
                                "Slot {}      {}",
                                i + 1,
                                if s.occupied { &s.summary } else { "Empty" }
                            );
                            if save || s.stamp.is_some() {
                                row(&mut c, y, &text, if save { Write(i) } else { Read(i) }, f);
                            } else {
                                c.center(305., y + 14., 0, &text, SOFT);
                            }
                        }
                    }
                    Confirm(a) => {
                        crest(&mut c, 305., 215.);
                        let message = match a {
                            RealmOp(op) => op.prompt(),
                            _ if self.realm.is_some()
                                && matches!(
                                    a,
                                    Quit | Read(_)
                                        | Start(_)
                                        | LivingStreet
                                        | Festival
                                        | Depart
                                        | GuideStart
                                        | HouseWalk
                                        | Architecture
                                        | Neighbours
                                        | ExtendedTour
                                        | FoundingTour
                                ) =>
                            {
                                "Save all maps and leave?".into()
                            }
                            Launch(..) => "Replace this checkpoint?".into(),
                            Write(i) => format!("Replace the town in slot {}?", i + 1),
                            Quit if !m.playing => "Close Fantasy Observer?".into(),
                            _ => "Unsaved progress will be lost.".into(),
                        };
                        c.center(
                            305.,
                            308.,
                            if matches!(a, RealmOp(_)) { 1 } else { 2 },
                            &message,
                            WHITE,
                        );
                        if let RealmOp(op) = a {
                            let detail = match op {
                                atlas::Op::Land(
                                    observer_sim::meadow::connected::Policy::Freedom,
                                ) => "Permanent local tax and spending control.",
                                atlas::Op::Land(_) => "Claim and building costs are not refunded.",
                                atlas::Op::Recover => "All towns and payments roll back together.",
                                atlas::Op::Remove(_) => {
                                    "Trade ends. Village funds merge into town."
                                }
                                atlas::Op::Link(_) => "The original save will stay independent.",
                                _ => "All linked towns share one clock.",
                            };
                            c.center(
                                305.,
                                352.,
                                0,
                                if m.playing && self.realm.is_none() {
                                    "Unsaved town changes will be lost."
                                } else {
                                    detail
                                },
                                GOLD,
                            );
                        }
                        row(
                            &mut c,
                            405.,
                            match a {
                                Quit => "Quit to Desktop",
                                Launch(..) => "Replay chapter",
                                ExtendedTour | FoundingTour => "Start a new journey",
                                RealmOp(_) => "Confirm",
                                Write(_) => "Overwrite",
                                Read(_) => "Load Game",
                                _ => "Start New Game",
                            },
                            Accept,
                            f,
                        );
                    }
                    _ => {}
                }
                c.center(
                    305.,
                    573.,
                    0,
                    &m.note.chars().take(47).collect::<String>(),
                    GOLD,
                );
                row(
                    &mut c,
                    612.,
                    if matches!(m.page, Confirm(_)) {
                        "Cancel"
                    } else {
                        "Back"
                    },
                    Back,
                    f,
                );
            }
        }
        if matches!(m.page, Root | Load)
            && !self.in_district
            && self.training.previous.is_none()
            && !self.guided()
            && self.studio.draft.is_none()
        {
            c.panel([632., 261., 470., 153.], PINE);
            c.text(656., 282., 1, "Connected Realms", GOLD);
            c.text(656., 315., 0, "Build and link independent towns.", WHITE);
            c.button(
                [656., 351., 418., 43.],
                "World Atlas",
                RealmOp(atlas::Op::Open),
                f == Some(c.buttons.len()),
            );
        }
        if let (Root, Some((action, site, received, consumed))) = (m.page, m.review) {
            c.panel([632., 430., 470., 205.], PINE);
            c.text(656., 450., 1, "Since arrival", GOLD);
            let line = if let Some(city) = self
                .city
                .regional_city(site)
                .or_else(|| (self.city.district_number() == site).then_some(&self.city))
            {
                let e = &city.world.economy;
                format!(
                    "Map {} / Food received {} / Eaten {}",
                    site + 1,
                    e.received.saturating_sub(received),
                    e.consumed.saturating_sub(consumed)
                )
            } else {
                "Opening district unavailable".into()
            };
            c.fitted(656., 486., 418., 0, &line, WHITE);
            c.text(656., 521., 0, "Autosave off / Save to an empty slot", SOFT);
            c.button(
                [656., 561., 418., 43.],
                "Restart visit",
                action,
                f == Some(c.buttons.len()),
            );
        }
        if m.page == New && m.expedition_setup {
            c.panel([632., 91., 470., 545.], PINE);
            if m.roster {
                c.text(656., 112., 1, "Departure manifest", GOLD);
                c.button(
                    [656., 150., 174., 40.],
                    &format!(
                        "{} {} >",
                        [2, 3, 1][m.group],
                        if m.group == 2 { "family" } else { "families" }
                    ),
                    Families,
                    f == Some(c.buttons.len()),
                );
                c.button(
                    [840., 150., 234., 40.],
                    if m.extra_seed {
                        "Extra seed >"
                    } else {
                        "Full rations >"
                    },
                    Packing,
                    f == Some(c.buttons.len()),
                );
                if let Ok((_, party)) = self.prepare_party() {
                    let cargo = party.cargo;
                    let adults = party.people.values().filter(|p| p.adult()).count();
                    for (i, p) in party.people.values().enumerate() {
                        if p.adult() {
                            c.button(
                                [966., 200. + i as f32 * 23., 108., 21.],
                                "Skill >",
                                Train(i),
                                f == Some(c.buttons.len()),
                            );
                        }
                        c.fitted(
                            656.,
                            202. + i as f32 * 23.,
                            302.,
                            0,
                            &format!(
                                "{}   /   {}   /   {}{}",
                                p.name,
                                p.age_days / 360,
                                format!("{:?}", p.skill).replace("AnimalCare", "Animal care"),
                                if p.clothing { "" } else { "  /  Needs coat" }
                            ),
                            if p.adult() { WHITE } else { SOFT },
                        );
                    }
                    let feed = cargo.horses + cargo.livestock.div_ceil(4);
                    let feed_text = cargo.fodder.checked_div(feed).map_or_else(
                        || "No livestock".into(),
                        |days| format!("{days} days fodder"),
                    );
                    c.fitted(
                        656.,
                        420.,
                        418.,
                        0,
                        &format!(
                            "Shared load   {} / {} kg   /   {} L water",
                            cargo.kg(),
                            cargo.capacity(adults),
                            cargo.water
                        ),
                        GOLD,
                    );
                    c.fitted(
                        656.,
                        445.,
                        418.,
                        0,
                        &format!(
                            "{} days food   /   {}   /   {} fuel",
                            party.food_days(),
                            feed_text,
                            cargo.fuel
                        ),
                        WHITE,
                    );
                    c.fitted(
                        656.,
                        470.,
                        418.,
                        0,
                        if cargo.wagons > 0 {
                            "Wagons and teams held in common"
                        } else {
                            "On foot   /   adults carry supplies"
                        },
                        WHITE,
                    );
                    c.button(
                        [656., 490., 418., 25.],
                        &format!(
                            "Tools {}   /   {} one day of food >",
                            cargo.tools,
                            if m.extra_tools { "Restore" } else { "Trade" }
                        ),
                        PackTools,
                        f == Some(c.buttons.len()),
                    );
                    c.fitted(
                        656.,
                        520.,
                        418.,
                        0,
                        if party.food_days() <= 2 {
                            "Low reserves   /   Gather immediately"
                        } else if cargo.tents * 3 < party.people.len() as u32 {
                            "Some family members lack shelter"
                        } else {
                            "Spring   /   270 days to frost"
                        },
                        GOLD,
                    );
                }
            } else {
                c.text(656., 112., 1, "Founding expedition", GOLD);
                use observer_sim::meadow::settlers::Scenario;
                for (i, scenario) in Scenario::ALL.into_iter().enumerate() {
                    let y = 159. + i as f32 * 65.;
                    c.text(
                        656.,
                        y,
                        1,
                        scenario.label(),
                        if i == m.origin { GOLD } else { WHITE },
                    );
                    c.fitted(656., y + 25., 415., 0, scenario.purpose(), SOFT);
                }
                c.fitted(
                    656.,
                    505.,
                    410.,
                    0,
                    "Use Advanced Setup to change families and provisions.",
                    WHITE,
                );
            }
            c.button(
                [656., 565., 418., 46.],
                if m.roster {
                    "View founding scenarios"
                } else {
                    "Advanced Setup"
                },
                Roster,
                f == Some(c.buttons.len()),
            );
        } else if m.page == New {
            chart::draw(&mut c, m);
        }
        if let Some(([x, y, w, h], _)) = f
            .filter(|_| matches!(m.page, Settings(_)))
            .and_then(|i| c.buttons.get(i))
            .copied()
        {
            c.rect([x, y + h + 2., w, 2.], WHITE);
        }
        self.menu.buttons = c.buttons;
        c.mesh
    }
}
