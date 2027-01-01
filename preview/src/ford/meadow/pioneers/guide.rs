use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(in crate::ford::meadow) enum Action {
    Fold,
    Read,
    Hide,
    Graduate(bool),
    Hint,
    Show,
    Jump(u8),
    Index(u8),
    Advance(bool),
    Find,
    Example,
    Return,
}
use Action::*;
use Button::Pioneer;
impl Meadow {
    pub(in crate::ford::meadow) fn settler_voice_visible(&self) -> bool {
        self.city
            .world
            .pioneers
            .is_some_and(|p| !p.hidden && !p.folded)
            && self.menu.example_return.is_none()
            && !self.menu_open()
            && !self.guide_graduation
            && self.guide_index.is_none()
            && !self.access.help
            && !self.access.immersive
            && !self.observing()
            && !matches!(self.tray, 6 | 8 | 9 | 11 | 15 | 30 | 36 | 44..=47)
    }
    pub(in crate::ford::meadow) fn prepare_settler_voice(&mut self) {
        if self.settler_voice_visible()
            && self.guide_read != self.city.world.pioneers.map(|p| p.chapter)
        {
            self.pioneer_action(Read);
        }
    }
    pub(in crate::ford::meadow) fn pioneer_action(&mut self, a: Action) {
        if a == Return {
            return self.return_from_example();
        }
        if a == Show {
            if let Some(p) = self.city.world.pioneers {
                self.show_topic(p.chapter);
            }
            return;
        }
        let Some(mut p) = self.city.world.pioneers else {
            return;
        };
        let n = p.chapter.clamp(1, 40);
        self.hud = true;
        self.guide_index = None;
        self.guide_read = None;
        let story = self.guide_story;
        if a != Read {
            self.guide_story = false;
        }
        match a {
            Read => {
                let l = if story {
                    super::story::page(self, p)
                } else {
                    lesson(self, p)
                };
                self.access.bells.read_lesson(format!(
                    "{}. {}. {}",
                    l.title,
                    if self.guide_hint { l.hint } else { l.text },
                    l.evidence
                ));
                self.guide_read = Some(n);
            }
            Graduate(keep) => {
                if !self.guide_graduation {
                    return;
                }
                self.guide_graduation = false;
                p.graduated = true;
                p.hidden = !keep;
                if !keep {
                    self.message =
                        "Your town is paused. Space resumes time. F1 opens the Field Guide.".into();
                }
            }
            Fold => p.folded = !p.folded,
            Hide => {
                p.hidden = true;
                self.message = "Guide hidden. Open the Field Guide with F1 to return.".into();
            }
            Hint => self.guide_hint = !self.guide_hint,
            Index(i) => {
                self.guide_index = Some(i.min(7));
                self.paused = true;
            }
            Jump(i) => {
                p.chapter = i.clamp(1, 40);
                self.guide_hint = false;
                p.folded = false;
            }
            Advance(credit) => {
                if credit && !lesson(self, p).done {
                    return;
                }
                if credit
                    && (15..40).contains(&n)
                    && !p.graduated
                    && super::graduation::established(&self.city)
                {
                    self.guide_graduation = true;
                    self.paused = true;
                }
                advance(&mut p, credit);
                self.guide_hint = false;
                if n == 40 {
                    self.guide_index = Some(7);
                    self.paused = true;
                    p.folded = false;
                }
            }
            Example => {
                if let Some(i) = lesson(self, p).visit {
                    self.example(i)
                }
                return;
            }
            Return | Show => return,
            Find => {
                self.guide_hint = false;
                self.guide_story = !story;
                if let Some(id) = p.founder.filter(|_| !story) {
                    if let Some(r) = self.city.world.economy.residents.get(&id) {
                        self.act(Button::Locate(r.home));
                    } else if let Some(r) = self.city.world.lineage.people.get(&id) {
                        self.act(Button::Locate(r.home));
                    } else if let Some(c) = &self.city.world.camp {
                        self.act(Button::Locate(c.site));
                    }
                }
            }
        }
        self.city.world.pioneers = Some(p);
    }
}
const STAGES: [&str; 8] = [
    "Arrival",
    "Survival",
    "Homestead",
    "Village",
    "Town",
    "Economy",
    "Region",
    "Legacy",
];
fn index(c: &mut Canvas<Button>, p: PioneerRecord, i: u8) {
    let area = [366., 62., 548., 480.];
    c.buttons.push((area, Button::Ignore));
    c.panel(area, BG);
    c.fitted(
        383.,
        77.,
        510.,
        1,
        &format!("{}    /    Choose a lesson", STAGES[i as usize]),
        GOLD,
    );
    for (j, name) in STAGES.iter().enumerate() {
        c.button(
            [
                382. + (j % 4) as f32 * 130.,
                110. + (j / 4) as f32 * 37.,
                125.,
                34.,
            ],
            name,
            Pioneer(Index(j as u8)),
            i == j as u8,
        );
    }
    c.button([741., 484., 157., 35.], "Hide guide", Pioneer(Hide), false);
    let (tools, problem, response, target) = [
        (
            "Inspect the camp / Space pauses time",
            "No food showing in camp?",
            "Check packed meals. Give the adults time to unload.",
            2,
        ),
        (
            "Inspect stores / Watch the first dawn",
            "Harvest failed?",
            "Keep seed for planting. Check wild food and stored portions.",
            7,
        ),
        (
            "Road and Zone / Connect a home to a shop",
            "Missing supplier?",
            "Trace the delivery back to its farm and check road access.",
            15,
        ),
        (
            "People / Open a resident's journal",
            "No wages coming in?",
            "Find a funded job before counting on a family's next payday.",
            18,
        ),
        (
            "Inspect / Compare floors and household size",
            "Too crowded to wait for an expansion?",
            "Check available beds and zone a larger plot nearby.",
            19,
        ),
        (
            "Treasury / Compare income with ongoing costs",
            "No horse for a journey?",
            "Check fodder, available animals and the coach yard.",
            28,
        ),
        (
            "Map / Inspect both ends of a trade route",
            "Imports stopped?",
            "Check the border roads and the other town's surplus.",
            32,
        ),
        (
            "Council and History / Read the household records",
            "Recovery stalled?",
            "Trace blocked food deliveries and check the next meal.",
            30,
        ),
    ][i as usize];
    c.fitted(382., 401., 512., 0, tools, GOLD);
    c.fitted(382., 425., 512., 0, problem, WHITE);
    c.fitted(382., 447., 512., 0, response, SOFT);
    c.button(
        [382., 484., 170., 35.],
        "Show solution",
        Pioneer(Jump(target)),
        false,
    );
    for j in 0..5 {
        let n = i * 5 + j + 1;
        let bit = 1u64 << (n - 1);
        let state = if p.completed & bit != 0 {
            "Done"
        } else if p.skipped & bit != 0 {
            "Skipped"
        } else {
            "Open"
        };
        let t = match n {
            1..=10 => [
                "Meet the first settlers",
                "What did they bring?",
                "Read the campsite",
                "Water, fuel and supper",
                "The first night",
                "From tents to cabins",
                "Wild food and seed",
                "Feed the animals",
                "Make and mend",
                "Prepare for winter",
            ][(n - 1) as usize],
            11..=30 => street::title(n),
            _ => realm::title(n),
        };
        c.button(
            [382., 190. + j as f32 * 41., 516., 38.],
            &format!("{t}   /   {state}"),
            Pioneer(Jump(n)),
            n == p.chapter,
        );
    }
    c.button(
        [558., 484., 177., 35.],
        "Return to town",
        Pioneer(Jump(p.chapter)),
        false,
    );
}
pub(in crate::ford::meadow) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if g.menu.example_return.is_some() {
        c.button(
            [488., 55., 304., 36.],
            "Return to your town   /   Esc",
            Pioneer(Return),
            true,
        );
        return;
    }
    let Some(p) = g.city.world.pioneers else {
        return;
    };
    if p.hidden
        || g.access.help
        || g.access.immersive
        || g.observing()
        || matches!(g.tray, 6 | 8 | 9 | 11 | 15 | 30 | 36 | 44..=47)
    {
        return;
    }
    let n = p.chapter.clamp(1, 40);
    if g.guide_graduation {
        return super::graduation::draw(c);
    }
    if let Some(i) = g.guide_index {
        return index(c, p, i);
    }
    if p.folded {
        c.button(
            [530., 54., 220., 33.],
            &format!("Guide   /   {}", STAGES[((n - 1) / 5) as usize]),
            Pioneer(Fold),
            false,
        );
        return;
    }
    let l = if g.guide_story {
        super::story::page(g, p)
    } else {
        lesson(g, p)
    };
    let body = if g.guide_hint { &l.hint } else { &l.text };
    let mut lines = vec![String::new()];
    for word in body.split_whitespace() {
        let last = lines.last_mut().unwrap();
        if width(0, last) + width(0, word) + 6. > 526. {
            lines.push(word.to_owned());
        } else {
            if !last.is_empty() {
                last.push(' ')
            }
            last.push_str(word);
        }
    }
    let y = 149. + lines.len() as f32 * 19.;
    let area = [360., 53., 560., y - 10.];
    c.buttons.push((area, Button::Ignore));
    c.panel(area, BG);
    if cfg!(windows) {
        c.button([643., 59., 71., 29.], "Replay", Pioneer(Read), false);
    }
    c.fitted(375., 65., 263., 0, STAGES[((n - 1) / 5) as usize], GOLD);
    c.fitted(375., 89., 526., 1, l.title, WHITE);
    c.button([830., 59., 77., 29.], "Fold", Pioneer(Fold), false);
    for (i, line) in lines.iter().enumerate() {
        c.fitted(375., 117. + 19. * i as f32, 526., 0, line, WHITE)
    }
    c.fitted(
        375.,
        y - 25.,
        526.,
        0,
        &l.evidence,
        if l.done { GOLD } else { SOFT },
    );
    if g.guide_story {
        c.button(
            [374., y, 532., 34.],
            "Return to lesson",
            Pioneer(Find),
            true,
        );
        return;
    }
    for (x, w, s, a) in [
        (374., 108., "Show me", Show),
        (486., 102., "Stages", Index((n - 1) / 5)),
        (
            592.,
            85.,
            if g.guide_hint { "Lesson" } else { "Hint" },
            Hint,
        ),
        (
            802.,
            104.,
            if !l.done {
                "Skip"
            } else if n == 40 {
                "Finish"
            } else {
                "Next"
            },
            Advance(l.done),
        ),
    ] {
        c.button([x, y, w, 34.], s, Pioneer(a), a == Advance(true));
    }
    if l.visit.is_some() {
        c.button([681., y, 117., 34.], "Example", Pioneer(Example), false);
    }
    if p.founder.is_some() {
        c.button([718., 59., 108., 29.], "Founder", Pioneer(Find), false);
    }
}
#[test]
fn every_chapter_and_stage_can_be_opened() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.city.world.pioneers = Some(PioneerRecord {
        chapter: 1,
        ..Default::default()
    });
    for n in 1..=40 {
        g.act(Pioneer(Index((n - 1) / 5)));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|b| b.1 == Pioneer(Jump(n))));
        g.act(Pioneer(Jump(n)));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|b| b.1 == Pioneer(Hint)));
        g.act(Pioneer(Hint));
        panel::draw(&mut g);
    }
    assert_eq!(g.city.world.pioneers.unwrap().completed, 0);
}
