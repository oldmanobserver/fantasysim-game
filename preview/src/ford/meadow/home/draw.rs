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
fn yes(b: bool) -> &'static str {
    if b {
        "On"
    } else {
        "Off"
    }
}
impl Meadow {
    pub(in super::super) fn home_draw(&mut self) -> Vec<[f32; 6]> {
        let mut c = Board::new(
            2. * self.scale() / self.size.0 as f32,
            2. * self.scale() / self.size.1 as f32,
        );
        let m = &self.menu;
        let f = m.focus;
        if m.page == Lessons {
            c.rect([150., 33., 980., 654.], GOLD);
            c.panel([152., 35., 976., 650.], PINE);
            c.text(181., 58., 3, "Tutorial chapters", WHITE);
            c.text(
                918.,
                69.,
                1,
                &format!(
                    "{} of 11 complete",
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
                "Start anywhere. Times are estimates. Complete the field task to earn Mastered.",
                SOFT,
            );
            for (i, ((title, detail), p)) in tutorial::TITLES.iter().zip(&m.progress).enumerate() {
                let n = i as u8 + 1;
                let y = 132. + i as f32 * 42. + if n >= 9 { 24. } else { 0. };
                if n == 9 {
                    c.text(185., y - 22., 1, "OPTIONAL   /   Advanced practice", GOLD)
                };
                c.rect([178., y, 924., 1.], GOLD);
                c.text(183., y + 11., 2, &n.to_string(), GOLD);
                c.text(224., y + 2., 1, title, WHITE);
                c.text(224., y + 22., 0, detail, SOFT);
                let pace = [
                    "Easy   3 min",
                    "Medium   5 min",
                    "Easy   2 min",
                    "Hard   4 min",
                    "Medium   3 min",
                    "Medium   4 min",
                    "Medium   4 min",
                    "Hard   5 min",
                    "Hard   4 min",
                    "Medium   3 min",
                    "Hard   5 min",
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
            c.text(
                183.,
                630.,
                0,
                if m.note.is_empty() {
                    "Save and exit keeps your place. Skip also lets you resume later."
                } else {
                    &m.note
                },
                SOFT,
            );
            c.button(
                [956., 617., 141., 44.],
                "Back",
                Back,
                f == Some(c.buttons.len()),
            );
            self.menu.buttons = c.buttons;
            return c.mesh;
        }
        c.rect([65., 26., 480., 668.], BG);
        c.rect([69., 30., 472., 660.], GOLD);
        c.panel([71., 32., 468., 656.], PINE);
        for x in [79., 531.] {
            for y in [40., 680.] {
                c.rect([x - 3., y - 3., 6., 6.], GOLD);
            }
        }
        let title = match m.page {
            Root => "Alder Vale",
            New => "New Game",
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
            c.center(305., 72., 0, "F A N T A S Y    O B S E R V E R", GOLD);
            crest(&mut c, 305., 150.);
            c.center(305., 199., 3, title, WHITE);
            let mut y = 282.;
            let mut list = vec![];
            if m.playing {
                list.push(("Return to Town", Resume));
                if !self.guided() && !self.in_district && self.studio.draft.is_none() {
                    y -= 25.;
                    list.push(("Save Game", Go(SaveGame)));
                }
            } else if let Some(i) = m.latest() {
                list.push(("Continue", Read(i)));
                c.center(
                    305.,
                    247.,
                    0,
                    &format!("Slot {}    {}", i + 1, m.slots[i].summary),
                    SOFT,
                );
            } else {
                y += 30.;
            }
            list.extend([
                ("New Game", Go(NewGame)),
                ("Tutorial chapters", Browse),
                ("Load Game", Go(LoadGame)),
                ("Settings", Go(Tab(0))),
                ("Quit", Quit),
            ]);
            for (i, (text, a)) in list.into_iter().enumerate() {
                row(&mut c, y, text, a, f.or(Some(0)));
                if i == 0 {
                    y += 10.;
                }
                y += 51.;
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
                New => {
                    row(&mut c, 184., "First Settlement", Start(true), f);
                    c.center(
                        305.,
                        247.,
                        0,
                        "Learn with a narrated, step-by-step guide.",
                        SOFT,
                    );
                    row(&mut c, 326., "Free Play", Start(false), f);
                    c.center(
                        305.,
                        389.,
                        0,
                        "Start paused on empty land with a normal budget.",
                        SOFT,
                    );
                    row(&mut c, 437., "Tutorial chapters", Browse, f);
                    c.center(
                        305.,
                        496.,
                        0,
                        "Choose a save slot when you save your town.",
                        GOLD,
                    );
                }
                Load | Save => {
                    let save = m.page == Save;
                    c.center(
                        305.,
                        141.,
                        0,
                        if !save && m.latest().is_none() {
                            "No verified towns yet"
                        } else {
                            "Local towns    /    Day and time in town"
                        },
                        SOFT,
                    );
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
                Settings(tab) => {
                    for (i, name) in ["Video", "Audio", "Gameplay", "Keys"].iter().enumerate() {
                        c.button(
                            [109. + 99. * i as f32, 142., 95., 38.],
                            name,
                            Go(Tab(i)),
                            i == tab,
                        );
                    }
                    let p = &m.prefs;
                    let a = &self.access;
                    if tab == 3 {
                        c.center(
                            305.,
                            212.,
                            0,
                            if m.binding.is_some() {
                                "Press a key to assign it. Esc cancels."
                            } else {
                                "Select a control. Shared keys swap places."
                            },
                            SOFT,
                        );
                        for (i, (_, name)) in options::KEYS.iter().enumerate() {
                            c.button(
                                [
                                    109. + 199. * (i % 2) as f32,
                                    254. + 59. * (i / 2) as f32,
                                    193.,
                                    46.,
                                ],
                                &format!("{}   {}", name, options::label(p.keys[i])),
                                Bind(i),
                                m.binding == Some(i),
                            );
                        }
                        row(&mut c, 510., "Restore default keys", Defaults, f);
                    } else {
                        let speed = format!("{}x", p.speed);
                        let choices: &[(usize, &str, &str)] = match tab {
                            0 => &[
                                (0, "Fullscreen", yes(p.full)),
                                (1, "Grayscale", yes(a.gray)),
                            ],
                            1 => &[
                                (2, "Game sound", a.bells.label()),
                                (7, "Music", yes(!a.bells.music_off)),
                                (8, "Ambience", yes(!a.bells.ambience_off)),
                                (3, "Tutorial voice", yes(!a.bells.voice_off)),
                            ],
                            _ => &[
                                (4, "Pulsing hints", yes(!a.still)),
                                (5, "Magnifier", yes(a.large)),
                                (6, "Starting speed", &speed),
                            ],
                        };
                        for (j, (i, name, value)) in choices.iter().enumerate() {
                            row(
                                &mut c,
                                235. + j as f32 * 70.,
                                &format!("{name}       {value}"),
                                Change(*i),
                                f,
                            );
                        }
                        c.center(
                            305.,
                            510.,
                            0,
                            "Changes are saved automatically on this PC.",
                            SOFT,
                        );
                    }
                }
                Confirm(a) => {
                    crest(&mut c, 305., 215.);
                    let message = match a {
                        Launch(..) => "Replace this checkpoint?".into(),
                        Write(i) => format!("Replace the town in slot {}?", i + 1),
                        Quit if !m.playing => "Close Fantasy Observer?".into(),
                        _ => "Unsaved progress will be lost.".into(),
                    };
                    c.center(305., 308., 2, &message, WHITE);
                    row(
                        &mut c,
                        405.,
                        match a {
                            Quit => "Quit to Desktop",
                            Launch(..) => "Replay chapter",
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
