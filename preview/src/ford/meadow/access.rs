//! Keyboard controls and repeatable first steps. All hit targets use Canvas coordinates.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
#[path = "advice.rs"]
mod alerts;
mod athletics;
mod field;
use observer_sim::meadow::sports::Sport;
use Action::*;
use Button::Access;

#[derive(Default)]
pub(super) struct Menu {
    pub(super) help: bool,
    topic: usize,
    controls: bool,
    examples: bool,
    pub(super) gray: bool,
    pub(super) large: bool,
    pub(super) immersive: bool,
    log_open: bool,
    sports_open: bool,
    money: Option<usize>,
    practice: Option<Sport>,
    german: bool,
    pub(super) bells: bells::Bells,
    pub(super) still: bool,
    pub(super) focus: Option<Button>,
    advisor: alerts::Advisor,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Field(field::Op),
    Captions,
    MoneyGuide(usize),
    CouncilPlan(observer_sim::meadow::needs::Plan),
    Sports,
    Train(Sport),
    EndPractice,
    Guide,
    Advice(alerts::Command),
    Lessons,
    ReviewTown,
    Mono,
    Lens,
    Hide,
    Starter,
    Language,
    Sound,
    Still,
}

impl Menu {
    pub(super) fn initial() -> Self {
        Self {
            bells: bells::Bells::initial(),
            ..Self::default()
        }
    }
}
impl Meadow {
    pub(super) fn capture_advisor(&mut self) {
        self.access_action(Advice(alerts::Command::Open));
    }
    pub(super) fn open_field_topic(&mut self, n: usize) {
        if !self.access.help {
            self.access_action(Guide)
        }
        self.access.topic = n.min(13);
        self.access.controls = false;
        self.access.examples = false;
        self.access.focus = None;
        self.hud = true;
    }
    pub(super) fn access_action(&mut self, a: Action) {
        self.hud = true;
        self.mark = true;
        self.stroke = None;
        match a {
            Field(o) => self.field_act(o),
            CouncilPlan(plan) => {
                use observer_sim::meadow::{briefing::Remedy, needs::Plan};
                let Some(a) = self
                    .city
                    .briefing()
                    .into_iter()
                    .find(|a| a.row.action == plan)
                else {
                    return;
                };
                let b = match a.remedy {
                    Remedy::Hire => Button::Tray(19),
                    Remedy::Restock | Remedy::Relief => {
                        Button::Lantern(lantern::Command::Page(lantern::Tab::Food))
                    }
                    Remedy::Funding => Button::Tray(6),
                    Remedy::Repair | Remedy::Prioritize => {
                        let target = match plan {
                            Plan::Zone(k) => self.city.world.lots.iter().find_map(|(&id, l)| {
                                (l.kind == k
                                    && if a.remedy == Remedy::Repair {
                                        self.city.disaster_work(id).is_some()
                                    } else {
                                        l.progress > 0 && !l.built()
                                    })
                                .then_some(id)
                            }),
                            _ => None,
                        };
                        target.map_or(Button::Tool(Inspect), Button::Locate)
                    }
                    Remedy::Route => Button::Tool(Road),
                    _ => match plan {
                        Plan::Zone(k) => Button::Tool(k),
                        Plan::Castle(k) => Button::Estate(k),
                        Plan::Service(k) => Button::Facility(k),
                    },
                };
                self.access.focus = None;
                self.act(b);
            }
            MoneyGuide(n) => {
                self.access.money = (n < 12).then_some(n);
                self.access.focus = None;
            }
            Sports => {
                self.access.sports_open = !self.access.sports_open;
                self.access.help = true;
                self.access.log_open = false;
                self.access.focus = None;
            }
            Train(_) | EndPractice => {
                self.access.sports_open = false;
                self.access.help = false;
                self.access.focus = None;
                self.access.practice = if let Train(sport) = a {
                    self.act(Button::Tool(Inspect));
                    Some(sport)
                } else {
                    if self
                        .access
                        .practice
                        .is_some_and(|s| self.facility == Some(s.kind()))
                    {
                        self.act(Button::Tool(Inspect));
                    }
                    None
                };
            }
            Advice(cmd) => self.advisor_action(cmd),
            ReviewTown => {
                self.access.practice = None;
                self.access.help = false;
                self.access.focus = None;
                self.guide_choices();
            }
            Lessons => {
                self.access.practice = None;
                self.access.help = false;
                self.access.focus = None;
                self.access.advisor.open = false;
                self.access.help = true;
                self.open_chapters();
            }
            Captions => {
                self.access.log_open = !self.access.log_open;
                self.access.focus = None;
            }
            Guide => {
                self.access.controls = false;
                self.access.examples = false;
                self.access.money = None;
                self.access.sports_open = false;
                self.access.log_open = false;
                self.access.advisor.open = false;
                self.access.help = !self.access.help;
                self.access.immersive = false;
                self.access.focus = None;
            }
            Hide => {
                self.access.advisor.open = false;
                self.access.immersive = !self.access.immersive;
                self.access.help = false;
                self.access.focus = None;
            }
            Sound => self.access.bells.cycle(),
            Still => self.access.still = !self.access.still,
            Mono => self.access.gray = !self.access.gray,
            Lens => self.access.large = !self.access.large,
            Language => self.access.german = !self.access.german,
            Starter if self.city.world.camp.is_some() || self.city.world.pioneers.is_some() => {
                self.access.help = false;
                self.access.focus = None;
                self.access.practice = None;
                self.tray = 0;
                self.paused = true;
                let p = self.city.world.pioneers.get_or_insert(PioneerRecord {
                    chapter: 1,
                    ..Default::default()
                });
                p.hidden = false;
                p.folded = false;
                self.guide_index = Some((p.chapter.clamp(1, 40) - 1) / 5);
            }
            Starter => {
                let start = tile(44, 46).unwrap();
                match self.city.author(creator::Action::Village, start, start) {
                    Ok(_) => {
                        self.access.help = false;
                        self.access.focus = None;
                        self.act(Button::Tool(Inspect));
                        self.flight = Default::default();
                        self.layer = 0;
                        self.camera = home();
                        self.zoom = self.camera.radius;
                        self.paused = false;
                        self.message =
                            "Village started. Watch food reach the market. Add a clinic and school as revenue grows."
                                .into();
                        self.refresh()
                    }
                    Err(e) => {
                        self.message = e;
                        self.access.help = false;
                        self.access.focus = None;
                    }
                }
            }
        }
    }
    pub(super) fn access_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if self.in_district {
            return false;
        }
        let action = match key {
            F1 => Guide,
            KeyV => Hide,
            KeyG if self.access.help => Mono,
            ArrowLeft | ArrowRight | ArrowUp | ArrowDown
                if !self.access.help
                    && self.access.focus.is_none()
                    && self.menu.translate(key) != Some(key) =>
            {
                return false
            }
            F10 => Lens,
            Escape if self.access.help && self.access.advisor.open => Advice(alerts::Command::Back),
            Escape if self.access.help && self.access.money.is_some() => MoneyGuide(12),
            Escape if self.access.help && self.access.sports_open => Sports,
            Escape if self.access.help && self.access.log_open => Captions,
            Escape if self.access.help && self.access.examples => Field(field::Op::Examples),
            Escape if self.access.help && self.access.controls => Field(field::Op::Controls),
            Escape if self.access.help => Guide,
            Escape if self.access.immersive => Hide,
            Escape if self.access.focus.is_some() => {
                self.access.focus = None;
                self.hud = true;
                return true;
            }
            Tab | ArrowLeft | ArrowRight | ArrowUp | ArrowDown => {
                let mut options = self
                    .buttons
                    .iter()
                    .filter_map(|(_, a)| (*a != Button::Ignore).then_some(*a))
                    .collect::<Vec<_>>();
                let mut seen = Vec::new();
                options.retain(|&a| {
                    if seen.contains(&a) {
                        false
                    } else {
                        seen.push(a);
                        true
                    }
                });
                if matches!(key, ArrowLeft | ArrowUp) || (key == Tab && self.shift) {
                    options.reverse()
                }
                self.access.focus = options
                    .iter()
                    .position(|&a| Some(a) == self.access.focus)
                    .and_then(|i| options.get(i + 1))
                    .or(options.first())
                    .copied();
                self.hud = true;
                return true;
            }
            Enter | NumpadEnter => {
                if let Some(button) = self
                    .access
                    .focus
                    .filter(|b| self.buttons.iter().any(|(_, a)| a == b))
                {
                    self.act(button);
                    return true;
                }
                return self.access.help || self.access.immersive;
            }
            Space if self.access.immersive => {
                self.act(Button::Play);
                return true;
            }
            _ => {
                self.access.focus = None;
                self.hud = true;
                return self.access.help || self.access.immersive;
            }
        };
        self.access_action(action);
        true
    }
}

const GUIDE: [(&str, &str); 8] = [
    (
        "Start a village in the central clearing. Time starts automatically.",
        "Im Zentrum ein Dorf anlegen. Die Zeit startet automatisch.",
    ),
    (
        "Or draw a road with 1 and paint homes beside it with 3.",
        "Oder mit 1 eine Strasse ziehen und mit 3 Wohnraum markieren.",
    ),
    ("Camera controls", "Kamerasteuerung"),
    (
        "Move with W, A, S, D or drag with the right mouse button.",
        "W, A, S, D oder rechte Maustaste ziehen zum Bewegen.",
    ),
    (
        "Zoom with the wheel or + and -. Turn with Q, E or middle drag.",
        "Mausrad oder + und - zoomen. Q, E oder mittlere Taste drehen.",
    ),
    (
        "G resets the view. Double-click a building to focus.",
        "G setzt die Ansicht zurueck. Doppelklick zeigt das Haus.",
    ),
    (
        "R raises, F lowers. Home returns to the surface.",
        "R hoch, F tief. Pos1 zur Oberflaeche.",
    ),
    (
        "Tab or arrows move focus. Enter selects. Esc returns.",
        "Tab oder Pfeile navigieren. Enter waehlt. Esc zurueck.",
    ),
];
const ACTIONS: [(&str, &str, Action); 10] = [
    ("Start village", "Dorf anlegen", Starter),
    ("G   Grayscale", "G   Graustufen", Mono),
    ("F10   Magnifier", "F10   Lupe", Lens),
    ("V   Hide HUD", "V   Ansicht", Hide),
    ("Guide in German", "Anleitung auf Englisch", Language),
    ("F11 Audio", "F11 Ton", Sound),
    ("Static captions", "Feste Hinweise", Still),
    ("Practice towns", "Lernkapitel", Lessons),
    (
        "Advisor and history",
        "Berater und Verlauf",
        Advice(alerts::Command::Open),
    ),
    ("F1   Close", "F1   Schliessen", Guide),
];
const TIPS: [(&str, &str); 7] = [
    (
        "1 Road, 3 Homes beside it. Space starts construction.",
        "1 Strasse, 3 Wohnraum daneben. Leertaste startet den Bau.",
    ),
    (
        "Connect a 4 by 4 farm with 6. Allow road frontage.",
        "Mit 6 einen Hof 4 mal 4 direkt an der Strasse anlegen.",
    ),
    (
        "Use 4 for roadside shops. Connect homes to markets.",
        "Mit 4 Laeden an der Strasse mit Wohnraum verbinden.",
    ),
    (
        "L > Food > Last shortage shows who missed dinner.",
        "L > Food > Last shortage zeigt betroffene Haushalte.",
    ),
    (
        "Deliveries underway. L > Food tracks the next meal.",
        "Lieferung unterwegs. L > Food zeigt die Mahlzeit.",
    ),
    (
        "Food arrived. Press O to review your goals.",
        "Essen geliefert. O zeigt Ziele.",
    ),
    (
        "B opens Treasury. Pay overdue expenses before expanding.",
        "B zeigt die Kasse. Erst offene Rechnungen zahlen.",
    ),
];
fn advice(city: &City) -> usize {
    let e = &city.world.economy;
    if city.total.people == 0 {
        return 0;
    }
    if e.relief.missed > 0 {
        return 3;
    }
    if city.world.finance.arrears > 0 {
        return 6;
    }
    if city.total.staffed[Farms.service().unwrap()] == 0 && e.relief.imported == 0 {
        return 1;
    }
    if city.total.staffed[Commerce.service().unwrap()] == 0 {
        return 2;
    }
    if e.received == 0 && e.relief.imported == 0 {
        return 4;
    }
    5
}
fn guide(c: &mut Canvas<Button>, g: &Meadow) {
    let m = &g.access;
    c.buttons.clear();
    c.buttons
        .push(([-4096., -4096., 8192., 8192.], Button::Ignore));
    if m.advisor.open {
        alerts::review(c, g);
        return;
    }
    if !m.controls && !m.sports_open && !m.log_open && m.money.is_none() {
        return field::draw(c, g);
    }
    c.panel([252., 115., 776., 551.], BG);
    c.rect([252., 115., 776., 3.], GOLD);
    if let Some(selected) = m.money {
        let topics = [
            (
                "Treasury",
                "Subtract daily expenses from income. Construction is separate.",
            ),
            (
                "Midnight",
                "Compare current homes with the last settlement in Development.",
            ),
            (
                "Early losses",
                "Check cash and unpaid expenses before waiting for more settlements.",
            ),
            (
                "Growth",
                "New homes can bring workers, revenue and new service expenses.",
            ),
            (
                "Licenses",
                "Shops and industry need seven trading days, profits and cash reserves.",
            ),
            (
                "Income",
                "Select Income opportunities and choose a source for next steps.",
            ),
            (
                "Payroll",
                "Expenses lists base staffing costs. Actual wages reflect funding.",
            ),
            (
                "Tourism",
                "Connect staffed attractions and shops. Visitors need open trade.",
            ),
            (
                "Sports",
                "Inspect an arena after a match for the gate, sponsors and crowd.",
            ),
            (
                "Trade",
                "Review exports and regional sales. Exchanges need staff and orders.",
            ),
            (
                "Rent",
                "Inspect an eligible home, then open Leases. Rent uses family savings.",
            ),
            (
                "Recovery",
                "Check for a tax strike and overdue expenses. Review Bank & property.",
            ),
        ];
        c.text(280., 145., 2, "Treasury lessons", GOLD);
        for (i, (title, _)) in topics.iter().enumerate() {
            c.button(
                [
                    280. + (i % 3) as f32 * 243.,
                    193. + (i / 3) as f32 * 60.,
                    231.,
                    49.,
                ],
                title,
                Access(MoneyGuide(i)),
                selected == i,
            );
        }
        c.fitted(281., 463., 713., 1, topics[selected].1, WHITE);
        let f = &g.city.world.finance;
        c.fitted(
            281.,
            510.,
            713.,
            0,
            &format!(
                "Your last settlement    Income {}    Expenses {}    Net {:+}",
                f.revenue, f.spending, f.net
            ),
            GOLD,
        );
        c.button(
            [280., 586., 310., 45.],
            "Back to guide",
            Access(MoneyGuide(12)),
            false,
        );
        c.button([640., 586., 340., 45.], "Close guide", Access(Guide), false);
        return;
    }
    if m.sports_open {
        athletics::choices(c, g);
        return;
    }
    c.fitted(
        274.,
        144.,
        128.,
        2,
        if g.training.can_review {
            if m.german {
                "Stadtleitfaden"
            } else {
                "Town guide"
            }
        } else if m.german {
            "Erste Schritte"
        } else {
            "First steps"
        },
        GOLD,
    );
    if m.log_open {
        c.button(
            [792., 130., 205., 40.],
            if m.german { "Zurueck" } else { "Back to guide" },
            Access(Captions),
            false,
        );
        c.text(
            287.,
            200.,
            2,
            if m.german {
                "Letzte Signale"
            } else {
                "Recent sound captions"
            },
            WHITE,
        );
        if m.bells.log.is_empty() {
            c.text(
                287.,
                254.,
                1,
                if m.german {
                    "Noch keine Signale"
                } else {
                    "No town bells yet. Captions work with sound off."
                },
                SOFT,
            );
        }
        for (i, (day, line)) in m.bells.log.iter().enumerate() {
            let y = 248. + i as f32 * 40.;
            c.text(287., y, 1, &format!("Day {day}"), GOLD);
            c.text(395., y, 1, line, WHITE);
        }
        c.button(
            [287., 590., 345., 46.],
            &format!("F11  /  {}", m.bells.label()),
            Access(Sound),
            m.bells.level > 0,
        );
        c.button(
            [648., 590., 345., 46.],
            if m.german {
                "F1 Schliessen"
            } else {
                "F1 Close"
            },
            Access(Guide),
            false,
        );
        return;
    }
    let mut lines = GUIDE;
    lines[1] = TIPS[advice(&g.city)];
    if g.city.total.people > 0 {
        lines[0] = (
            "Your settlement    /    Suggested next step",
            "Deine Siedlung    /    Naechster Schritt",
        );
    }
    for (i, (en, de)) in lines.iter().enumerate() {
        c.text(
            287.,
            178. + i as f32 * 25.,
            2,
            if m.german { de } else { en },
            if i == 2 {
                GOLD
            } else if i == 7 {
                SOFT
            } else {
                WHITE
            },
        );
    }
    for (i, (en, de, a)) in ACTIONS.iter().enumerate() {
        let on = matches!(a, Mono) && m.gray
            || matches!(a, Lens) && m.large
            || matches!(a, Sound) && m.bells.level > 0
            || matches!(a, Still) && m.still;
        let name = if m.german { *de } else { *en };
        let label =
            if *a == Starter && (g.city.world.camp.is_some() || g.city.world.pioneers.is_some()) {
                if m.german {
                    "Siedlerhilfe".to_owned()
                } else {
                    "Settler guide".to_owned()
                }
            } else if *a == Sound {
                let level = if m.bells.unavailable {
                    if m.german {
                        "Fehler"
                    } else {
                        "unavailable"
                    }
                } else {
                    [["off", "soft", "clear"], ["aus", "leise", "klar"]][usize::from(m.german)]
                        [m.bells.level as usize]
                };
                format!("{name}   {level}")
            } else if matches!(a, Mono | Lens | Still) {
                let status = if m.german {
                    ["aus", "an"]
                } else {
                    ["off", "on"]
                };
                format!("{name}   {}", status[usize::from(on)])
            } else {
                name.to_owned()
            };
        c.button(
            [
                287. + (i % 2) as f32 * 361.,
                388. + (i / 2) as f32 * 52.,
                345.,
                46.,
            ],
            &label,
            Access(*a),
            on,
        )
    }
    c.button(
        [792., 130., 205., 40.],
        if m.german { "Signale" } else { "Caption log" },
        Access(Captions),
        false,
    );
    c.button(
        [592., 130., 96., 40.],
        "Treasury",
        Access(MoneyGuide(0)),
        false,
    );
    c.button(
        [694., 130., 90., 40.],
        if m.german {
            "Sportlektionen"
        } else {
            "Sports lessons"
        },
        Access(Sports),
        false,
    );
    if g.training.can_review {
        c.button(
            [409., 130., 174., 40.],
            if m.german {
                "Stadtlektionen"
            } else {
                "Town tutorials"
            },
            Access(ReviewTown),
            false,
        );
    }
    // Keep Shift+Tab from the first control a direct route to Close.
    if let Some(index) = c.buttons.iter().position(|(_, b)| *b == Access(Guide)) {
        c.buttons[index..].rotate_left(1);
    }
}
fn outline(c: &mut Canvas<Button>, [x, y, w, h]: [f32; 4]) {
    for r in [
        [x, y, w, 3.],
        [x, y + h - 3., w, 3.],
        [x, y, 3., h],
        [x + w - 3., y, 3., h],
    ] {
        c.rect(r, WHITE)
    }
}

// Canvas emits six vertices per axis-aligned rectangle. Replay the intersection
// of these rectangles and the lens at twice their original size.
fn magnify(c: &mut Canvas<Button>, g: &Meadow, (x, y): (f32, f32)) {
    let sx = 2. * g.scale() / g.size.0 as f32;
    let sy = 2. * g.scale() / g.size.1 as f32;
    let left = (x - 236.).clamp(0., 808.);
    let top = (y - 33.).clamp(0., 654.);
    let dest = if y < 360. { 475. } else { 112. };
    let end = c.mesh.len();
    c.panel([164., dest - 4., 952., 140.], BG);
    for i in (0..end).step_by(6) {
        let p = c.mesh[i];
        let q = c.mesh[i + 5];
        let x0 = (640. + p[0] / sx - left).max(0.);
        let y0 = (360. - p[1] / sy - top).max(0.);
        let x1 = (640. + q[0] / sx - left).min(472.);
        let y1 = (360. - q[1] / sy - top).min(66.);
        if x0 < x1 && y0 < y1 {
            c.rect(
                [
                    168. + x0 * 2.,
                    dest + y0 * 2.,
                    (x1 - x0) * 2.,
                    (y1 - y0) * 2.,
                ],
                [-4. - p[3], p[4], p[5]],
            );
        }
    }
    outline(c, [164., dest - 4., 952., 140.]);
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let m = &g.access;
    if !m.help && !m.immersive && ribbon::standard(g) {
        alerts::toast(c, g);
        if let Some(sport) = m.practice {
            athletics::coach(c, g, sport);
        }
        if let Some(text) = m.bells.caption() {
            let width = super::super::ui::width(0, text) + 40.;
            let left = 640. - width * 0.5;
            c.panel([left, 574., width, 31.], BG);
            c.center(640., 580., 0, text, WHITE);
            if !m.still {
                c.rect([left, 602., width * m.bells.remaining / 4., 3.], GOLD);
            }
        }
    }
    if m.immersive {
        c.buttons.clear();
        c.mesh.clear();
        if g.ride.is_some() {
            c.panel([18., 16., 685., 39.], [0.027, 0.035, 0.048]);
            c.text(
                28.,
                26.,
                0,
                "Arrows choose the next turn    Space stops or starts    Click to leave",
                super::super::ui::WHITE,
            );
        }
        c.button(
            [1000., 16., 255., 39.],
            "V  /  Esc   Return",
            Access(Hide),
            false,
        );
    } else if m.help {
        c.mesh.clear();
        guide(c, g)
    }
    let mut xy = g.cursor;
    if let Some((r, _)) = c.buttons.iter().find(|(_, b)| Some(*b) == m.focus).copied() {
        outline(c, r);
        xy = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    }
    if m.large && !m.immersive {
        magnify(c, g, xy)
    }
    if m.gray {
        for p in &mut c.mesh {
            let l = (-4. - p[3]) * 0.2126 + p[4] * 0.7152 + p[5] * 0.0722;
            p[3] = -4. - l;
            p[4] = l;
            p[5] = l;
        }
    }
}

#[test]
fn localized_guide_fits() {
    fn width(font: usize, text: &str) -> f32 {
        let mut c = Canvas::<Button>::new(1., 1.);
        c.text(640., 360., font, text, WHITE);
        c.mesh.iter().map(|p| p[0]).fold(0., f32::max)
    }
    for (en, de) in GUIDE.into_iter().chain(TIPS) {
        for s in [en, de] {
            assert!(width(2, s) <= 706., "{s}")
        }
    }
    for (en, de, _) in ACTIONS {
        for s in [en, de] {
            assert!(width(2, s) <= 320., "{s}")
        }
    }
}

#[test]
fn silent_keyboard_opening() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    assert!(!g.access_key(KeyCode::KeyG));
    g.access_action(Guide);
    for i in 0..12 {
        g.access_action(MoneyGuide(i));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| *b == Access(MoneyGuide(12))));
    }
    assert!(g.access_key(KeyCode::Escape));
    g.access_action(Captions);
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| *b == Access(Sound)));
    assert!(g.access_key(KeyCode::Escape));
    assert!(g.access.help && !g.access.log_open);
    g.access_action(Guide);
    for k in [KeyCode::F1, KeyCode::KeyG, KeyCode::F10, KeyCode::Tab] {
        assert!(g.access_key(k));
        let mesh = panel::draw(&mut g);
        if g.access.gray {
            assert!(mesh.iter().all(|p| (p[4] - p[5]).abs() < 0.00001))
        }
    }
    assert!(g.access.focus == Some(Access(Field(field::Op::Select(0)))));
    g.access_action(Field(field::Op::Controls));
    panel::draw(&mut g);
    g.access_key(KeyCode::Tab);
    assert!(g.access.focus == Some(Access(Starter)));
    g.shift = true;
    assert!(g.access_key(KeyCode::Tab));
    assert!(g.access.focus == Some(Access(Guide)));
    g.shift = false;
    assert!(g.access_key(KeyCode::ArrowRight));
    assert!(g.access.focus == Some(Access(Starter)));
    assert!(g.access_key(KeyCode::Enter));
    assert!(!g.paused);
    for _ in 0..90 {
        g.tick(1.)
    }
    assert!(!g.city.world.economy.residents.is_empty());
    assert!(g.access_key(KeyCode::KeyV));
    panel::draw(&mut g);
    assert_eq!(g.buttons.len(), 1);
    assert!(g.access_key(KeyCode::Escape));
    assert!(!g.access.immersive);
    assert!(g.access_key(KeyCode::F1));
    assert!(g.access.help);
}

#[test]
fn first_steps_track_food_and_repair() {
    let mut c = City::new(73, [36, 12, 16, 30, 24]);
    assert_eq!(advice(&c), 0);
    for (k, x, z, u, v) in [
        (Road, 34, 48, 61, 48),
        (Homes, 35, 49, 41, 50),
        (Commerce, 36, 46, 39, 47),
        (Industry, 42, 47, 44, 47),
        (Farms, 55, 44, 60, 47),
    ] {
        c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
    }
    for _ in 0..1152 {
        c.step();
    }
    assert_eq!(advice(&c), 5);
    let cut = tile(49, 48).unwrap();
    c.edit(cut, cut, Erase);
    for _ in 0..1536 {
        c.step();
    }
    assert_eq!(advice(&c), 3);
    c.edit(cut, cut, Road);
    for _ in 0..768 {
        c.step();
    }
    assert_eq!(advice(&c), 5);
    assert!(!c.world.finance.unlimited);
}
