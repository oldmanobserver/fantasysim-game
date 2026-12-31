//! Optional applications of each lesson. Finishing never depends on passing a check.
use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Coach {
    Replay,
    Volume,
    Rate,
    Answer(u8),
    Next,
    Assist,
    Hint,
}
use Coach::*;

struct Check {
    summary: &'static str,
    prompt: &'static str,
    choices: [&'static str; 3],
    correct: u8,
    why: &'static str,
}
const CHECKS: [Check; 11] = [
    Check {
        summary: "You connected homes, jobs and a food supply.",
        prompt: "Where would you add homes for another family?",
        choices: ["Over the farm", "Across the street", "Beyond the road"],
        correct: 1,
        why: "The empty frontage has room for homes and a route to work.",
    },
    Check {
        summary: "You gave homes and workplaces separate ownership rules.",
        prompt: "Which rule gives only elves ownership of a market?",
        choices: ["Elf commerce", "Elf homes", "Open commerce"],
        correct: 0,
        why: "The commerce rule controls owners. Anyone can shop or work.",
    },
    Check {
        summary: "Rowan and Sage found jobs that fit their interests.",
        prompt: "Two workers want to swap. What else must both have?",
        choices: ["The same age", "A shared home", "A route to work"],
        correct: 2,
        why: "Each needs a way to reach the new post.",
    },
    Check {
        summary: "You linked a curved road to a supply route.",
        prompt: "A farm has stock but carts cannot reach a shop. Check what first?",
        choices: ["The tax rate", "Road connections", "Clinic staff"],
        correct: 1,
        why: "A full farm cannot supply a market across a broken route.",
    },
    Check {
        summary: "You checked how design, surroundings and staff affect care.",
        prompt: "A new school needs more student seats. Which style fits?",
        choices: ["Elven", "Dwarven", "Human"],
        correct: 2,
        why: "Human schools add seats. Dwarven schools favor technical skills.",
    },
    Check {
        summary: "You funded a project and sent a caravan to Copperdeep.",
        prompt: "A trip cost 12 crowns and sold goods for 18. What did it earn?",
        choices: ["6 crowns", "18 crowns", "30 crowns"],
        correct: 0,
        why: "Subtract the shop payment from the sale to find the net gain.",
    },
    Check {
        summary: "Your company returned with a relic worth six research points.",
        prompt: "Risk is rising at a ruin. How can you help without ending threats?",
        choices: ["Remove the keep", "Restore patrols", "Close the road"],
        correct: 1,
        why: "A connected keep can send guards to reduce risk.",
    },
    Check {
        summary: "You traced a family, its deed and an artifact across generations.",
        prompt: "Which mode lets the next generation face daily shortages?",
        choices: ["Ledger", "Museum", "Living"],
        correct: 2,
        why: "Living advances street life. Ledger projects the long family history.",
    },
    Check {
        summary: "The harvest reached our market.",
        prompt: "Which tool can check if a household still lacks meals?",
        choices: ["Petitions", "Last shortage", "Trade orders"],
        correct: 1,
        why: "Last shortage locates the homes that missed a meal.",
    },
    Check {
        summary: "You used credit and checked daily accounts.",
        prompt: "Pay down 500 of the remaining debt without new borrowing.",
        choices: ["Lower funding", "Issue bonds", "Repay 500"],
        correct: 2,
        why: "Repay draws on reserves to retire debt.",
    },
    Check {
        summary: "You appointed a citizen and negotiated terms.",
        prompt: "Which record shows the remaining treaty term?",
        choices: ["Diplomacy", "Advisors", "Civic services"],
        correct: 0,
        why: "Diplomacy records signed terms and their duration.",
    },
];
impl Meadow {
    pub(super) fn coach_action(&mut self, cmd: Coach) {
        let n = self.training.number;
        let final_step = n > 0
            && self
                .lesson
                .is_some_and(|i| matches!(self.steps()[i].0, Choose(Graduate)));
        match cmd {
            Hint => self.training.hint = true,
            Replay => {
                if self.access.bells.level > 0 {
                    self.access.bells.voice_off = false;
                }
                self.access.bells.replay();
            }
            Volume => {
                self.access.bells.cycle_voice_volume();
                self.remember_voice()
            }
            Rate => {
                self.access.bells.cycle_voice_rate();
                self.remember_voice()
            }
            Answer(choice) if final_step && self.training.answered != Some(true) => {
                let ok = choice == CHECKS[n as usize - 1].correct;
                self.training.answered = Some(ok);
                if ok {
                    if self.field_plot().is_some() {
                        self.training.practical = true;
                        self.tray = 0;
                        self.selected = None;
                        self.tool = Inspect;
                        self.lesson_camera();
                        self.refresh();
                    } else {
                        self.master();
                    }
                }
            }
            Next if final_step && n < 11 => {
                self.exit_chapter(true, false);
                self.launch_chapter(n + 1, true);
            }
            Assist if n == 4 && self.shaped() && self.training.attempts >= 3 => {
                if let Some(Paint(x, z, u, v)) = self.lesson.map(|i| self.steps()[i].0) {
                    let mut points = vec![[200 * x + 100, 200 * z + 100]];
                    if self.path.mode == 2 {
                        points.push([10300, 8700]);
                    }
                    points.push([200 * u + 100, 200 * v + 100]);
                    self.lesson_road(tile(x, z).unwrap(), tile(u, v).unwrap(), points);
                }
            }
            _ => {}
        }
        self.hud = true;
    }
    pub(super) fn apply_challenge(&mut self, n: u8) {
        if n == 10 {
            self.act(Money(finance::Action::Repay));
        } else if n == 11 {
            self.act(Tray(11));
        } else if n == 7 {
            self.act(History(history::Action::Locate));
        } else if n == 8 {
            self.act(Tray(36));
        } else if n == 9 {
            self.act(Lantern(lantern::Command::Page(lantern::Tab::Food)));
            self.act(Lantern(lantern::Command::FindMiss));
        } else if n == 1 {
            self.city.edit_zone(
                tile(45, 43).unwrap(),
                tile(47, 45).unwrap(),
                Homes,
                Default::default(),
            );
            self.refresh();
        } else if n == 2 {
            self.city.edit_zone(
                tile(53, 44).unwrap(),
                tile(54, 45).unwrap(),
                Commerce,
                ZoneRule {
                    mask: 4,
                    mode: 2,
                    ..Default::default()
                },
            );
            self.refresh();
        } else if n == 5 {
            self.city.place_civic(
                tile(51, 45).unwrap(),
                School,
                CivicPlan {
                    style: 1,
                    access: 0,
                },
            );
            self.refresh();
        }
    }
    pub(super) fn track_shipment(&mut self) {
        let e = &self.city.world.economy;
        if self.training.shipment.is_none() {
            if let Some(cart) = e.deliveries.values().find(|d| !d.blocked) {
                self.training.shipment = Some((cart.farm, cart.market, cart.cargo, e.received));
                self.follow = Some(Focus::Freight(cart.farm));
                self.speed = 1;
            }
        }
    }
}
pub(super) fn summary(g: &Meadow, c: &mut Canvas<Button>) {
    let n = g.training.number;
    let q = &CHECKS[n as usize - 1];
    if g.training.practical {
        field::placement(g, c);
        finish(c, n, 535.);
        return;
    }
    if g.training.answered == Some(true) {
        ribbon::frame(c, [296., 440., 688., 145.]);
        c.text(315., 454., 1, "MASTERED", GOLD);
        c.text(
            315.,
            486.,
            0,
            match n {
                1 => "New homes zoned across the street, within reach of work.",
                2 => "Elven market reserved. All communities can still shop there.",
                5 => "Human school placed. Its design adds 20% more student seats.",
                _ => q.why,
            },
            WHITE,
        );
        finish(c, n, 523.);
        return;
    }
    ribbon::frame(c, [298., 232., 684., 282.]);
    c.text(320., 250., 1, "FIELD NOTES", GOLD);
    c.text(320., 285., 0, q.summary, WHITE);
    c.text(320., 320., 0, q.prompt, WHITE);
    for (i, label) in q.choices.iter().enumerate() {
        c.button(
            [320. + i as f32 * 215., 353., 204., 39.],
            &format!("{}  {label}", i + 1),
            Mentor(Answer(i as u8)),
            false,
        );
    }
    c.text(
        320.,
        409.,
        0,
        if g.training.answered == Some(false) {
            q.why
        } else {
            "Optional challenge    /    Choose 1, 2 or 3 to earn Mastered."
        },
        GOLD,
    );
    finish(c, n, 451.);
}
fn finish(c: &mut Canvas<Button>, n: u8, y: f32) {
    c.button([320., y, 162., 43.], "Chapter list", Graduate, false);
    c.button([798., y, 157., 43.], "Free play", FreeGuide, false);
    if n < 11 {
        c.button(
            [491., y, 298., 43.],
            TITLES[n as usize].0,
            Mentor(Next),
            false,
        );
    }
}
pub(super) fn audio(g: &Meadow, c: &mut Canvas<Button>, x: f32, dy: f32) {
    let sound = &g.access.bells;
    let y = 73. + dy;
    let label = sound.voice_label();
    let (volume, rate) = label.split_once(' ').unwrap_or((&label, "1x"));
    let muted = sound.voice_off || sound.level == 0;
    c.button(
        [x + 195., y, 112., 28.],
        if sound.level == 0 {
            "F11 muted"
        } else if muted {
            "Voice on"
        } else {
            "Replay F6"
        },
        Mentor(Replay),
        false,
    );
    c.button(
        [x + 311., y, 112., 28.],
        &format!("Voice {volume}"),
        Mentor(Volume),
        false,
    );
    c.button(
        [x + 427., y, 86., 28.],
        &format!("Pace {rate}"),
        Mentor(Rate),
        false,
    );
    if !muted {
        c.rect([x + 214., y + 29., 265. * sound.voice_fraction(), 2.], GOLD);
    }
}
pub(super) fn stage(n: u8, i: usize) -> String {
    let part = match (n, i) {
        (2, 0..=6) => "Homes",
        (2, 7..=16) => "Owners",
        (2, _) => "Heights",
        _ => "",
    };
    format!(
        "Ch {n} {part}   {}/{}",
        i + 1,
        super::course::COURSE[n as usize - 1].len()
    )
}
pub(super) fn status(g: &Meadow, id: u8) -> String {
    let e = &g.city.world.economy;
    match id {
        1 | 2 => format!(
            "{} homes    {} shops staffed    {} food delivered",
            g.city.total.households,
            g.city.total.staffed[Commerce.service().unwrap()],
            e.received
        ),
        3 => "Waiting for the midnight job exchange".into(),
        4 => g.training.shipment.map_or_else(
            || "Waiting for the next farm cart".into(),
            |(f, m, k, _)| format!("Farm {f} to market {m}    /    {k} food"),
        ),
        5 => "Staff are moving into the clinic".into(),
        51 => "Waiting for the weekly staff swap".into(),
        60 => "Waiting for the caravan at the gate".into(),
        61 => "Following the caravan to Copperdeep".into(),
        70 => "A company is taking the contract".into(),
        71 => "Watch Risk in the Frontier journal".into(),
        72 => "Searching the ruin for a relic".into(),
        90 => "Waiting for a local delivery".into(),
        100 => "Settling accounts at midnight".into(),
        _ => "Carrying the relic home".into(),
    }
}

impl Meadow {
    pub(super) fn lesson_road(&mut self, mut a: Id, b: Id, mut k: Vec<[i32; 2]>) {
        let Some(i) = self.lesson else { return };
        let Paint(x, z, u, v) = self.steps()[i].0 else {
            return;
        };
        let start = tile(x, z).unwrap();
        let end = tile(u, v).unwrap();
        if foundations::segment(self, &mut a, b, &mut k) {
            return;
        }
        let plan = self.city.road_plan(&k, self.tool);
        self.path.clear();
        let why = if !((a == start && b == end) || (b == start && a == end)) {
            "Start and finish in the end squares"
        } else if plan.blocked.is_some() {
            "Red tiles block the route"
        } else if self.path.mode == 2 && !plan.path.contains(&tile(51, 43).unwrap()) {
            "Pass through square 2 before releasing"
        } else if !plan.path.iter().all(|&id| self.lesson_allows(id)) {
            "Stay close to the dotted guide"
        } else if self.city.lay_road(&k, self.tool).is_err() {
            "Try again along the dotted guide"
        } else {
            self.refresh();
            self.record_drag(i, a, b, k);
            self.advance();
            return;
        };
        self.training.error = why;
        self.training.attempts = self.training.attempts.saturating_add(1);
        self.hud = true;
    }
}
pub(super) fn route(g: &Meadow, c: &mut Canvas<Button>, pulse: f32) {
    let points = if g.practice_road() && g.training.journey == 4 {
        &[(22, 46), (19, 41)][..]
    } else if g.practice_road() {
        &[(53, 46), (56, 40)][..]
    } else if g.path.mode == 2 {
        &[(48, 40), (51, 43), (54, 43)][..]
    } else {
        &[(54, 43), (58, 46)][..]
    };
    let dots: Vec<_> = points
        .iter()
        .map(|&(a, b)| project(g, point(tile(a, b).unwrap())))
        .collect();
    if g.practice_road()
        && dots
            .iter()
            .any(|&(x, y)| !(226.0..=1260.).contains(&x) || !(199.0..=580.).contains(&y))
    {
        c.button([492., 540., 296., 39.], "Find road   /   G", Reset, false);
        return;
    }
    for (leg, w) in dots.windows(2).enumerate() {
        for j in 1..15 {
            let f = j as f32 / 15.;
            c.rect(
                [
                    w[0].0 * (1. - f) + w[1].0 * f - 2.,
                    w[0].1 * (1. - f) + w[1].1 * f - 2.,
                    4.,
                    4.,
                ],
                if leg == 0 && g.training.bend.is_some() && points.len() == 3 {
                    [0.2, 1., 0.5]
                } else {
                    GOLD
                },
            );
        }
    }
    for (i, (x, y)) in dots.into_iter().enumerate() {
        let middle = i == 1 && points.len() == 3;
        let color = if middle { [0.12, 0.94, 0.91] } else { GOLD };
        let r = [x - 17., y - 17., 34., 34.];
        c.panel(r, BG);
        if !middle {
            outline(c, r, pulse);
        }
        c.center(x, y - 10., 2, &(i + 1).to_string(), color);
    }
    if g.training.attempts >= 3 {
        c.button(
            [423., 540., 434., 39.],
            "Show and build this route",
            Mentor(Assist),
            false,
        );
    }
}
pub(super) fn context(g: &Meadow, c: &mut Canvas<Button>, i: usize) {
    if (6..=8).contains(&g.training.number) {
        advanced::context(g, c, i);
        return;
    }
    if g.training.number >= 9 {
        field::outcome(g, c, i);
        return;
    }
    match (g.training.number, i) {
        (1, 13) => note(
            c,
            "Your street is open",
            &format!(
                "{} homes    /    {} portions arrived at market",
                g.city.total.households, g.city.world.economy.received
            ),
        ),
        (2, 22) => note(
            c,
            "Homes and workplaces",
            "Halls and treehouses shelter families. Forges and markets offer jobs.",
        ),
        (3, 7) => {
            if let Some(person) = g.city.world.economy.residents.get(&1) {
                let members = g
                    .city
                    .world
                    .economy
                    .residents
                    .values()
                    .filter(|v| v.home == person.home)
                    .count();
                note(
                    c,
                    &format!("Rowan's household    /    {} residents", members),
                    "The new job pays into the same household budget.",
                );
            }
        }
        (4, 6) => foundations::bill(g, c),
        (5, 7 | 8) => {
            let lines = g.city.bonus_lines(tile(44, 45).unwrap());
            if let Some(rate) = lines.first() {
                note(
                    c,
                    &format!("{}    /    Healing cap +35%", rate),
                    "Look left for the design, staff and landscape contributions.",
                );
            }
        }
        (5, 2 | 3 | 10) => {
            ribbon::frame(c, [299., 185., 553., 108.]);
            for (j, style) in ["Human", "Dwarven", "Elven"].iter().enumerate() {
                let y = 196. + 31. * j as f32;
                c.text(316., y, 1, style, WHITE);
                c.text(
                    484.,
                    y,
                    1,
                    &g.city.bonus_preview(
                        j as u8 + 1,
                        if i == 10 { School } else { Clinic },
                        None,
                        None,
                    ),
                    GOLD,
                );
            }
        }
        (3, 4..=6) => note(
            c,
            "Rowan    Farm > Market       Sage    Market > Farm",
            "Both gained a preferred job within reach of home.",
        ),
        (4, 8) => {
            if let Some((f, m, k, before)) = g.training.shipment {
                if g.city.world.economy.received > before {
                    note(
                        c,
                        &format!("Delivered   /   Farm {f} to market {m}"),
                        &format!("{k} portions reached the stall. Check road upkeep next."),
                    );
                }
            }
        }
        _ => {}
    }
}
fn note(c: &mut Canvas<Button>, title: &str, detail: &str) {
    ribbon::frame(c, [312., 483., 590., 75.]);
    c.text(326., 495., 1, title, GOLD);
    c.text(326., 527., 0, detail, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(g: &mut Meadow, b: Button) {
        panel::draw(g);
        let ([x, y, w, h], _) = g.buttons.iter().find(|(_, a)| *a == b).unwrap();
        g.cursor = (*x + *w / 2., *y + *h / 2.);
        assert!(g.button() == Some(b));
        g.left_button(true);
        g.left_button(false);
    }
    #[test]
    fn apply_each_lesson() {
        for n in 1..=11 {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            assert!(g.begin_chapter(n, Default::default(), false));
            click(&mut g, Mentor(Volume));
            click(&mut g, Mentor(Rate));
            click(&mut g, Mentor(Replay));
            assert_eq!(g.access.bells.voice_label(), "100% 0.8x");
            while g.lesson.unwrap() + 1 < g.steps().len() {
                if n == 4 && g.lesson == Some(3) {
                    let a = tile(48, 40).unwrap();
                    let b = tile(54, 43).unwrap();
                    for _ in 0..3 {
                        g.lesson_road(a, b, vec![[9700, 8100], [10900, 8700]]);
                    }
                    assert_eq!(g.training.attempts, 3);
                    click(&mut g, Mentor(Assist));
                } else {
                    g.exercise_step();
                }
            }
            eprintln!(
                "chapter {n}, tick {}, people {}, receipts {}, shipment {:?}",
                g.city.world.ticks,
                g.city.total.people,
                g.city.world.economy.received,
                g.training.shipment
            );
            if n == 4 {
                let (_, _, _, before) = g.training.shipment.expect("observe cart");
                assert!(g.city.world.economy.received > before);
            }
            let answer = CHECKS[n as usize - 1].correct;
            click(&mut g, Mentor(Answer((answer + 1) % 3)));
            assert!(!g.training.progress.mastered);
            click(&mut g, Mentor(Answer(answer)));
            if let Some((a, b, _)) = g.field_plot() {
                assert!(g.training.practical);
                g.finish_lesson_stroke(a, b);
            }
            assert!(g.training.progress.mastered);
            if n == 2 {
                assert_eq!(g.city.world.lots[&tile(53, 45).unwrap()].kind, Commerce);
            }
            if n == 5 {
                assert_eq!(g.city.world.lots[&tile(51, 45).unwrap()].kind, School);
            }
            if n == 1 {
                assert_eq!(g.city.world.lots[&tile(45, 45).unwrap()].kind, Homes);
            }
        }
    }
}
