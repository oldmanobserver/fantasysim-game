//! Continuous lessons use the player's own settlement.
use super::expansion::{FRONTIER, LEGACY, NEIGHBORS, PROTECT};
use super::*;
pub(super) const LESSONS: &[&[Step]] = &[
    &[
        (
            Choose(Tray(2)),
            "Bring jobs to the street",
            "Find land for a workshop beside the market.",
        ),
        (
            Choose(Tool(Industry)),
            "Make tools locally",
            "Industry needs workers and road access.",
        ),
        (
            Paint(57, 47, 58, 48),
            "Reserve the workshop",
            "Drag between the gold corners east of the market.",
        ),
        (
            Wait,
            "First shift",
            "Watch for the workshop to open and a worker to arrive.",
        ),
        (
            Choose(Tray(5)),
            "Check the jobs gap",
            "Compare staffed Industry with the jobs still needed.",
        ),
        (
            Choose(Graduate),
            "A Place to Work",
            "Watch Industry as new families arrive.",
        ),
    ],
    &[
        (
            Choose(Tray(1)),
            "Find room past the workshop",
            "The eastern end has room for another block.",
        ),
        (
            Choose(Tool(Road)),
            "Keep costs down",
            "Use dirt for the new stretch of road.",
        ),
        (
            Paint(59, 46, 66, 46),
            "Extend the road east",
            "Drag along the eight marked tiles. Leave both sides clear.",
        ),
        (
            Choose(Tray(2)),
            "Plan the first block",
            "Put homes near the new jobs.",
        ),
        (
            Choose(Tool(Homes)),
            "Welcome new families",
            "These homes will be open to everyone.",
        ),
        (
            Paint(59, 47, 60, 48),
            "Make room for cottages",
            "Reserve the first plot beyond the workshop.",
        ),
        (
            Wait,
            "Meet your new neighbors",
            "Watch for the new homes and check the population.",
        ),
        (
            Choose(Graduate),
            "Room to Grow",
            "The new street leaves space for more than homes.",
        ),
    ],
    &[
        (
            Choose(Tray(2)),
            "Plan a mixed street",
            "Reserve separate homes for elves and dwarves.",
        ),
        (
            Choose(Tool(Homes)),
            "Set ownership",
            "Housing rules affect new owners, not existing residents.",
        ),
        (
            Choose(Zone(zoning::Action::Only(4))),
            "Invite elves",
            "Reserve the next homes for elven families.",
        ),
        (
            Paint(61, 47, 62, 49),
            "Plant a new grove",
            "Drag over the plot next to your new cottages.",
        ),
        (
            Choose(Zone(zoning::Action::Only(2))),
            "Invite dwarves",
            "The grove keeps its own rule.",
        ),
        (
            Paint(63, 47, 64, 48),
            "Make room for a hall",
            "Mark the neighboring plot for dwarven homes.",
        ),
        (
            Wait,
            "Watch the skyline change",
            "Compare the growing street with your first neighborhood.",
        ),
        (
            Choose(Graduate),
            "A Diverse Community",
            "Future plots are open to everyone again.",
        ),
    ],
    &[
        (
            Choose(Tray(2)),
            "Shorten the shopping trip",
            "Use the road you just extended to supply the eastern homes.",
        ),
        (
            Choose(Tool(Commerce)),
            "Choose a business district",
            "A market needs a road to the farm.",
        ),
        (
            Paint(65, 47, 66, 48),
            "Anchor the east end",
            "Reserve the last plot along the new street.",
        ),
        (
            Wait,
            "Stock the shelves",
            "Wait for trade to open along the new route.",
        ),
        (
            Choose(Tool(Inspect)),
            "Trace the supply chain",
            "Inspect the new shop to see its stock and road connection.",
        ),
        (
            Paint(65, 47, 65, 47),
            "Check the new market",
            "Select the gold square at the end of the road.",
        ),
        (
            Choose(Tray(1)),
            "Reach the far bank",
            "A western crossing opens land for a second harvest.",
        ),
        (
            Choose(Tool(Stone)),
            "Plan a stone crossing",
            "Stone costs five crowns per tile. Roads bridge the river automatically.",
        ),
        (
            Paint(22, 46, 42, 46),
            "Bridge the river",
            "Connect the far bank to the western end of the street.",
        ),
        (
            Choose(RoadShape(2)),
            "Turn away from the river",
            "Choose Freehand or Curved to make a branch on the far bank.",
        ),
        (
            Choose(RoadShape(0)),
            "Shape a branch",
            "Drag from one to two. Choose Snap to grid to finish practice.",
        ),
        (
            Choose(Graduate),
            "Connecting the Town",
            "A road brings goods to shops and people to work.",
        ),
    ],
    &[
        (
            Choose(Tray(5)),
            "Read the service gap",
            "Compare the Healthcare and Education rows in City Needs.",
        ),
        (
            Choose(Tray(3)),
            "Plan for the new block",
            "Compare the cost of a clinic with the cost of a school.",
        ),
        (
            Choose(CivicAnswer(10)),
            "Choose a service",
            "Choose care for 300 crowns or education for 450.",
        ),
        (
            Choose(Civic(civic::Action::Style(3))),
            "Design for this site",
            "Try elven architecture near trees or select another local style.",
        ),
        (
            Paint(60, 45, 60, 45),
            "Serve the east end",
            "Place your choice across the road from the new homes.",
        ),
        (
            Wait,
            "Hire the team",
            "A public building needs staff before it can help families.",
        ),
        (
            Choose(Graduate),
            "Caring for Citizens",
            "Watch the staffed counts as your population changes.",
        ),
    ],
    &[
        (
            Choose(Tray(9)),
            "Meet a worker",
            "Find the journals in Council.",
        ),
        (
            Choose(Tray(12)),
            "Read a journal",
            "Look for this resident's trade and home.",
        ),
        (
            Choose(Follow(Focus::Person(1))),
            "Walk with a resident",
            "Follow this neighbor through the next part of their day.",
        ),
        (
            Wait,
            "Watch the daily routine",
            "Look for a trip to work, a shop or home.",
        ),
        (
            Choose(Follow(Focus::Person(1))),
            "Leave the resident to their day",
            "Stop following to review the household.",
        ),
        (
            Choose(Tray(9)),
            "Look beyond one job",
            "Find out how the family is doing.",
        ),
        (
            Choose(Tray(13)),
            "Read the family budget",
            "Compare savings and missed meals.",
        ),
        (
            Choose(Tray(17)),
            "Find the next generation",
            "Look for a child who could inherit the home.",
        ),
        (
            Choose(Graduate),
            "A Day in Their Lives",
            "Jobs and meals shape what families can pass on.",
        ),
    ],
    &[
        (
            Choose(Tray(3)),
            "Plan opening night",
            "Build a Skyball arena beside the road for 800 crowns.",
        ),
        (
            Choose(Facility(services::Kind::Arena)),
            "Choose Skyball arena",
            "Allow three tiles on each side and a road connection.",
        ),
        (
            Paint(56, 43, 56, 43),
            "Place the arena",
            "Select the gold square to pay for construction.",
        ),
        (
            Wait,
            "Prepare for visitors",
            "Wait for construction, staff and a road connection.",
        ),
        (
            Choose(Tray(9)),
            "Find the next cup",
            "Council keeps the local match calendar.",
        ),
        (
            Choose(VenuePage(0)),
            "Find Neighborhood life",
            "Check the next cup date before advancing time.",
        ),
        (
            Choose(GoVenue(SIZE)),
            "Visit the arena",
            "Find the arena to follow the Kites and Drakes.",
        ),
        (
            Choose(CivicAnswer(12)),
            "Ready for match day?",
            "Fast forward runs the whole town. Bills and meals continue.",
        ),
        (
            Wait,
            "The gates open",
            "Watch for the first guests at the next weekly cup.",
        ),
        (
            Choose(CivicAnswer(13)),
            "Kites versus Drakes",
            "Check the crowd and score. Play the rest of the match.",
        ),
        (
            Wait,
            "The final whistle",
            "Watch the score until the match ends at nine.",
        ),
        (
            Choose(Graduate),
            "Opening Night",
            "Return on the next cup day to follow your teams.",
        ),
    ],
    &[
        (
            Choose(Tray(5)),
            "Check the food supply",
            "Compare farms and shops with demand before importing.",
        ),
        (
            Choose(Lantern(lantern::Command::Toggle)),
            "Trace missed deliveries",
            "A full farm cannot feed a home across a broken road.",
        ),
        (
            Choose(Lantern(lantern::Command::Page(lantern::Tab::Food))),
            "Find the food report",
            "Check recent shortages and the cost of emergency meals.",
        ),
        (
            Choose(Lantern(lantern::Command::ReliefOrder(
                FoodPolicy::SafetyNet,
            ))),
            "Cover immediate needs",
            "Allow up to 24 emergency meals at two crowns each.",
        ),
        (
            Choose(Lantern(lantern::Command::Apply)),
            "Apply the standing order",
            "Review the recurring cost, then confirm up to 24 portions.",
        ),
        (
            Choose(Lantern(lantern::Command::Toggle)),
            "Grow the local supply",
            "Imports buy time. Another farm can supply both markets.",
        ),
        (
            Choose(Tray(2)),
            "Farm the far bank",
            "Use your bridge to supply both markets from the west.",
        ),
        (
            Choose(Tool(Farms)),
            "Plan a second harvest",
            "Keep the farm on the same road as the shops.",
        ),
        (
            Paint(20, 47, 23, 50),
            "Plant the farm",
            "Reserve this roadside field for food production.",
        ),
        (
            Wait,
            "Watch the next harvest",
            "Check production after the farm opens.",
        ),
        (
            Choose(Graduate),
            "A Hungry Neighborhood",
            "The safety net remains active. Review imports as farms grow.",
        ),
    ],
    &[
        (
            Choose(Tray(6)),
            "Read the latest statement",
            "Check daily income, expenses and profit.",
        ),
        (
            Choose(PreviewBudget(finance::Action::TaxUp)),
            "Test a higher levy",
            "Preview five more percentage points. Consider household costs.",
        ),
        (
            Choose(CancelBudget),
            "Compare with today",
            "Close the preview before making a real decision.",
        ),
        (
            Choose(CivicAnswer(14)),
            "Choose your budget",
            "Raise tax by five points, trim funding or hold steady.",
        ),
        (
            Wait,
            "Settle the accounts",
            "Let the day close and see the effect on the treasury.",
        ),
        (
            Choose(Tray(22)),
            "Follow the money",
            "Check how businesses contributed to the result.",
        ),
        (
            Choose(Tray(24)),
            "Check enterprises",
            "Compare traders with businesses in trouble.",
        ),
        (
            Choose(Graduate),
            "Balancing the Books",
            "Check daily profit or loss before adding services.",
        ),
    ],
    &[
        (
            Choose(Council(society::Action::Vote)),
            "A practice ballot",
            "Use household savings and 50 trust to preview a vote.",
        ),
        (
            Choose(CivicAnswer(1)),
            "Who gets this vote?",
            "A home has 120 crowns and 50 trust. Read the Guild rule.",
        ),
        (
            Choose(CivicAnswer(15)),
            "Make a real policy choice",
            "Check pressure. Cut tax, change protest policy or hold steady.",
        ),
        (
            Wait,
            "Hear from households",
            "Let the next day close and check the pressure again.",
        ),
        (
            Choose(Graduate),
            "The People's Voice",
            "Pressure at fourteen triggers a revolt and a new vote.",
        ),
    ],
    &[
        (
            Choose(Tray(9)),
            "Recruit a local advisor",
            "Look for a resident with useful experience.",
        ),
        (
            Choose(Tray(13)),
            "Meet the candidates",
            "Find the advisors among the households.",
        ),
        (
            Choose(Tray(40)),
            "Compare candidates",
            "Consider the duties of the open office.",
        ),
        (
            Choose(Appoint(None)),
            "Make an appointment",
            "Invite the nominated resident to serve.",
        ),
        (
            Choose(Tray(8)),
            "Hear a petition",
            "Review the request and its conditions before committing.",
        ),
        (
            Choose(CivicAnswer(16)),
            "Make a public commitment",
            "Accept the current request or leave it for later.",
        ),
        (
            Choose(Tray(36)),
            "Choose a future goal",
            "Consider which milestone your town can support.",
        ),
        (
            Choose(Graduate),
            "Forming a Council",
            "Your choices carry forward into the next chapter.",
        ),
    ],
    NEIGHBORS,
    FRONTIER,
    PROTECT,
    LEGACY,
];
// End of lessons
const POLITICS: u8 = 10;
const SKYBALL: u8 = 7;
impl Meadow {
    // The school may occupy the east end of the tutorial street.
    fn arena_site(&self) -> Option<i32> {
        (43..=56).rev().find(|&x| {
            self.city
                .world
                .lots
                .get(&tile(x, 46).unwrap())
                .is_some_and(|l| l.kind.road())
                && self
                    .city
                    .service_preview(tile(x, 43).unwrap(), services::Kind::Arena)
                    .is_ok_and(|cells| {
                        cells
                            .iter()
                            .all(|id| !self.city.world.lots.contains_key(id))
                    })
        })
    }
    pub(super) fn guided_step(&self, i: usize) -> Step {
        let step = self.steps()[i];
        if self.training.journey == 8 && i == 0 && self.city.planning_totals(None).hungry == 0 {
            return (
                step.0,
                "Keep every household fed",
                "No homes are hungry. Check City Needs before expanding the food supply.",
            );
        }
        if self.training.journey >= 12 {
            return self.expansion_step(step);
        }
        if self.training.journey == 11
            && matches!(step.0, Choose(Appoint(None)))
            && self.city.nominees(None, self.desk).is_empty()
        {
            return (
                Choose(Tray(9)),
                "Train a future advisor",
                "No skilled candidate yet. Return to Council and check again later.",
            );
        }
        if self.training.journey == 6 && matches!(step.0, Choose(Follow(_))) {
            if let Some(&person) = self.city.world.economy.residents.keys().next() {
                return (Choose(Follow(Focus::Person(person))), step.1, step.2);
            }
        }
        if self.training.journey == SKYBALL && matches!(step.0, Paint(..)) {
            return match self.arena_site() {
                Some(x) => (Paint(x, 43, x, 43), step.1, step.2),
                None => (
                    Choose(LeaveLesson),
                    "No arena site available",
                    "Press Esc to clear a 3x3 roadside site or raise funds.",
                ),
            };
        }
        step
    }
    pub(super) fn journey_steps(&self) -> Option<&'static [Step]> {
        self.training
            .journey
            .checked_sub(1)
            .map(|i| LESSONS[i as usize])
    }
    pub(super) fn journey_end(&self) -> bool {
        self.journey_steps()
            .is_some_and(|s| self.lesson == Some(s.len() - 1))
    }
    pub(super) fn visit_end(&self) -> bool {
        self.settlement() && self.lesson == Some(29)
    }
    fn clear_guide_tools(&mut self) {
        if self.region.return_to.is_some() {
            self.region_action(3);
        }
        self.venue_focus = None;
        self.selected = None;
        self.follow = None;
        self.flight = Default::default();
        self.layer = 0;
        self.zone = Default::default();
        self.history = Default::default();
        self.breach = Default::default();
        self.lantern = Default::default();
        self.civic = Default::default();
        self.pending_budget = None;
        self.path = Default::default();
        self.act(Tool(Inspect));
        self.paused = true;
        self.speed = 1;
        self.clock = 0.;
        self.buttons.clear();
        self.lesson_camera();
        self.refresh();
    }
    pub(in crate::ford::meadow) fn guide_choices(&mut self) {
        self.clear_guide_tools();
        self.training.journey = 0;
        self.training.opening = true;
        self.lesson = Some(29);
        self.enter_opening(29);
    }
    fn start_visit(&mut self, n: u8) {
        self.clear_guide_tools();
        self.training.opening = false;
        self.training.journey = n;
        self.training.resume = n;
        self.training.before = self.snapshot();
        self.training.decision = 0;
        self.training.hint = false;
        self.lesson_fold = false;
        self.training.practice_road_built = false;
        self.exploration = 0;
        self.training.error = "";
        self.lesson = Some(0);
        if (2..=5).contains(&n) || n == 8 {
            self.camera.target = point(tile(if n == 8 { 22 } else { 61 }, 46).unwrap());
            self.refresh();
        }
        if n == 11 {
            self.desk = (0..5)
                .find(|&d| !self.city.nominees(None, d).is_empty())
                .unwrap_or(0);
            self.nominee = 0;
        }
        if n == POLITICS {
            self.act(Tray(35));
        } else if n == SKYBALL && self.city.next_arena(None).is_some() {
            self.lesson = Some(4);
        } else if n == SKYBALL
            && self
                .city
                .world
                .services
                .sites
                .values()
                .any(|s| s.kind == services::Kind::Arena)
        {
            self.lesson = Some(2);
            self.advance();
        }
    }
    pub(super) fn completed_mask(&self) -> u16 {
        self.training.completed
            | if self.visit_end() || self.journey_end() {
                1 << self.training.journey
            } else {
                0
            }
    }
    pub(super) fn guide_action(&mut self, b: Button) -> bool {
        if !self.visit_end() && !self.journey_end() {
            return false;
        }
        self.training.completed = self.completed_mask();
        if self.journey_end() {
            self.training.resume = 0;
        }
        match b {
            FreeGuide | LeaveLesson | Graduate => self.free_guide(),
            Tray(35) if self.visit_end() => self.start_visit(POLITICS),
            VenuePage(0) if self.visit_end() => self.start_visit(SKYBALL),
            Journey(n) if self.visit_end() && self.available(n) => self.start_visit(n),
            NextGuide => {
                if let Some(n) = self.next_chapter() {
                    self.start_visit(n)
                } else {
                    self.guide_choices()
                }
            }
            ExploreBack => self.guide_choices(),
            _ => return false,
        }
        true
    }
    pub(super) fn free_guide(&mut self) {
        self.clear_guide_tools();
        self.training.can_review = true;
        self.training.journey = 0;
        self.lesson_end();
        self.message = "Free play    /    Resume your town. F1 Guide reopens tutorials.".into();
    }
    pub(super) fn available(&self, n: u8) -> bool {
        match n {
            1 | 7 | 10 => true,
            8 => self.completed_mask() & (1 << 4) != 0,
            2..=15 => {
                self.completed_mask() & (1 << (n - 1)) != 0 || self.completed_mask() & (1 << n) != 0
            }
            _ => false,
        }
    }
    pub(super) fn next_chapter(&self) -> Option<u8> {
        if self.visit_end() && self.training.resume != 0 {
            return Some(self.training.resume);
        }
        (1..=15).find(|&n| self.completed_mask() & (1 << n) == 0)
    }
    pub(super) fn next_title(&self) -> &'static str {
        self.next_chapter()
            .map_or("", |n| LESSONS[n as usize - 1].last().unwrap().1)
    }
}
impl Meadow {
    pub(in crate::ford::meadow) fn walk_to_crossing(&mut self, name: &str) {
        for _ in 0..3 {
            self.lesson_action(NextGuide);
            self.walk_visit();
        }
        self.lesson_action(NextGuide);
        let target = match name {
            "vale_open_crossing" => 8,
            "vale_open_branch" => 10,
            _ => 11,
        };
        for _ in 0..30 {
            if self.lesson == Some(target) {
                break;
            }
            if self.paused {
                self.exercise_step();
            } else {
                self.tick(1.);
            }
        }
        if name == "vale_open_health" {
            self.lesson_action(NextGuide);
            self.exercise_step();
            self.exercise_step();
        }
    }
    pub(in crate::ford::meadow) fn walk_visit(&mut self) {
        for _ in 0..115 {
            if self.journey_end() {
                return;
            }
            if self.paused {
                self.exercise_step();
            } else {
                self.tick(1.);
            }
        }
        eprintln!(
            "town {:?} {:?} {:?}",
            self.city.total,
            self.training.error,
            self.city.world.lots.get(&tile(60, 45).unwrap())
        );
        panic!(
            "stuck in {} at {:?} {}",
            self.training.journey, self.lesson, self.message
        );
    }
}
#[test]
fn continuous_town() {
    use super::playtest::click;
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.walk_opening(29);
    let original = g.city.world.lots.keys().copied().collect::<Vec<_>>();
    for n in 1..=15 {
        click(&mut g, NextGuide);
        assert_eq!(g.training.journey, n);

        g.walk_visit();
        assert!(!g.results().is_empty(), "missing results at {n}");
        assert!(original.iter().all(|id| g.city.world.lots.contains_key(id)));
        assert!(g.city.encode().is_ok());
    }
    assert!(g.city.world.lots[&tile(30, 46).unwrap()].kind.road());
    click(&mut g, FreeGuide);
    assert_eq!(g.training.completed, u16::MAX);
}
#[test]
fn earlier_matches_and_alternate_decisions() {
    use super::playtest::click;
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.size = (3840, 2054);
    g.walk_opening(29);
    click(&mut g, VenuePage(0));
    g.walk_visit();
    let arena = g.city.next_arena(None).unwrap();
    assert!(g.city.arena_open(arena));
    assert_eq!(g.city.minute(), 1260);
    assert!(g.results().contains("Kites"));
    click(&mut g, ExploreBack);
    click(&mut g, Tray(35));
    g.exercise_step();
    click(&mut g, CivicAnswer(0));
    assert_eq!(g.lesson, Some(1));
    g.exercise_step();
    click(&mut g, CivicAnswer(18));
    g.walk_visit();
    for n in [1, 2, 3, 4, 5, 6, 8, 9, 11, 12, 13, 14, 15] {
        click(&mut g, NextGuide);
        assert_eq!(n, g.training.journey);
        if n == 4 {
            for _ in 0..20 {
                if g.road_view() {
                    break;
                }
                if g.paused {
                    g.exercise_step();
                } else {
                    g.tick(1.);
                }
            }
            click(&mut g, RoadShape(3));
            assert!(g.practice_road());
            panel::draw(&mut g);
            g.cursor = project(&g, point(tile(22, 46).unwrap()));
            g.left_button(true);
            g.cursor = project(&g, point(tile(21, 43).unwrap()));
            g.road_sample(tile(21, 43).unwrap());
            g.cursor = project(&g, point(tile(19, 41).unwrap()));
            g.left_button(false);
            assert!(g.training.practice_road_built, "{}", g.training.error);
        }
        if n == 5 {
            g.exercise_step();
            g.exercise_step();
            click(&mut g, CivicAnswer(11));
        }
        if n == 9 {
            for _ in 0..3 {
                g.exercise_step();
            }
            click(&mut g, CivicAnswer(17));
        }
        g.walk_visit();
        assert_eq!(g.city.next_arena(None), Some(arena));
    }
    assert_eq!(g.completed_mask(), u16::MAX);
}
#[test]
fn all_chapter_prompts_fit() {
    use crate::ford::ui::width;
    assert_eq!(
        LESSONS.iter().map(|s| s.len()).sum::<usize>(),
        journey_voice::AUDIO.len()
    );
    for &(task, title, body) in LESSONS.iter().flat_map(|s| s.iter()) {
        assert!(width(2, title) < 600., "title {title}");
        assert!(width(0, body) < 602., "body {body}");
        if matches!(task, Choose(Graduate)) {
            assert!(width(0, body) < 560., "finish {body}");
            assert!(
                width(1, &format!("Next  /  {title}")) < 320.,
                "next {title}"
            );
        }
    }
}
