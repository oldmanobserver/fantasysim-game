//! Optional economic and government scenarios using the normal town tools.
use super::*;
use finance::Action as F;
use lantern::Command as L;

pub(super) const NINE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Find the food shortage",
        "Sage reports empty tables. Start with City.",
    ),
    (
        Choose(Lantern(L::Toggle)),
        "Open Streets and food",
        "The nearest farm has lost its road.",
    ),
    (
        Choose(Lantern(L::Page(lantern::Tab::Food))),
        "Check Food",
        "Compare the last shortage with our import limits.",
    ),
    (
        Choose(Lantern(L::ReliefOrder(FoodPolicy::SafetyNet))),
        "Cover up to 24 meals",
        "Our village needs fewer than 24. Imports cost two crowns each.",
    ),
    (
        Choose(Lantern(L::Apply)),
        "Apply the standing order",
        "Review the recurring cost, then confirm up to 24 portions.",
    ),
    (
        Choose(Lantern(L::Toggle)),
        "Leave the food desk",
        "Relief buys time. We still need local jobs and food.",
    ),
    (
        Choose(Tray(1)),
        "Repair the trade route",
        "Open Road. A short link can reconnect the eastern fields.",
    ),
    (
        Choose(Tool(Road)),
        "Choose a cheap surface",
        "Dirt is enough to get the carts moving.",
    ),
    (
        Paint(51, 46, 54, 46),
        "Bridge the gap",
        "Join both ends of the broken road.",
    ),
    (
        Choose(Tray(2)),
        "Bring work back",
        "Zone a market between the homes and the farm.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose a land use",
        "We need a buyer for the harvest.",
    ),
    (
        Paint(51, 47, 52, 48),
        "Reserve the market",
        "Give Rowan a stall with street frontage.",
    ),
    (
        Run(90),
        "Resume for the harvest",
        "Watch for a staffed shop and the first local delivery.",
    ),
    (
        Choose(Tray(9)),
        "Review the recovery",
        "Council can tell us how the families are doing.",
    ),
    (
        Choose(Tray(13)),
        "Check Households",
        "Look for road access, savings and missed portions.",
    ),
    (
        Choose(Graduate),
        "A place at the table",
        "Local deliveries can replace emergency imports.",
    ),
];
pub(super) const TEN: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(6)),
        "Read the treasury",
        "As steward, I watch daily income before promising new services.",
    ),
    (
        Choose(Money(F::TaxUp)),
        "Raise the levy one step",
        "More revenue leaves households less to spend.",
    ),
    (
        Choose(Money(F::FundingDown)),
        "Trim service funding",
        "Look at the service budget before taking on debt.",
    ),
    (
        Choose(Money(F::FundingUp)),
        "Restore services",
        "Protect the staff our growing settlement needs.",
    ),
    (
        Choose(Money(F::Borrow)),
        "Borrow 500 crowns",
        "A loan raises cash and debt together. That is no profit.",
    ),
    (
        Choose(Money(F::Bond)),
        "Issue bonds",
        "Compare the bond balance with the smaller loan.",
    ),
    (
        Run(100),
        "Resume to settle accounts",
        "At midnight the treasury collects levies and pays interest.",
    ),
    (
        Choose(Money(F::Repay)),
        "Clear the loan",
        "Repay 500. Loans come first, then bonds.",
    ),
    (
        Choose(Tray(22)),
        "Follow business income",
        "Explore Economy before expanding the town.",
    ),
    (
        Choose(Tray(24)),
        "Check Enterprises",
        "Compare businesses trading with those in trouble.",
    ),
    (
        Choose(Tray(6)),
        "Return to the treasury",
        "Can we repay another 500 and still afford the next school?",
    ),
    (
        Choose(Graduate),
        "Balance the books",
        "Keep a reserve for lean days before adding more streets.",
    ),
];
pub(super) const ELEVEN: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(9)),
        "Convene the council",
        "A generation of skilled villagers is ready to advise us.",
    ),
    (
        Choose(Council(society::Action::Vote)),
        "Call an election",
        "Look at trust and the next vote before picking officers.",
    ),
    (
        Choose(Tray(13)),
        "Meet the households",
        "Skilled adults can advise the town while keeping their jobs.",
    ),
    (
        Choose(Tray(40)),
        "Find a farming advisor",
        "Open Advisors. Compare the nominee with the needs of the farms.",
    ),
    (
        Choose(Appoint(None)),
        "Appoint the nominee",
        "Advice grants no spending authority. The budget stays yours.",
    ),
    (
        Choose(Tray(9)),
        "Return to Council",
        "The new officer can help us judge future needs.",
    ),
    (
        Choose(Tray(27)),
        "Visit Peoples",
        "Cultural support lets our communities develop their own institutions.",
    ),
    (
        Choose(Patron(0)),
        "Endow the Guild",
        "After ninety days of fairs, a grant adds income from exports.",
    ),
    (
        Choose(Tray(9)),
        "Reopen Council",
        "Our neighbors may also want a share of the harvest.",
    ),
    (
        Choose(Tray(11)),
        "Find Diplomacy",
        "Compare the proposed terms with the other realm's interests.",
    ),
    (
        Choose(Foreign(diplomacy::Action::Propose)),
        "Offer trade terms",
        "Read the response before committing to an agreement.",
    ),
    (
        Choose(Foreign(diplomacy::Action::Accept)),
        "Ratify the agreement",
        "Watch the duration and conditions of the pact.",
    ),
    (
        Choose(Tray(8)),
        "Review petitions",
        "Open Goals and read the first optional request.",
    ),
    (
        Choose(Goal(ambitions::Action::Accept)),
        "Accept a petition",
        "Meet the condition at three consecutive midnight reviews.",
    ),
    (
        Choose(GoalsPage(1)),
        "Support research",
        "Compare our progress with the cost of a wonder.",
    ),
    (
        Choose(Goal(ambitions::Action::Study)),
        "Set a research priority",
        "Compare the discoveries with the needs of your farms.",
    ),
    (
        Choose(GoalsPage(8)),
        "Review civilization",
        "Decide which requirement needs attention in the next era.",
    ),
    (
        Choose(Tray(3)),
        "Find civic landmarks",
        "The great institutions need culture, research and residents.",
    ),
    (
        Choose(Tray(7)),
        "Browse more services",
        "Look beyond everyday clinics and schools.",
    ),
    (
        Choose(Civic(civic::Action::Catalogue(true))),
        "Check Signatures",
        "Compare the available institutions across all three cultures.",
    ),
    (
        Choose(Graduate),
        "The next council",
        "The town is yours to guide. Its people will choose their own paths.",
    ),
];

pub(super) fn prepare(g: &mut Meadow, n: u8) {
    let site = tile(44, 46).unwrap();
    g.city = City::new_game(46, [36, 12, 16, 30, 24]);
    let c = &mut g.city;
    if n == 9 {
        for (x, z, u, v, k) in [
            (43, 46, 50, 46, Road),
            (55, 46, 58, 46, Road),
            (43, 47, 48, 49, Homes),
            (55, 47, 58, 50, Farms),
        ] {
            c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
        }
        for _ in 0..205 {
            c.step();
        }
    } else {
        c.author(creator::Action::Village, site, site).unwrap();
        if n == 11 {
            let school = tile(44, 45).unwrap();
            c.edit(school, school, School);
            c.place_service(tile(51, 44).unwrap(), services::Kind::Guild)
                .unwrap();
        }
        while c.day() < if n == 11 { 96 } else { 4 } {
            c.step();
        }
    }
    g.lesson_camera();
}
pub(super) fn resolve(g: &Meadow, b: Button) -> Button {
    if b == GoVenue(SIZE) {
        return g.city.next_arena(g.selected).map_or(b, GoVenue);
    }
    if g.settlement() && b == Journal(0) {
        return g
            .city
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| Some(r.home) == g.selected)
            .map_or(b, |(&pid, _)| Journal(pid));
    }
    if b == Appoint(None) && (g.training.number == 11 || g.training.journey == 11) {
        Appoint(g.city.advisor_lines(g.desk, g.selected, g.nominee).1)
    } else {
        b
    }
}
pub(super) fn ready(g: &Meadow, id: u8) -> bool {
    match id {
        90 => {
            g.city.world.economy.received > 0
                && g.city.total.staffed[Commerce.service().unwrap()] > 0
        }
        100 => g.city.day() >= 5,
        _ => false,
    }
}

impl Meadow {
    pub(super) fn field_plot(&self) -> Option<(Id, Id, &'static str)> {
        Some(match self.training.number {
            1 => (
                tile(45, 43)?,
                tile(47, 45)?,
                "Drag across the new homes opposite the street.",
            ),
            2 => (
                tile(53, 44)?,
                tile(54, 45)?,
                "Drag across an elven market site beside the road.",
            ),
            5 => (
                tile(51, 45)?,
                tile(51, 45)?,
                "Place the human school on the empty roadside site.",
            ),
            _ => return None,
        })
    }
    pub(super) fn master(&mut self) {
        self.training.progress.mastered = true;
        self.training.progress.applied = true;
        self.training.practical = false;
        self.apply_challenge(self.training.number);
        self.checkpoint();
    }
    pub(super) fn field_stroke(&mut self, a: Id, b: Id) {
        if let Some((x, y, _)) = self.field_plot() {
            if area(a, b, Inspect) == area(x, y, Inspect) || (a == y && b == x) {
                self.master()
            } else {
                self.training.attempts = self.training.attempts.saturating_add(1);
                self.hud = true;
            }
        }
    }
}
pub(super) fn placement(g: &Meadow, c: &mut Canvas<Button>) {
    if let Some((a, b, prompt)) = g.field_plot() {
        for id in area(a, b, Inspect) {
            let p = point(id);
            let (x, y) = project(g, p - V::new(0.8, 0., 0.8));
            let (u, v) = project(g, p + V::new(0.8, 0., 0.8));
            outline(c, [x, y, u - x, v - y], 0.8);
        }
        ribbon::frame(c, [302., 475., 675., 51.]);
        c.text(
            320.,
            490.,
            1,
            if g.training.attempts > 0 && a != b {
                "Cover all gold tiles, corner to corner."
            } else {
                prompt
            },
            WHITE,
        );
    }
}
pub(super) fn outcome(g: &Meadow, c: &mut Canvas<Button>, i: usize) {
    let f = &g.city.world.finance;
    let e = &g.city.world.economy;
    let detail = match (g.training.number, i) {
        (9, 0..=4) => format!(
            "Missed portions {}   /   Residents {}",
            e.relief.missed, g.city.total.people
        ),
        (9, 11..=13) => format!(
            "Delivered {}   /   Staffed markets {}",
            e.received,
            g.city.total.staffed[Commerce.service().unwrap()]
        ),
        (10, 0..=10) => format!(
            "Cash {}   Debt {}   Bonds {}   Net {:+}",
            f.cash, f.debt, f.bonds, f.net
        ),
        (11, 4..=18) if !g.message.is_empty() => g.message.chars().take(62).collect(),
        _ => return,
    };
    ribbon::frame(c, [310., 488., 585., 51.]);
    c.text(324., 504., 0, &detail, GOLD);
}

#[test]
fn economic_outcomes() {
    for n in 9..=11 {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        assert!(g.begin_chapter(n, Default::default(), false));
        if n == 9 {
            assert!(g.city.world.economy.relief.missed > 0);
        }
        while g.lesson.unwrap() + 1 < g.steps().len() {
            let index = g.lesson.unwrap();
            g.exercise_step();
            if n == 11 {
                let expected = match index {
                    1 => "Government",
                    4 => "Appointed",
                    7 => "Guild fairs",
                    10 => "Terms offered",
                    11 => "Signed",
                    13 => "Accepted",
                    15 => "Changed priority",
                    _ => continue,
                };
                assert!(
                    g.message.starts_with(expected),
                    "{index} {} {:?}",
                    g.message,
                    g.city.culture_lines(None)
                );
            }
        }
        let w = &g.city.world;
        match n {
            9 => assert!(w.economy.received > 0),
            10 => assert_eq!((w.finance.debt, w.finance.bonds), (2000, 2000)),
            _ => assert!(g
                .city
                .advisor_lines(0, None, 0)
                .0
                .iter()
                .any(|s| s.starts_with("Officer "))),
        }
    }
}
