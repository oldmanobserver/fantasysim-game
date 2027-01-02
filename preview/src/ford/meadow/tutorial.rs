//! A guided opening uses the normal city, tools, prices and clock.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use Button::*;
mod advanced;
mod coach;
mod course;
pub(super) use coach::Coach;
mod camera;
pub(super) use camera::ViewStep;
mod bookmark;
mod expansion;
mod field;
mod foundations;
mod journey;
mod journey_voice;
mod missions;
mod narration;
mod settlement;
const ARRIVAL: &str =
    "Two families have arrived in Alder Vale. Help them build a street for their first homes.";
type Step = (Task, &'static str, &'static str);
pub(super) const MAIN_VOICE: usize = REPORT_START + REPORT_AUDIO.len();
pub(super) use course::{Progress, Training, TITLES};
pub(super) fn duration(i: usize) -> f32 {
    (clip(i).len() as f32 / 12000. - 0.09).max(0.)
}
const REPORT_START: usize = CLIPS.len() + narration::TRACKS.len();
const REPORT_AUDIO: &[&[u8]] = &[
    include_bytes!("voice/500.mp3"),
    include_bytes!("voice/501.mp3"),
    include_bytes!("voice/502.mp3"),
    include_bytes!("voice/503.mp3"),
    include_bytes!("voice/504.mp3"),
    include_bytes!("voice/505.mp3"),
];

pub(super) const ARRIVAL_VOICE: usize =
    MAIN_VOICE + settlement::VOICE.len() + journey_voice::AUDIO.len();
pub(super) fn clip(i: usize) -> &'static [u8] {
    if i == ARRIVAL_VOICE {
        return include_bytes!("voice/699.mp3");
    }
    if i >= MAIN_VOICE + settlement::VOICE.len() {
        journey_voice::AUDIO[i - MAIN_VOICE - settlement::VOICE.len()]
    } else if i >= MAIN_VOICE {
        settlement::VOICE[i - MAIN_VOICE]
    } else if i >= REPORT_START {
        REPORT_AUDIO[i - REPORT_START]
    } else if i < CLIPS.len() {
        CLIPS[i]
    } else {
        narration::TRACKS[i - CLIPS.len()]
    }
}
#[derive(Clone, Copy)]
enum Task {
    Choose(Button),
    Paint(i32, i32, i32, i32),
    Wait,
    Run(u8),
}
use Task::*;
const STEPS: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road on the bottom bar",
        "A road gives families, farms and shops a shared route.",
    ),
    (
        Choose(Tool(Road)),
        "Choose Dirt on the left",
        "Dirt roads cost two crowns per tile. Water crossings form bridges.",
    ),
    (
        Paint(43, 46, 58, 46),
        "Drag along the gold road",
        "Hold the left mouse button at one end. Drag to the other and release.",
    ),
    (
        Choose(Tray(2)),
        "Open Zone",
        "Mark land and let residents build. Keep the river clear for boats.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "Private homes need a road. Leave space nearby for jobs and food.",
    ),
    (
        Choose(Zone(zoning::Action::NextGroup)),
        "Cycle Everyone to Human",
        "Click Everyone. Gold shows who can move into the next plots.",
    ),
    (
        Paint(43, 47, 44, 49),
        "Drag across the cottage sites",
        "The Human preset reserves these plots for cottages.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Reset the brush with Open",
        "Open changes the next zone. The cottages keep their rules.",
    ),
    (
        Choose(Zone(zoning::Action::Race(1))),
        "Turn off Human",
        "Gold means allowed. Only dwarves and elves can move in here.",
    ),
    (
        Paint(45, 47, 50, 49),
        "Drag across the housing plots",
        "Each hall and great tree gets its own plot on this street.",
    ),
    (
        Choose(Tool(Farms)),
        "Choose Farms",
        "Farmers take food home. Neighbors can buy at the farm.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Open the farm to everyone",
        "Choose Open. Any community can run the farm.",
    ),
    (
        Paint(51, 47, 54, 50),
        "Drag across the farmland",
        "Broad plots give crops and animals room to grow.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose Commerce",
        "Shops bring farm produce closer to distant homes.",
    ),
    (
        Choose(Zone(zoning::Action::Race(1))),
        "Turn off Human for the market",
        "Community rules for shops apply to owners. Everyone can visit.",
    ),
    (
        Choose(Zone(zoning::Action::Race(2))),
        "Leave only Elf selected",
        "Turn off Dwarf. An elf will open a canopy market.",
    ),
    (
        Paint(55, 47, 56, 48),
        "Drag across the market site",
        "Elves run this market. All residents can shop here.",
    ),
    (
        Choose(Tool(Industry)),
        "Choose Industry",
        "Workshops provide jobs and tools for local repairs.",
    ),
    (
        Choose(Zone(zoning::Action::Race(2))),
        "Add Dwarf to Industry",
        "Select Dwarf to allow both dwarven and elven owners.",
    ),
    (
        Choose(Zone(zoning::Action::Race(4))),
        "Leave only Dwarf selected",
        "Turn off Elf to plan a forge. Workers of any race can join.",
    ),
    (
        Paint(57, 47, 58, 48),
        "Drag across the workshop site",
        "Dwarves run this forge. It supplies tools for local repairs.",
    ),
    (
        Choose(Tray(3)),
        "Open Civic",
        "Cities pay for public services. Inspect staff and need as you grow.",
    ),
    (
        Choose(Tool(Clinic)),
        "Choose Clinic",
        "Build a clinic for 300 crowns. A school trains skilled workers.",
    ),
    (
        Choose(Civic(civic::Action::Style(3))),
        "Choose an elven clinic",
        "Elven clinics get +20% healing and serve everyone.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Click the clinic site",
        "Nearby trees can add +10% healing. Build on the gold square.",
    ),
    (
        Choose(Play),
        "Press Resume",
        "An elven staff majority can add +5% healing. Resume to hire.",
    ),
    (
        Wait,
        "Watch your village take shape",
        "Watch families build. The clock pauses when both sites are ready.",
    ),
    (
        Choose(Tool(Inspect)),
        "Choose Inspect",
        "Check which bonuses are active at your clinic.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Inspect the elven clinic",
        "Cultural affinity gives elven residents +5 satisfaction.",
    ),
    (
        Paint(44, 47, 44, 47),
        "Click the human cottage",
        "Healing bonuses cap at +35%. Check the card, then click the home.",
    ),
    (
        Choose(Zone(zoning::Action::Overlay)),
        "Click Badges",
        "Hover over a crest to read which families can move in.",
    ),
    (
        Choose(Elevate(-1)),
        "Lower the camera",
        "Click Lower or press F to descend two metres.",
    ),
    (
        Choose(Visit(1)),
        "Visit the Dwarf Hall",
        "Press F to focus on the rooms below the stone doorway.",
    ),
    (
        Choose(Elevate(1)),
        "Raise the camera",
        "Look inside the hall. Click Raise or press R to climb 2 metres.",
    ),
    (
        Choose(Visit(2)),
        "Visit the Treehouse",
        "Press R to focus on the rooms high in the great tree.",
    ),
    (
        Choose(Elevate(0)),
        "Return to the Surface",
        "In free play, double-click a home to look inside. Home returns.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Compare income and upkeep. Leave room for wages and emergencies.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "Check income against daily expenses. Construction is separate.",
    ),
    (
        Choose(Tray(36)),
        "Open Living goals",
        "Browse the reports on the left. Living goals reward daily streaks.",
    ),
    (
        Choose(Tray(1)),
        "Plan the next road",
        "More homes can help cover expenses. Open Road to reach new land.",
    ),
    (
        Choose(RoadShape(2)),
        "Select Freehand",
        "Click Freehand on the left. Then try the gold route.",
    ),
    (
        Choose(RoadShape(0)),
        "Return to Snap to grid",
        "Straight line cuts across blocks. Snap to grid follows the rows.",
    ),
    (
        Choose(Tray(9)),
        "Open Council",
        "Meet the people choosing where to settle and work.",
    ),
    (
        Choose(Tray(12)),
        "Open Journals",
        "Find a family name and preferred trade. Age follows registration.",
    ),
    (
        Choose(Tray(9)),
        "Return to Council",
        "Workers can trade jobs when both benefit and can reach work.",
    ),
    (
        Choose(Tray(11)),
        "Open Diplomacy",
        "Explore the settlements on either side of Alder Vale.",
    ),
    (
        Choose(Tray(30)),
        "Choose Neighbors",
        "Trade and joint projects can help another town grow.",
    ),
    (
        Choose(Region(0)),
        "Visit Haven",
        "Look beyond the valley. Each town develops its own streets.",
    ),
    (
        Choose(Region(3)),
        "Return to the Vale",
        "Come back to your street. You can also track a trading caravan.",
    ),
    (
        Choose(Tray(5)),
        "Open City",
        "Learn how to explore ruins without turning on monster attacks.",
    ),
    (
        Choose(Breach(breach::Command::Toggle)),
        "Choose Exploration",
        "Open the expedition and defense controls.",
    ),
    (
        Choose(Breach(breach::Command::Page(breach::Tab::Frontiers))),
        "Select Frontiers",
        "Frontiers explores surface ruins. Mine stairs are for Expeditions.",
    ),
    (
        Choose(Breach(breach::Command::Scout)),
        "Scout a ruin for 40 crowns",
        "Discover a nearby site. Companies seek relics when time runs.",
    ),
    (
        Choose(Breach(breach::Command::Toggle)),
        "Exit Exploration",
        "Resume after the lesson. Free companies seek a trail to a road.",
    ),
    (
        Choose(Graduate),
        "Continue in your own town",
        "Council > Neighborhood life lists venues. Skyball starts at 18:00.",
    ),
];
impl Meadow {
    fn needs_hint(&self, i: usize) -> bool {
        matches!(self.guided_step(i).0,Choose(b) if b!=Graduate)
            && !matches!(self.guided_step(i).0, Choose(CivicAnswer(_)))
            && !self.road_view()
            && (self.training.journey >= 4
                || match self.training.number {
                    3..=5 => i % 4 == 1,
                    6..=8 => i % 2 == 1,
                    9.. => true,
                    _ => false,
                })
    }
    pub fn guided(&self) -> bool {
        self.lesson.is_some()
    }
    fn road_view(&self) -> bool {
        if self.training.journey == 4 {
            return self
                .lesson
                .is_some_and(|i| matches!(self.steps()[i].0, Choose(RoadShape(_))));
        }
        self.training.journey == 0
            && !self.settlement()
            && self.training.number == 0
            && self
                .lesson
                .is_some_and(|i| matches!(STEPS[i].0, Choose(RoadShape(_))))
    }
    pub(super) fn practice_road(&self) -> bool {
        self.road_view() && matches!(self.path.mode, 2 | 3) && !self.training.practice_road_built
    }
    fn frame_road(&mut self) {
        self.training.error = "";
        self.release_focus();
        self.flight = Default::default();
        self.selected = None;
        self.lesson_camera();
        self.camera.target = point(if self.training.journey == 4 {
            tile(22, 43).unwrap()
        } else {
            tile(53, 43).unwrap()
        });
        self.camera.radius = 44.;
        self.zoom = self.camera.radius;
        self.refresh();
    }
    fn try_road(&mut self, a: Id, b: Id) {
        let path = self.knots(b);
        self.path.clear();
        self.training.error = if a == b {
            "Hold left and drag from 1 to 2"
        } else if self.city.road_plan(&path, self.tool).blocked.is_some() {
            "Blocked. Try the gold line"
        } else {
            match self.city.lay_road(&path, self.tool) {
                Ok(0) => "Drag onto open land",
                Ok(_) => {
                    self.training.practice_road_built = true;
                    self.access.bells.place(false);
                    self.refresh();
                    ""
                }
                Err(_) => "Check your road budget",
            }
        };
    }
    pub(super) fn arriving(&self) -> bool {
        self.training.arrival && self.settlement()
    }
    pub(super) fn begin_arrival(&mut self, site: Id) {
        self.training.arrival = true;
        self.tray = 0;
        self.camera.target = point(site) + V::new(1.6, 0., 0.2);
        self.camera.radius = 6.;
        self.camera.pitch = 0.70;
        self.zoom = 6.;
        self.refresh();
    }
    pub fn start_tutorial(&mut self) {
        self.start_extended_tour();
        self.training.opening = true;
        self.act(Tray(1));
    }
    pub(super) fn settlement(&self) -> bool {
        self.training.opening && self.training.number == 0 && self.guided()
    }
    pub(super) fn start_extended_tour(&mut self) {
        self.training.journey = 0;
        self.training.arrival = false;
        self.training.opening = false;
        self.training.view = None;
        self.training.practice_road_built = false;
        self.city.world.organic.enabled = true;
        self.zone = Default::default();
        self.civic = Default::default();
        self.lesson = Some(0);
        self.pulse = 0.;
        self.hover = None;
        self.tray = 0;
        self.layer = 0;
        self.path = Default::default();
        self.region = Default::default();
        self.flight = Default::default();
        self.climb = 0.;
        self.treetop = None;
        self.selected = None;
        self.tool = Inspect;
        self.paused = true;
        self.speed = 1;
        self.clock = 0.;
        self.lesson_camera();
        self.refresh();
    }
    fn lesson_camera(&mut self) {
        self.camera = home();
        self.camera.target = point(tile(50, 47).unwrap());
        if self.city.organic_focus(2).is_some() {
            self.camera.target.z -= 3.9;
        }
        self.camera.pitch = 1.03;
        self.camera.radius = 45.;
        self.zoom = self.camera.radius;
    }
    fn lesson_end(&mut self) {
        self.review_step(if self.lesson == Some(7) {
            "finished"
        } else {
            "skipped"
        });
        self.lesson = None;
        if self.region.return_to.is_some() {
            self.region_action(3);
        }
        self.breach = Default::default();
        self.history = Default::default();
        self.path = Default::default();
        self.zone = Default::default();
        self.civic = Default::default();
        self.stroke = None;
        self.speed = 1;
        self.paused = true;
        self.message.clear();
        self.act(Tool(Inspect));
        self.refresh();
    }
    fn advance(&mut self) {
        if let Some(i) = self.lesson {
            let was_road = self.road_view();
            self.review_step("advance");
            self.lesson = Some(i + 1);
            self.exploration = 0;
            self.lesson_fold = false;
            if !was_road && self.road_view() {
                self.frame_road();
            } else if was_road && !self.road_view() {
                self.flight = Default::default();
                self.lesson_camera();
                self.refresh();
            }
            self.training.hint = false;
            self.training.error = "";
            self.training.attempts = 0;
            self.training.start_tick = self.city.world.ticks;
            if self.training.journey == 4 && matches!(self.steps()[i + 1].0, Choose(Tray(1))) {
                self.camera.target = point(tile(32, 46).unwrap());
                self.camera.radius = 56.;
                self.zoom = 56.;
                self.refresh();
            }
            if self.training.journey == 5
                && matches!(self.steps()[i + 1].0, Choose(CivicAnswer(10)))
                && self
                    .city
                    .world
                    .lots
                    .get(&tile(60, 45).unwrap())
                    .is_some_and(|l| matches!(l.kind, Clinic | School))
            {
                self.lesson = Some(i + 3);
                self.advance();
                return;
            }
            if self.training.journey >= 12 {
                self.enter_expansion_step(i + 1);
                if self.lesson != Some(i + 1) {
                    return;
                }
            }
            // A player may have developed the site during a break in Free play.
            if self.training.journey != 0 && self.training.journey != 14 {
                if let Paint(x, z, u, v) = self.steps()[i + 1].0 {
                    let cells = area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect);
                    let done = cells.iter().all(|id| {
                        self.city.world.lots.get(id).is_some_and(|l| {
                            l.kind == self.tool
                                || (self.tool.road() && l.kind.road())
                                || (self.training.journey == 5 && matches!(l.kind, Clinic | School))
                        })
                    });
                    if self.facility.is_none() && done && self.tool != Inspect {
                        self.advance();
                        return;
                    }
                }
            }
            if self.training.journey != 0 && matches!(self.steps()[i + 1].0, Wait | Run(_)) {
                if self.training.journey <= 5
                    || self.training.journey == 8
                    || (self.training.journey == 7 && i == 2)
                {
                    self.act(Tool(Inspect));
                }
                self.paused = false;
            }
            if self.settlement() {
                self.enter_opening(i + 1);
            }
            self.pulse = 0.;
            if matches!(self.steps()[i + 1].0, Wait | Run(_)) {
                self.speed = if self.training.journey != 0 {
                    self.journey_speed()
                } else if self.founding_lesson() && i + 1 == 6 {
                    12
                } else if self.settlement() && i + 1 == 6 {
                    1
                } else if self.settlement() && i + 1 == 27 {
                    36
                } else if matches!(self.steps()[i + 1].0, Run(4)) {
                    4
                } else {
                    12
                };
                self.clock = 0.;
            }
            self.hud = true;
            self.mark = true;
            self.buttons.clear();
            self.checkpoint();
        }
    }
    pub(super) fn guided_visit(&self, level: Id) -> bool {
        self.lesson
            .is_some_and(|i| matches!(self.guided_step(i).0,Choose(Visit(n)) if n==level))
    }
    // Keep the highlighted control, on-screen guidance and offline recording together.
    fn report_prompt(&self) -> Option<(usize, Button, &'static str, &'static str)> {
        let home = self.report_home()?;
        Some(if self.tray != home {
            (
                4,
                ExploreBack,
                "Explore this report",
                "Your lesson is waiting. Return when you are ready.",
            )
        } else {
            match if self.settlement() { 37 } else { self.lesson? } {
                37 if self.pending_budget.is_some() => (
                    1,
                    CancelBudget,
                    "Read the preview, then cancel",
                    "The change stays on paper. Compare income with daily expenses.",
                ),
                37 if self.exploration == 0 && self.budget_page != 0 => (
                    5,
                    BudgetPage(0),
                    "Choose Overview",
                    "Return to the overview to try a tax preview.",
                ),
                37 if self.exploration == 0 && self.settlement() => (
                    0,
                    PreviewBudget(finance::Action::TaxUp),
                    "Do taxes cover daily expenses?",
                    "Compare income and expenses below. Try +5% tax without committing.",
                ),
                37 if self.exploration == 0 => (
                    0,
                    PreviewBudget(finance::Action::TaxUp),
                    "Preview a change to the budget",
                    "Try +5% base tax. You can browse reports without spending.",
                ),
                39 if self.exploration == 0 => (
                    2,
                    InspectGoal(5),
                    "Select Sound accounts",
                    "Find the goal that rewards a surplus. Check its daily conditions.",
                ),
                39 if self.exploration == 1 && self.pinned != Some(self.goal_index) => (
                    3,
                    PinGoal,
                    "Track a goal on the map",
                    "Pin a goal to follow its streak. A missed day resets progress.",
                ),
                _ => return None,
            }
        })
    }
    fn report_home(&self) -> Option<u8> {
        if self.training.journey != 0 || self.training.number != 0 {
            return None;
        }
        if self.settlement() {
            return (self.lesson == Some(28)).then_some(6);
        }
        match self.lesson? {
            37 => Some(6),
            38 => Some(8),
            39 => Some(36),
            43 => Some(9),
            44 => Some(12),
            _ => None,
        }
    }
    fn explore_ok(&self, b: Button) -> bool {
        self.report_home().is_some()
            && match b {
                LessonFold | ExploreBack => true,
                BudgetPage(_) | PreviewBudget(_) | CancelBudget | HistoryDays(_) => self.tray == 6,
                InspectGoal(_) | PinGoal => self.tray == 36,
                GoalsPage(_) => self.tray == 8,
                NextResident => self.tray == 12,
                Tray(6 | 8 | 9 | 10 | 12 | 13 | 22 | 27 | 30 | 33..=36 | 39 | 41) => true,
                _ => false,
            }
    }
    pub(super) fn lesson_action(&mut self, b: Button) {
        if self.view_step().is_some() && !matches!(b, LeaveLesson | Button::Menu) {
            self.view_action(b);
            return;
        }
        if matches!(b, Turn(_) | Reset) {
            self.lesson_camera_button(b);
            return;
        }
        if let Mentor(cmd) = b {
            self.coach_action(cmd);
            return;
        }
        if self.training.number != 0 && matches!(b, Button::Menu | Chapters | LeaveLesson) {
            self.exit_chapter(false, b == LeaveLesson);
            return;
        }
        if b == Button::Menu {
            self.open_menu();
            return;
        }
        if self.training.journey == 11
            && self.lesson == Some(3)
            && matches!(b, NextNominee | AllNominees | Desk(_))
        {
            self.act(b);
            self.hud = true;
            return;
        }
        if self.training.journey != 0 && b == LessonFold {
            self.lesson_fold = !self.lesson_fold;
            self.hud = true;
            return;
        }
        if self.arriving() {
            match b {
                NextGuide => {
                    self.review_step("arrival acknowledged");
                    self.training.arrival = false;
                    self.lesson_camera();
                    if !self.founding_lesson() {
                        self.act(Tray(1));
                    }
                    self.refresh();
                }
                LeaveLesson => {
                    self.training.arrival = false;
                    self.lesson_end();
                }
                _ => (),
            }
            return;
        }
        if self.guide_action(b) {
            return;
        }
        if b == FreeGuide && self.training.number != 0 {
            self.exit_chapter(true, false);
            self.resume_original();
            return;
        }
        if b == NextGuide && self.training.number == 0 && self.lesson == Some(STEPS.len() - 1) {
            self.guide_choices();
            return;
        }
        if b == LeaveLesson {
            if self.training.journey != 0 {
                self.free_guide();
            } else {
                self.lesson_end();
            }
            return;
        }
        let Some(i) = self.lesson else { return };
        if let Choose(CivicAnswer(correct)) = self.guided_step(i).0 {
            if let CivicAnswer(choice) = b {
                self.decide(correct, choice);
            }
            return;
        }
        if self.settlement() && i == 28 && b == Tray(6) && self.tray != 6 {
            self.act(b);
            return;
        }
        if matches!(self.guided_step(i).0,Choose(expected) if b!=expected) && self.explore_ok(b) {
            if b == ExploreBack {
                let home = self.report_home().unwrap();
                if self.tray != home {
                    self.act(Tray(home));
                }
                self.lesson_fold = false;
            } else {
                // Report buttons toggle in free play. Keep the guided report open
                // so the Return prompt never points to an empty map.
                if b == Tray(self.tray) {
                    return;
                }
                self.act(b);
                // A detour into a different report must not consume this lesson's cues.
                match (i, b) {
                    (37 | 28, CancelBudget) => self.exploration = 2,
                    (39, PinGoal) if self.pinned.is_some() => self.exploration = 2,
                    (39, InspectGoal(_)) => self.exploration = 1,
                    _ => {}
                }
            }
            self.hud = true;
            return;
        }
        match self.guided_step(i).0 {
            Choose(expected)
                if field::resolve(self, expected) == b
                    || advanced::accept(self, expected, b)
                    || self.expansion_alternative(expected, b) =>
            {
                if b == Graduate {
                    if self.training.number != 0 {
                        self.exit_chapter(true, false);
                        return;
                    }
                    let opening = self.settlement();
                    let founding = self.founding_lesson();
                    self.lesson_end();
                    if founding {
                        self.message="Both families have homes. Check food and plan a farm. F1 opens the Field Guide.".into();
                        return;
                    }
                    if opening {
                        self.message =
                            "Resume to grow. Try zoning Industry by the market for jobs.".into();
                        return;
                    }
                    self.message =
                        "Choose Civic to build a Skyball arena. Check Neighborhood life for matches."
                            .into();
                    return;
                }
                if self.training.journey >= 12 {
                    if !self.expansion_action(b) {
                        return;
                    }
                } else if !(self.training.journey == 10 && b == Council(society::Action::Vote)) {
                    advanced::act(self, b);
                }
                if (1..=5).contains(&self.training.number) {
                    foundations::after(self, b);
                }
                if b == Zone(zoning::Action::Overlay) {
                    // Fit the full street between the inspector and community controls.
                    self.camera.radius = 52.;
                    self.camera.target.x += 1.;
                    self.zoom = self.camera.radius;
                    self.refresh();
                }
                if b == Elevate(-1) {
                    self.selected = None;
                }
                self.advance();
            }
            Wait | Run(_) if b == Play && self.paused => self.act(Play),
            _ => {}
        }
    }
    pub(super) fn missed_lesson_start(&mut self) {
        if self.founding_lesson()
            && self
                .lesson
                .is_some_and(|i| matches!(self.guided_step(i).0, Paint(..)))
        {
            self.timing.retries = self.timing.retries.saturating_add(1);
            self.training.error = "Start at one gold corner. Drag to the opposite corner.";
            self.hud = true;
        }
        if self.shaped()
            && self
                .lesson
                .is_some_and(|i| matches!(self.guided_step(i).0, Paint(..)))
        {
            self.training.error = "Start on a numbered end square";
            self.training.attempts = self.training.attempts.saturating_add(1);
        }
    }
    fn inspect_progress(&self) -> bool {
        self.training.journey != 0
            && self.training.journey <= 8
            && self.tool == Inspect
            && self
                .lesson
                .is_some_and(|i| matches!(self.steps()[i].0, Wait))
            && self.follow.is_none()
    }
    pub(super) fn lesson_allows(&self, id: Id) -> bool {
        if self.inspect_progress() {
            return true;
        }
        let Some(i) = self.lesson else { return true };
        if self.settlement() && self.lesson == Some(26) {
            return id / SIDE == 45 && (49..=56).contains(&(id % SIDE));
        }
        if self.training.journey == 14 && self.estate == Some(CastleKind::Keep) {
            return id / SIDE == 44 && self.sites_for_keep().any(|x| x == i32::from(id % SIDE));
        }
        if self.training.practical || self.practice_road() {
            return true;
        }
        let Paint(x, z, u, v) = self.guided_step(i).0 else {
            return false;
        };
        let (cx, cz) = (i32::from(id % SIDE), i32::from(id / SIDE));
        (x..=u).contains(&cx) && (z..=v).contains(&cz)
    }
    pub(super) fn finish_lesson_stroke(&mut self, a: Id, b: Id) {
        if self.inspect_progress() {
            self.commit(a, b);
            return;
        }
        if self.practice_road() {
            self.try_road(a, b);
            return;
        }
        if self.training.practical {
            self.field_stroke(a, b);
            return;
        }
        let Some(i) = self.lesson else { return };
        let Paint(x, z, u, v) = self.guided_step(i).0 else {
            return;
        };
        if self.shaped() {
            self.lesson_road(a, b, self.knots(b));
            return;
        }
        if !self.lesson_allows(a) || !self.lesson_allows(b) || (a == b && (x != u || z != v)) {
            self.timing.retries = self.timing.retries.saturating_add(1);
            self.training.error = "Drag between opposite gold corners";
            return;
        }
        self.training.error = "";
        if self.facility == Some(services::Kind::Arena) {
            self.commit(a, b);
            if self.facility.is_none() {
                self.advance();
            } else {
                self.training.error = "Check funds and road access.";
            }
            return;
        }
        self.commit(a, b);
        self.record_drag(i, a, b, Vec::new());
        let complete = if self.training.journey == 14 {
            self.city.world.castle.estates.contains_key(&a)
        } else if self.settlement() && i == 26 {
            self.painted(a)
        } else if self.tool == Inspect {
            self.selected == Some(self.city.root(b))
        } else {
            area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect)
                .into_iter()
                .all(|id| self.painted(id))
        };
        if complete {
            self.advance();
        } else {
            self.checkpoint();
        }
    }
    fn painted(&self, id: Id) -> bool {
        self.city
            .world
            .lots
            .get(&id)
            .is_some_and(|lot| lot.kind == self.tool)
    }
    pub(super) fn lesson_tick(&mut self) {
        if self.training.journey != 0 {
            if self.mission_ready() {
                self.speed = 1;
                self.paused = true;
                self.clock = 0.;
                self.advance();
            }
            return;
        }
        if self.settlement() {
            if self.view_step().is_some() {
                self.growth_tick();
                return;
            }
            self.opening_tick();
            return;
        }
        if let Some(Run(id)) = self.lesson.map(|i| self.guided_step(i).0) {
            advanced::follow(self);
            if id == 4 {
                self.track_shipment();
            }
            if if id == 4 {
                self.training
                    .shipment
                    .is_some_and(|(_, _, _, before)| self.city.world.economy.received > before)
                    || self.city.world.ticks - self.training.start_tick >= 720
            } else if self.training.number <= 5 {
                foundations::ready(self, id)
            } else if self.training.number >= 9 {
                field::ready(self, id)
            } else {
                advanced::ready(self, id)
            } {
                self.access.bells.protect_line();
                if id == 4 {
                    self.follow = None;
                    self.lesson_camera();
                }
                if id == 2 {
                    self.lesson_camera();
                }
                self.paused = true;
                self.speed = 1;
                self.clock = 0.;
                self.advance();
            }
            return;
        }
        if self
            .lesson
            .is_some_and(|i| matches!(self.guided_step(i).0, Wait))
            && (self.city.world.ticks >= 144)
        {
            self.access.bells.protect_line();
            self.paused = true;
            self.speed = 1;
            self.lesson_camera();
            self.advance();
        }
    }
    pub(super) fn lesson_event(&mut self, event: &WindowEvent) -> bool {
        let Some(i) = self.lesson else { return false };
        if self.view_step().is_some() {
            return self.view_event(event);
        }
        if let Some(handled) = self.lesson_camera_event(event) {
            return handled;
        }
        match event {
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(
                        key @ (KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3),
                    ) => self.coach_action(Coach::Answer(if key == KeyCode::Digit1 {
                        0
                    } else if key == KeyCode::Digit2 {
                        1
                    } else {
                        2
                    })),
                    PhysicalKey::Code(KeyCode::F6) => self.coach_action(Coach::Replay),
                    PhysicalKey::Code(KeyCode::Escape) => self.lesson_action(LeaveLesson),
                    PhysicalKey::Code(KeyCode::Enter) if self.journey_end() => {
                        self.lesson_action(NextGuide)
                    }
                    PhysicalKey::Code(KeyCode::Enter)
                        if self.visit_end()
                            || matches!(self.guided_step(i).0, Choose(CivicAnswer(_))) => {}
                    PhysicalKey::Code(KeyCode::Enter) => match self.guided_step(i).0 {
                        Choose(b) if b != Graduate && self.needs_hint(i) && !self.training.hint => {
                            self.coach_action(Coach::Hint)
                        }
                        Choose(b) => self.lesson_action(field::resolve(self, b)),
                        Paint(..) => {}
                        Wait | Run(_) => self.lesson_action(Play),
                    },
                    PhysicalKey::Code(KeyCode::KeyF)
                        if matches!(self.guided_step(i).0, Choose(Visit(1))) =>
                    {
                        self.lesson_action(Visit(1))
                    }
                    PhysicalKey::Code(KeyCode::KeyF) => self.lesson_action(Elevate(-1)),
                    PhysicalKey::Code(KeyCode::KeyR)
                        if matches!(self.guided_step(i).0, Choose(Visit(2))) =>
                    {
                        self.lesson_action(Visit(2))
                    }
                    PhysicalKey::Code(KeyCode::KeyR) => self.lesson_action(Elevate(1)),
                    PhysicalKey::Code(KeyCode::Home) => self.lesson_action(Elevate(0)),
                    PhysicalKey::Code(KeyCode::F7) => self.lesson_action(Visit(1)),
                    PhysicalKey::Code(KeyCode::F8) => self.lesson_action(Visit(2)),
                    PhysicalKey::Code(KeyCode::Space) => self.lesson_action(Play),
                    _ => {}
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                ..
            } => return false,
            WindowEvent::CursorLeft { .. } => {
                self.stroke = None;
                self.hover = None;
                self.mark = true;
                self.hud = true;
            }
            WindowEvent::Focused(_) | WindowEvent::CursorMoved { .. } => return false,
            WindowEvent::DroppedFile(_) => {
                if self.training.number != 0 {
                    return true;
                }
                self.lesson_end();
                return false;
            }
            _ => {}
        }
        true
    }
}
pub(super) fn project(g: &Meadow, mut p: V) -> (f32, f32) {
    let cam = g.surface_camera();
    let (h, r) = cam.pitch.sin_cos();
    let vp = glam::Mat4::perspective_rh(0.78, g.size.0 as f32 / g.size.1 as f32, 0.08, 175.)
        * glam::Mat4::look_at_rh(
            cam.target + cam.radius * V::new(r * cam.yaw.sin(), h, r * cam.yaw.cos()),
            cam.target,
            V::Y,
        );

    p.y += g.relief.rise(p);
    let q = vp.project_point3(p);
    if g.practice_road() && !(0.0..=1.0).contains(&q.z) {
        return (f32::NAN, f32::NAN);
    }
    (
        640. + q.x * g.size.0 as f32 / (2. * g.scale()),
        360. - q.y * g.size.1 as f32 / (2. * g.scale()),
    )
}
#[cfg(any(windows, test))]
pub(super) const CLIPS: &[&[u8]] = &[
    include_bytes!("voice/00.mp3"),
    include_bytes!("voice/01.mp3"),
    include_bytes!("voice/02.mp3"),
    include_bytes!("voice/03.mp3"),
    include_bytes!("voice/04.mp3"),
    include_bytes!("voice/34.mp3"),
    include_bytes!("voice/35.mp3"),
    include_bytes!("voice/36.mp3"),
    include_bytes!("voice/27.mp3"),
    include_bytes!("voice/05.mp3"),
    include_bytes!("voice/06.mp3"),
    include_bytes!("voice/28.mp3"),
    include_bytes!("voice/07.mp3"),
    include_bytes!("voice/08.mp3"),
    include_bytes!("voice/29.mp3"),
    include_bytes!("voice/30.mp3"),
    include_bytes!("voice/09.mp3"),
    include_bytes!("voice/10.mp3"),
    include_bytes!("voice/31.mp3"),
    include_bytes!("voice/32.mp3"),
    include_bytes!("voice/11.mp3"),
    include_bytes!("voice/12.mp3"),
    include_bytes!("voice/13.mp3"),
    include_bytes!("voice/37.mp3"),
    include_bytes!("voice/14.mp3"),
    include_bytes!("voice/15.mp3"),
    include_bytes!("voice/16.mp3"),
    include_bytes!("voice/17.mp3"),
    include_bytes!("voice/38.mp3"),
    include_bytes!("voice/18.mp3"),
    include_bytes!("voice/33.mp3"),
    include_bytes!("voice/39.mp3"),
    include_bytes!("voice/19.mp3"),
    include_bytes!("voice/40.mp3"),
    include_bytes!("voice/20.mp3"),
    include_bytes!("voice/21.mp3"),
    include_bytes!("voice/22.mp3"),
    include_bytes!("voice/23.mp3"),
    include_bytes!("voice/24.mp3"),
    include_bytes!("voice/41.mp3"),
    include_bytes!("voice/42.mp3"),
    include_bytes!("voice/43.mp3"),
    include_bytes!("voice/44.mp3"),
    include_bytes!("voice/45.mp3"),
    include_bytes!("voice/46.mp3"),
    include_bytes!("voice/47.mp3"),
    include_bytes!("voice/48.mp3"),
    include_bytes!("voice/49.mp3"),
    include_bytes!("voice/50.mp3"),
    include_bytes!("voice/51.mp3"),
    include_bytes!("voice/52.mp3"),
    include_bytes!("voice/53.mp3"),
    include_bytes!("voice/54.mp3"),
    include_bytes!("voice/55.mp3"),
    include_bytes!("voice/25.mp3"),
    include_bytes!("voice/26.mp3"),
];

pub(super) fn line(i: usize, paused: bool) -> usize {
    if paused && matches!(STEPS[i].0, Wait) {
        STEPS.len()
    } else {
        i
    }
}

#[test]
fn first_settlement_narration_reaches_the_player() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.start_extended_tour();
    for i in 0..STEPS.len() {
        g.lesson = Some(i);
        let cue = g.narration_line().expect("silent tutorial step");
        assert!(duration(cue) > 0.5);
        if (30..=34).contains(&i) {
            assert_eq!(cue, i);
        }
    }
    g.lesson = Some(37);
    g.tray = 6;
    for (b, n) in [
        (BudgetPage(2), 5),
        (BudgetPage(0), 0),
        (PreviewBudget(finance::Action::TaxUp), 1),
        (Tray(41), 4),
    ] {
        g.lesson_action(b);
        assert_eq!(g.narration_line(), Some(REPORT_START + n));
    }
    g.lesson = Some(39);
    g.tray = 36;
    g.exploration = 0;
    assert_eq!(g.narration_line(), Some(REPORT_START + 2));
    g.lesson_action(InspectGoal(5));
    assert_eq!(g.narration_line(), Some(REPORT_START + 3));
    g.lesson_action(PinGoal);
    assert_eq!(g.narration_line(), Some(39));
    assert!(REPORT_AUDIO.iter().all(|a| a.len() > 12000));
}
#[test]
fn every_instruction_has_offline_audio() {
    assert_eq!(CLIPS.len(), STEPS.len() + 1);
    for (i, step) in STEPS.iter().enumerate() {
        assert_eq!(line(i, false), i);
        assert_eq!(line(i, true) != i, matches!(step.0, Wait));
    }
    assert!(CLIPS.iter().all(|clip| clip.len() > 1000));
}

fn outline(c: &mut Canvas<Button>, [x, y, w, h]: [f32; 4], pulse: f32) {
    let thick = 2.6 + 3.1 * pulse;
    let glow = [0.96, 0.41 + 0.54 * pulse, 0.05 + 0.53 * pulse];
    for (d, t, color) in [(thick + 1.4, thick + 2.6, BG), (thick, thick, glow)] {
        c.rect([x - d, y - d, w + 2. * d, t], color);
        c.rect([x - d, y + h, w + 2. * d, t], color);
        c.rect([x - d, y - d, t, h + 2. * d], color);
        c.rect([x + w, y - d, t, h + 2. * d], color);
    }
}
mod presentation;
pub(super) fn draw(g: &Meadow, c: &mut Canvas<Button>, i: usize) {
    if let Some(step) = g.view_step() {
        camera::draw(g, c, step);
        return;
    }
    let main = g.settlement();
    let (task, mut title, mut detail) = g.guided_step(i);
    if g.practice_road() {
        title = "Left-drag from 1 to 2, then release";
        detail = if g.training.journey == 4 {
            "Stone costs 5 crowns per tile. Choose Snap to grid when ready."
        } else {
            "Dirt costs 2 crowns per new tile. Click Snap to grid to skip practice."
        };
    } else if g.road_view() && g.training.practice_road_built {
        title = "Road built! Click Snap to grid";
        detail = "Freehand follows your pointer. Snap to grid follows the rows.";
    }
    let original = match task {
        Choose(b) => Some(field::resolve(g, b)),
        Wait | Run(_) if g.paused => Some(Play),
        _ => None,
    };
    let target = if let Some((_, b, heading, body)) = g.report_prompt() {
        title = heading;
        detail = body;
        Some(b)
    } else {
        original
    };
    let away = target == Some(ExploreBack);
    let pulse = if g.access.still {
        0.65
    } else {
        0.5 + 0.5 * (g.pulse * std::f32::consts::TAU).cos()
    };
    let mut rings = Vec::new();
    let mut inactive = Vec::new();
    // Preserve every icon, price and label. Disabled controls still intercept clicks.
    for (r, b) in &mut c.buttons {
        if Some(*b) == target
            || target.is_some_and(|t| advanced::accept(g, t, *b) || g.expansion_alternative(t, *b))
        {
            if (!g.needs_hint(i) || g.training.hint) && !g.practice_road() {
                rings.push(*r);
            }
        } else if Some(*b) != original
            && !g.explore_ok(*b)
            && !(g.training.journey == 11
                && g.lesson == Some(3)
                && matches!(*b, NextNominee | AllNominees | Desk(_)))
            && *b != Button::Menu
            && !matches!(*b, Reset | Turn(_))
        {
            if (main || g.training.journey != 0) && *b != Ignore {
                inactive.push(*r);
            }
            *b = Ignore;
        }
    }
    if main || g.training.journey != 0 {
        presentation::mute(g, c, &inactive);
        if matches!(target, Some(Journal(_))) {
            presentation::resident_choices(&mut rings);
        }
    }
    if g.arriving() {
        c.panel([324., 60., 632., 148.], BG);
        c.center(640., 74., 2, title, GOLD);
        c.center(640., 108., 0, ARRIVAL, WHITE);
        let rect = [462., 148., 356., 42.];
        c.button(rect, "Build the first road   /   Enter", NextGuide, true);
        outline(c, rect, pulse);
        c.button([850., 153., 88., 32.], "Skip", LeaveLesson, false);
        return;
    }
    if g.founding_lesson() && target == Some(Graduate) {
        c.panel([324., 60., 632., 148.], BG);
        c.center(640., 74., 2, "Both families are home", GOLD);
        c.center(
            640.,
            108.,
            0,
            "Your town continues here. Check food and plan a farm next.",
            WHITE,
        );
        let rect = [462., 148., 356., 42.];
        c.button(rect, "Continue in town   /   Enter", Graduate, true);
        outline(c, rect, pulse);
        return;
    }
    if main && target == Some(Graduate) {
        presentation::summary(g, c);
        return;
    }
    if g.journey_end() {
        presentation::finish(g, c);
        return;
    }
    for r in rings {
        outline(c, r, pulse);
    }
    if g.practice_road() || (g.shaped() && matches!(task, Paint(..))) {
        coach::route(g, c, pulse);
    } else if let Paint(x, z, u, v) = task {
        let (x, u) = if g.training.journey == 14 {
            (44, 65)
        } else if main && g.tool == School {
            (49, 56)
        } else {
            (x, u)
        };
        for id in area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect) {
            if (main || g.training.journey == 14) && !g.lesson_allows(id) {
                continue;
            }
            if g.painted(id) {
                continue;
            }
            let p = point(id);
            let (a, b) = project(g, p - V::new(0.81, 0., 0.81));
            let (e, f) = project(g, p + V::new(0.81, 0., 0.81));
            zoning::target(c, [a, b, e - a, f - b], pulse);
        }
    }
    let x = if g.zone_active() || matches!(g.tray, 3 | 7) {
        306.
    } else {
        232.
    };
    let dy = if g.breach.tab.is_some() || g.history.page != 0 || g.lantern.tab.is_some() {
        -15.
    } else {
        0.
    };
    if g.report_home().is_some() && g.lesson_fold {
        c.button([x, 64., 177., 32.], "Show lesson", LessonFold, false);
        return;
    }
    c.panel([x, 64. + dy, 626., 113.], BG);
    c.rect(
        [
            x,
            64. + dy,
            626. * (i + 1) as f32 / g.steps().len() as f32,
            3.,
        ],
        GOLD,
    );
    if main {
        if g.founding_lesson() {
            c.text(
                x + 12.,
                79. + dy,
                0,
                &format!("First street    /    Step {} of {}", i + 1, g.steps().len()),
                GOLD,
            );
        } else {
            presentation::header(c, x, 79. + dy, i, g.steps().len());
        }
    } else {
        c.text(
            x + 12.,
            79. + dy,
            0,
            &if g.training.journey != 0 {
                format!(
                    "{}    /    {} of {}",
                    g.steps().last().unwrap().1,
                    i + 1,
                    g.steps().len()
                )
            } else if g.training.number == 0 {
                format!("EXTENDED TOUR   /   {} OF {}", i + 1, g.steps().len())
            } else {
                coach::stage(g.training.number, i)
            },
            GOLD,
        );
    }
    c.text(
        x + 12.,
        105. + dy,
        2,
        if matches!(task, Run(_)) && !g.paused && g.training.journey == 0 {
            "Watching the town"
        } else if matches!(task, Wait) && g.paused {
            "Resume to continue"
        } else {
            title
        },
        WHITE,
    );
    if g.captions() {
        let occupant = if main && matches!(i, 21 | 22) {
            let (level, label, action) = if i == 21 {
                (1, "Hall", "Press R for the treehouse.")
            } else {
                (2, "Canopy", "Open Civic for care.")
            };
            g.opening_neighbor(level)
                .map(|pid| format!("{label}   /   {}   /   {action}", g.city.resident_name(pid)))
        } else {
            None
        };
        c.text(
            x + 12.,
            142. + dy,
            0,
            occupant.as_deref().unwrap_or(detail),
            SOFT,
        );
    }
    c.buttons.push(([x, 64. + dy, 626., 113.], Ignore));
    if g.report_home().is_some() {
        c.button([x + 441., 73. + dy, 69., 28.], "Hide", LessonFold, false);
        if away {
            c.button(
                [x + 460., 108. + dy, 155., 30.],
                "Return",
                ExploreBack,
                true,
            );
        }
    }
    if g.training.journey != 0 && !matches!(task, Choose(CivicAnswer(_))) {
        c.button(
            [x + 466., 103. + dy, 148., 28.],
            if g.lesson_fold {
                "Hide needs"
            } else {
                "City needs"
            },
            LessonFold,
            false,
        );
        if g.lesson_fold {
            missions::needs(g, c);
        }
    }
    if let Choose(CivicAnswer(n)) = task {
        missions::options(g, c, n);
    }
    if g.training.number > 0 {
        coach::audio(g, c, x, dy);
        coach::context(g, c, i);
    } else {
        let sound = &g.access.bells;
        c.text(
            x + if main { 267. } else { 305. },
            79. + dy,
            0,
            &format!(
                "{}   F12 {}",
                if g.founding_lesson() {
                    "F6 Replay".to_string()
                } else {
                    format!("F11 {}", sound.label())
                },
                if sound.voice_off || sound.level == 0 {
                    "Voice off"
                } else {
                    "Voice on"
                }
            ),
            SOFT,
        );
    }
    c.button(
        [x + 517., 73. + dy, 103., 28.],
        if g.training.journey != 0 {
            "Exit   Esc"
        } else {
            "Skip   Esc"
        },
        LeaveLesson,
        false,
    );
    if g.training.number != 0 {
        c.button([830., 600., 165., 34.], "Save and exit", Chapters, false);
    }
    if target == Some(Graduate) && g.training.number != 0 {
        coach::summary(g, c);
        return;
    }

    if target == Some(Graduate) {
        let done = [648., 539., 248., 42.];
        c.button(
            [384., 539., 248., 42.],
            "Choose a tutorial",
            NextGuide,
            false,
        );
        c.button(
            done,
            if g.training.number == 0 {
                "Free play"
            } else {
                "Finish chapter"
            },
            Graduate,
            true,
        );
        outline(c, done, pulse);
    }
    if g.needs_hint(i) && !g.training.hint && g.training.error.is_empty() {
        c.button(
            [458., 600., 364., 34.],
            "Show me how   /   Enter",
            Mentor(Coach::Hint),
            false,
        );
        return;
    }
    let progress;
    let hint = if matches!(task, Choose(CivicAnswer(_))) {
        "Choose how to proceed"
    } else if g.practice_road() && g.stroke.is_some() {
        match g.hit() {
            Some(id) if g.paving(id).blocked.is_some() => "Red tiles block the road",
            Some(id) if Some(id) != g.stroke => "Release to build",
            _ => "Keep holding and drag",
        }
    } else if !g.training.error.is_empty() {
        g.training.error
    } else if g.road_view() {
        "Right-drag pan / Wheel zoom / G reset"
    } else if let Paint(x, z, u, v) = task {
        if main && g.tool == School {
            "Choose a site along the road"
        } else if x == u && z == v {
            "Cyan selection / Gold target"
        } else if let Some(start) = g.stroke {
            match g.hover {
                Some(id) if !g.lesson_allows(id) => "Return inside the outline",
                Some(id) if id != start => "Release to build",
                _ => "Keep holding and drag",
            }
        } else if g.shaped() && g.path.mode == 2 {
            "Drag 1 to 2, then 2 to 3"
        } else if g.tool.road() {
            "Left-drag from end to end"
        } else {
            "Left-drag corner to corner"
        }
    } else if let Run(id) = task {
        progress = if g.training.journey >= 12 {
            g.expansion_status(id)
        } else {
            coach::status(g, id)
        };
        if g.paused {
            "Press Resume or Space"
        } else {
            &progress
        }
    } else if g.founding_lesson() && matches!(task, Wait) {
        progress = g.street_status();
        &progress
    } else if main && matches!(task, Wait) {
        if g.paused {
            "Press Resume or Space"
        } else {
            "Watching your town"
        }
    } else if main && g.report_home().is_some() {
        if away {
            "Click Return or press Enter to reopen Treasury"
        } else if target != original {
            "Click the outline to practice  /  Enter closes Treasury"
        } else {
            "Click Treasury or press Enter to close"
        }
    } else if main && matches!(target, Some(Journal(_))) {
        "Choose a name or press Enter for the first resident"
    } else if main && i == 0 {
        "Follow the gold outline. Dimmed controls unlock in free play."
    } else if main {
        "Click the gold outline or press Enter"
    } else if matches!(task, Wait) && !g.paused {
        if g.training.journey != 0 {
            if g.inspect_progress() {
                "Inspect a site while the town runs"
            } else {
                "Town running   /   Watch the result"
            }
        } else {
            match g.city.world.ticks {
                0..60 => "Families are moving in",
                60..120 => "Watch for the stone doorway",
                _ => "Watch for the great tree",
            }
        }
    } else {
        "Follow gold or press Enter"
    };
    let half = if main || g.training.journey != 0 {
        (crate::ford::ui::width(0, hint) * 0.5 + 16.).max(182.)
    } else {
        182.
    };
    c.panel([640. - half, 604., half * 2., 26.], BG);
    c.center(
        640.,
        609.,
        0,
        if g.training.failed {
            "Save failed. Check the save folder."
        } else {
            hint
        },
        WHITE,
    );
}
#[test]
fn funded_tutorial_follows_enabled_buttons() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.start_extended_tour();
    for (i, (action, _, _)) in STEPS.iter().enumerate() {
        assert_eq!(g.lesson, Some(i));
        panel::draw(&mut g);
        g.lesson_action(Undo);
        g.finish_lesson_stroke(tile(2, 2).unwrap(), tile(3, 2).unwrap());
        assert_eq!(g.lesson, Some(i));
        match *action {
            Choose(b) => {
                assert!(g.buttons.iter().any(|(_, v)| *v == b), "step {i}");
                g.lesson_action(b);
                if matches!(b, Visit(_) | Elevate(_)) {
                    g.tick(1.);
                    assert_eq!(g.layer, 0);
                    match b {
                        Visit(1) => assert!(g.elevation() < -6.),
                        Visit(2) => assert!(g.elevation() > 2.),
                        Elevate(0) => assert!(g.elevation().abs() < 0.1),
                        _ => {}
                    }
                }
            }
            Paint(x, z, u, v) => g.finish_lesson_stroke(tile(u, v).unwrap(), tile(x, z).unwrap()),
            Run(_) => unreachable!(),
            Wait => {
                for _ in 0..18 {
                    g.tick(1.);
                }
                assert!(g.paused && g.city.total.households > 0);
            }
        }
    }
    assert!(
        g.lesson.is_none() && !g.city.world.finance.unlimited && g.city.world.finance.cash < 20000
    );
}

impl Meadow {
    pub(super) fn preview_lesson_farm(&mut self) {
        panel::draw(self);
        self.cursor = project(self, point(tile(51, 47).unwrap()));
        self.left_button(true);
        self.cursor = project(self, point(tile(53, 49).unwrap()));
        self.hover = self.hit();
        assert!(self.stroke.is_some() && self.hover != self.stroke);
    }
    pub(super) fn walk_lesson(&mut self, end: usize) {
        self.start_extended_tour();
        for (i, (action, _, _)) in STEPS.iter().take(end).enumerate() {
            assert_eq!(self.lesson, Some(i));
            panel::draw(self);
            match *action {
                Choose(b) => {
                    let ([x, y, w, h], _) = self.buttons.iter().find(|(_, v)| *v == b).unwrap();
                    self.cursor = (*x + *w / 2., *y + *h / 2.);
                    assert!(self.button() == Some(b), "blocked control step {}", i + 1);
                }
                Paint(x, z, u, v) => {
                    for id in area(tile(x, z).unwrap(), tile(u, v).unwrap(), Inspect) {
                        self.cursor = project(self, point(id));
                        assert_eq!(self.hit(), Some(id), "blocked plot step {}", i + 1);
                    }
                    self.cursor = project(self, point(tile(x, z).unwrap()));
                    self.left_button(true);
                    self.cursor = project(self, point(tile(u, v).unwrap()));
                    self.hover = self.hit();
                    self.left_button(false);
                    continue;
                }
                Run(_) => unreachable!(),
                Wait => {
                    for _ in 0..18 {
                        self.tick(1.);
                    }
                    assert!(self.paused && self.city.world.economy.received > 0);
                    continue;
                }
            }
            self.left_button(true);
            self.left_button(false);
            if matches!(
                action,
                Choose(Visit(_) | Elevate(_) | Region(_) | Breach(breach::Command::Scout))
            ) {
                self.tick(1.);
            }
        }
    }
}
#[test]
fn report_tour_is_safe() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.walk_lesson(37);
    let old = g.city.encode().unwrap();
    let mut click = |b| {
        panel::draw(&mut g);
        let ([x, y, w, h], _) = *g
            .buttons
            .iter()
            .find(|(_, a)| *a == b)
            .expect("missing report button");
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(b));
        g.lesson_action(b);
    };
    click(Tray(41));
    click(ExploreBack);
    click(BudgetPage(6));
    click(BudgetPage(2));
    click(PreviewBudget(finance::Action::FundingDown));
    click(CancelBudget);
    click(BudgetPage(4));
    click(HistoryDays(7));
    click(Tray(8));
    click(Tray(36));
    click(InspectGoal(5));
    click(PinGoal);
    g.lesson_action(Money(finance::Action::Borrow));
    assert_eq!(g.lesson, Some(39));
    assert_eq!(g.pinned, Some(5));
    assert_eq!(g.city.encode().unwrap(), old);
}
#[test]
fn funded_mouse_graduation() {
    for size in [(1280, 720), (3840, 2054), (1024, 768)] {
        let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
        g.size = size;
        g.walk_lesson(STEPS.len());
        assert!(!g.guided() && g.paused);
        let c = &mut g.city;
        assert_eq!(g.layer, 0);
        assert!(!c.world.finance.unlimited && c.world.finance.cash < 20_000);
        for level in [1, 2] {
            let door = c.organic_focus(level).unwrap();
            assert_eq!(c.links(door, false), [door % PLANE]);
            assert_eq!(c.links(door, true), [door % PLANE]);
            assert!(c
                .world
                .economy
                .residents
                .values()
                .any(|r| floor(r.home) == level && r.ancestry & (1 << level) != 0));
        }
        for (x, mask, label) in [
            (51, 7, None),
            (55, 4, Some("Canopy market")),
            (57, 2, Some("Forge")),
        ] {
            let id = c.root(tile(x, 47).unwrap());
            assert_eq!(c.zone_rule(id).mask, mask);
            if let Some(expected) = label {
                assert!(c.world.lots[&id].built());
                assert_eq!(c.site_label(id), expected);
            }
        }
        let clinic = tile(44, 45).unwrap();
        assert_eq!(c.world.lots[&clinic].kind, Clinic);
        assert!(c.world.lots[&clinic].built());
        assert_eq!(c.civic_style(clinic), 2);
        for x in 43..=44 {
            let id = tile(x, 47).unwrap();
            assert!(c.world.lots[&id].built());
            assert_eq!(c.zone_rule(id).mask, 1);
            assert_eq!(c.operator(id), 0);
        }
        let mut claimed = std::collections::BTreeSet::new();
        for &id in c
            .world
            .plots
            .keys()
            .filter(|&&i| c.world.lots[&i].kind == Homes)
        {
            for cell in c.property(id) {
                let base = cell % PLANE;
                assert!(
                    claimed.insert(base),
                    "shared residential footprint at {base}"
                );
                if floor(id) > 0 {
                    assert_eq!(c.surface_owner(base), Some(id));
                }
            }
        }
        for x in 45..=50 {
            let base = tile(x, 47).unwrap();
            let id = c.surface_owner(base).unwrap_or(base);
            assert_eq!((c.zone_rule(id).mode, c.zone_rule(id).mask), (2, 6));
            assert!(matches!(c.operator(id), 1 | 2));
        }
        assert_eq!(g.zone.brush, ZoneRule::default());
        let save = c.encode().unwrap();
        c.restore(&save).unwrap();
        let start = c.day();
        for _ in 0..30 * 720 {
            c.step();
            assert_eq!(c.world.finance.arrears, 0);
            assert_eq!(c.world.economy.relief.shortage_tick, 0);
        }
        assert_eq!(c.day(), start + 30);
        assert!(c.world.finance.cash > 500 && !c.world.finance.unlimited);
        assert!(c.organic_focus(1).is_some() && c.organic_focus(2).is_some());
    }
}

#[test]
fn interrupted_lesson_can_resume_or_skip() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.walk_lesson(26);
    g.tick(1.);
    g.event(&WindowEvent::Focused(false));
    let before = g.city.world.ticks;
    g.tick(1.);
    assert_eq!(g.city.world.ticks, before);
    g.lesson_action(Play);
    g.tick(1.);
    assert!(g.city.world.ticks > before);
    let saved = g.city.encode().unwrap();
    g.lesson_action(LeaveLesson);
    assert!(!g.guided() && g.paused && g.speed == 1 && g.city.world.organic.enabled);
    assert_eq!(g.city.encode().unwrap(), saved);
}

#[test]
fn guided_strokes_only_pay_for_dragged_tiles() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.walk_lesson(2);
    panel::draw(&mut g);
    assert!(g
        .buttons
        .iter()
        .all(|(_, b)| matches!(b, Ignore | LeaveLesson | Button::Menu | Turn(_) | Reset)));
    let road = tile(43, 46).unwrap();
    let click = |g: &mut Meadow, id, down| {
        g.cursor = project(g, point(id));
        g.hover = g.hit();
        g.left_button(down);
    };
    for (a, b) in [(road, road), (road - 1, road + 2), (road, road + 16)] {
        click(&mut g, a, true);
        click(&mut g, b, false);
        assert_eq!(g.lesson, Some(2));
        assert_eq!(g.city.world.finance.cash, 20000);
        assert!(g.city.world.lots.is_empty());
    }
    click(&mut g, road, true);
    g.event(&WindowEvent::Focused(false));
    click(&mut g, road + 15, false);
    assert!(g.city.world.lots.is_empty());
    click(&mut g, road, true);
    click(&mut g, road + 3, false);
    assert_eq!(g.lesson, Some(2));
    assert_eq!(g.city.world.lots.len(), 4);
    assert_eq!(g.city.world.finance.cash, 19992);
    click(&mut g, road + 15, true);
    click(&mut g, road + 3, false);
    assert_eq!(g.lesson, Some(3));
    assert_eq!(g.city.world.finance.cash, 19968);
    let mut farm=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    farm.walk_lesson(12);
    let start = tile(51, 47).unwrap();
    let before = farm.city.world.lots.len();
    panel::draw(&mut farm);
    click(&mut farm, start, true);
    click(&mut farm, start, false);
    assert_eq!(farm.city.world.lots.len(), before);
    farm.preview_lesson_farm();
    assert_eq!(farm.city.world.lots.len(), before);
    farm.left_button(false);
    assert_eq!(farm.city.world.lots.len(), before + 9);
    assert_eq!(farm.lesson, Some(12));
    click(&mut farm, start + 3, true);
    click(&mut farm, start + 3 * SIDE, false);
    assert_eq!(farm.city.world.lots.len(), before + 16);
    assert_eq!(farm.lesson, Some(13));
    assert!(!farm.city.world.finance.unlimited);
}

#[test]
fn inspect_vacant_zone_through_empty_canopy() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.lesson_camera();
    g.act(Tool(Inspect));
    let id = tile(52, 47).unwrap();
    g.city.world.lots.insert(
        id,
        Lot {
            kind: Homes,
            progress: 0,
        },
    );
    g.flight.y = 8.3;
    g.relief = view::Relief::bake(&g);
    g.cursor = project(&g, point(id));
    assert_eq!(g.reading_floor(), 2);
    assert_eq!(g.hit(), Some(id));
    g.inspect_click(id);
    assert!(g.zone_active());
}
#[test]
fn wheel_reaches_real_tree_and_returns_to_ground() {
    let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
    g.walk_lesson(36);
    g.lesson_action(LeaveLesson);
    g.lesson_camera();
    panel::draw(&mut g);
    g.relief = view::Relief::bake(&g);
    let before = g.city.encode().unwrap();
    // Aim at the near house. Its roof obscures the landing from this direction.
    let deck = *g
        .city
        .world
        .plots
        .keys()
        .find(|&&id| floor(id) == 2 && g.city.world.lots[&id].kind == Homes)
        .unwrap();
    assert_eq!(g.city.world.lots[&deck].kind, Homes);
    g.camera.target.y += 2.;
    let p = point(deck);
    g.cursor = project(&g, p + V::Y * (view::HEIGHT + 1.1 - g.relief.rise(p)));
    assert_eq!(g.landmark(), Some(deck));
    g.zoom_by(2.);
    g.tick(1.);
    assert_eq!(g.layer, 0);
    assert!((g.surface_camera().target.y - view::HEIGHT - 1.25).abs() < 0.01);
    g.zoom_by(-8.);
    g.tick(1.);
    assert!(g.climb < 0.01);
    assert_eq!(g.treetop, None);
    let mine = g.city.organic_focus(1).unwrap();
    // Approach from the street. From behind, the new hill masks the landing.
    g.camera.yaw = std::f32::consts::PI;
    g.camera.target = point(mine);
    g.cursor = project(&g, point(mine) + V::Y * 1.2);
    assert_eq!(g.landmark(), Some(mine));
    g.left_button(true);
    g.left_button(false);
    g.left_button(true);
    g.left_button(false);
    g.tick(1.);
    assert!(g.elevation() < -6.);
    assert_eq!(g.layer, 0);
    assert_eq!(g.camera.target.x, point(mine).x);
    assert_eq!(before, g.city.encode().unwrap());
}

#[test]
fn paused_targets_pulse_without_changing_the_hit_boxes() {
    for i in [4, 5, 6, 23, 28, 29, 30, 39] {
        let mut g=Meadow::new(&serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap());
        g.walk_lesson(i);
        let first = panel::draw(&mut g);
        let buttons = g.buttons.clone();
        let ticks = g.city.world.ticks;
        g.tick(0.5 / 0.93);
        assert!(first != panel::draw(&mut g));
        assert!(buttons == g.buttons);
        assert_eq!(ticks, g.city.world.ticks);
        g.access.still = true;
        let steady = panel::draw(&mut g);
        g.tick(0.3);
        assert!(steady == panel::draw(&mut g));
    }
}

#[test]
fn first_settlement_freehand_practice() {
    for size in [(3840, 2054), (1280, 720), (1024, 768)] {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.size = size;
        g.walk_lesson(40);
        assert_eq!(g.camera.radius, 44.);
        let line = g.lesson_line(40);
        g.lesson_action(RoadShape(2));
        assert!(g.practice_road() && g.shaped());
        assert_ne!(line, g.lesson_line(41));
        g.camera.yaw = 0.4;
        g.zoom_by(-1.);
        g.tick(0.2);
        assert!(g.camera.radius > 44.);
        for rotate in [true, false] {
            if !rotate {
                g.lesson_action(Reset);
            }
            panel::draw(&mut g);
            for id in [tile(53, 46).unwrap(), tile(56, 40).unwrap()] {
                g.cursor = project(&g, point(id));
                assert_eq!(g.hit(), Some(id));
            }
        }
        let cash = g.city.world.finance.cash;
        g.cursor = project(&g, point(tile(53, 46).unwrap()));
        g.left_button(true);
        g.left_button(false);
        assert!(g.practice_road() && !g.training.error.is_empty());
        g.left_button(true);
        g.cursor = project(&g, point(tile(53, 48).unwrap()));
        g.left_button(false);
        assert_eq!(cash, g.city.world.finance.cash);
        assert!(g.practice_road());
        g.cursor = project(&g, point(tile(53, 46).unwrap()));
        g.left_button(true);
        let mid = tile(53, 43).unwrap();
        g.cursor = project(&g, point(mid));
        g.road_sample(mid);
        let end = tile(56, 40).unwrap();
        g.cursor = project(&g, point(end));
        let plan = g.paving(end);
        assert!(plan.blocked.is_none() && plan.bill > 0);
        g.left_button(false);
        assert_eq!(cash - g.city.world.finance.cash, plan.bill);
        assert_eq!(g.city.world.lots[&mid].kind, Road);
        assert!(!g.practice_road() && g.guided());
        g.lesson_action(RoadShape(0));
        assert_eq!(g.lesson, Some(42));
        assert_eq!(g.path.mode, 0);
    }
}
#[test]
fn freehand_drag_and_diagonal_bill_match_the_preview() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.lesson_camera();
    g.act(Button::Tray(1));
    for mode in [2, 1, 3] {
        g.act(Button::RoadShape(mode));
        panel::draw(&mut g);
        let a = tile(44, 46).unwrap();
        let mid = tile(48, 43).unwrap();
        let b = tile(52, 47).unwrap();
        g.cursor = project(&g, point(a));
        g.left_button(true);
        assert_eq!(g.stroke, Some(a));
        for id in [mid, b] {
            g.cursor = project(&g, point(id));
            assert_eq!(g.hit(), Some(id));
            g.road_sample(id);
        }
        let preview = g.paving(b);
        assert_eq!(preview.path.contains(&mid), mode != 1);
        let before = g.city.world.finance.cash;
        g.left_button(false);
        assert_eq!(before - g.city.world.finance.cash, preview.bill);
        assert!(preview
            .path
            .iter()
            .all(|i| g.city.world.lots[i].kind == Road));
        assert!(g.city.undo(false));
    }
}

#[cfg(test)]
mod playtest;
