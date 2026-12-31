//! Later chapters run against the live town, including existing projects and pledges.
use super::*;
use breach::Command as Defense;
use history::Action as Record;
use legacy::Action as Pledge;

pub(super) const NEIGHBORS: &[Step] = &[
    (
        Choose(Tool(Inspect)),
        "A buyer beyond the valley",
        "Copperdeep buys cargo from staffed shops. Inspect your trade route.",
    ),
    (
        Paint(55, 46, 55, 46),
        "Where should carts leave town?",
        "Select the road beside the market. The shop must share its road network.",
    ),
    (
        Choose(SetGate),
        "Set a trading gate",
        "Mark this road as the gate. Find Regional trade under Treasury and Economy.",
    ),
    (
        Choose(Region(0)),
        "Meet the neighbors",
        "Visit Haven to see where grain comes from. Copperdeep makes tools.",
    ),
    (
        Choose(Region(6)),
        "Follow a farm family",
        "Follow a household and look for its fields along the road.",
    ),
    (
        Choose(Region(3)),
        "Invest in a neighbor",
        "Return to the Vale to invest in one of your neighbors.",
    ),
    (
        Choose(Region(5)),
        "Which project will you back?",
        "Invest 100 crowns in a mill for Haven or a forge for Copperdeep.",
    ),
    (
        Choose(Circuit),
        "Arrange weekly trade",
        "Each load costs 12 crowns. Copperdeep pays 18 on delivery.",
    ),
    (
        Run(120),
        "The market sends its first load",
        "Watch the route. A closed border or a missing worker can delay departure.",
    ),
    (
        Choose(Region(2)),
        "Ride with the merchants",
        "Track the caravan across the border to see who buys your goods.",
    ),
    (
        Run(121),
        "Wait for payment",
        "A successful sale earns six crowns and builds goodwill.",
    ),
    (
        Choose(Region(3)),
        "Bring the news home",
        "Return to the Vale. Manage future orders under Council and Diplomacy.",
    ),
    (
        Choose(Tray(9)),
        "Meet the council",
        "Your first sale opens a conversation about longer term trade.",
    ),
    (
        Choose(Tray(11)),
        "Negotiate with your neighbors",
        "Read the border terms and the cost of a pact.",
    ),
    (
        Choose(Foreign(diplomacy::Action::Propose)),
        "Propose an agreement",
        "Compare what each side will provide before ratifying.",
    ),
    (
        Choose(Foreign(diplomacy::Action::Accept)),
        "Ratify the pact",
        "Accept the terms to make this agreement part of your town.",
    ),
    (
        Choose(Graduate),
        "Our Neighbors",
        "Your trade route can keep earning money while you explore.",
    ),
];
pub(super) const FRONTIER: &[Step] = &[
    (
        Choose(Tray(5)),
        "What lies beyond the street?",
        "Look for Exploration in City. A company can bring back lost knowledge.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Plan a survey",
        "Leave attacks off for a peaceful search. Keep a trail clear to the road.",
    ),
    (
        Choose(Breach(Defense::Page(breach::Tab::Frontiers))),
        "Read the frontier map",
        "Survey open land near your roads. The scouts will mark a ruin.",
    ),
    (
        Choose(Breach(Defense::Scout)),
        "Send scouts for 40 crowns",
        "Watch for a company to take the trail from the nearest road.",
    ),
    (
        Run(122),
        "Track the search",
        "The company searches the ruins. Finding a relic is only half the journey.",
    ),
    (
        Run(123),
        "Bring the discovery home",
        "Explorers need a clear return trip before your town earns research.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Record the discovery",
        "Read the reward before leaving Exploration. The museum keeps the record.",
    ),
    (
        Choose(Graduate),
        "Beyond the Frontier",
        "Research comes from discoveries that reach your town safely.",
    ),
];
pub(super) const PROTECT: &[Step] = &[
    (
        Choose(Tray(3)),
        "Guard the route home",
        "Defend the explorers by building a Keep on their road network.",
    ),
    (
        Choose(Estate(CastleKind::Keep)),
        "Plan a watch post",
        "A Keep costs 900 crowns and needs a worker. A Refuge shelters residents.",
    ),
    (
        Paint(47, 44, 47, 44),
        "Choose a watch post",
        "Center the Keep on a gold square. The entrance needs road access.",
    ),
    (
        Run(124),
        "Put a guard on duty",
        "Construction needs a road. A resident without a job can join the patrol.",
    ),
    (
        Choose(Follow(Focus::Patrol(0))),
        "Follow the patrol",
        "Track the guard along the road. Patrols help nearby explorers face danger.",
    ),
    (
        Run(125),
        "Watch the guard move",
        "Roads link a Keep to more than one neighborhood. Watch the guard travel.",
    ),
    (
        Choose(Graduate),
        "Protecting the Realm",
        "Check the Keep for staffing and patrols before enabling threats.",
    ),
];
pub(super) const LEGACY: &[Step] = &[
    (
        Choose(Tray(5)),
        "Who will inherit the valley?",
        "Look in City for Generations. A deed records who owns a home.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Read a household deed",
        "Look for an owner and an heir. The first families are making history.",
    ),
    (
        Choose(History(Record::NextHome)),
        "Compare two homes",
        "Choose another household. When ownership changes, its deed keeps the story.",
    ),
    (
        Choose(History(Record::Page(3))),
        "Visit the museum",
        "The museum records what explorers brought home from the frontier.",
    ),
    (
        Choose(History(Record::Page(4))),
        "Read the relic record",
        "Compare the company and reward with the expedition you watched.",
    ),
    (
        Choose(History(Record::Locate)),
        "Trace the discovery",
        "Visit the original site. Your settlement and the ruin share a history.",
    ),
    (
        Choose(History(Record::Toggle)),
        "What will your town stand for?",
        "Leave Generations to choose a promise for your descendants.",
    ),
    (
        Choose(GoalsPage(6)),
        "Plan a legacy",
        "Find Pledges under Goals. Each promise has its own target and reward.",
    ),
    (
        Choose(Legacy(Pledge::Pledge)),
        "Make a pledge",
        "Use Next pledge to compare targets. Choose Pledge to begin counting progress.",
    ),
    (
        Choose(Graduate),
        "A Lasting Legacy",
        "Your town has a future. Watch your promise grow in Free play.",
    ),
];
// End of expansion

impl Meadow {
    fn watch_post(&self) -> Option<Id> {
        self.city
            .world
            .castle
            .estates
            .iter()
            .find_map(|(&id, e)| (e.kind == CastleKind::Keep).then_some(id))
    }

    pub(super) fn sites_for_keep(&self) -> impl Iterator<Item = i32> + '_ {
        (44..=65).filter(|&x| {
            self.city
                .world
                .lots
                .get(&tile(x, 46).unwrap())
                .is_some_and(|l| l.kind.road())
                && self
                    .city
                    .estate_preview(tile(x, 44).unwrap(), CastleKind::Keep)
                    .is_ok_and(|ids| {
                        ids.iter().all(|id| {
                            !self.city.world.lots.contains_key(id)
                                && self.city.service_at(*id).is_none()
                        })
                    })
        })
    }

    pub(super) fn expansion_step(&self, step: Step) -> Step {
        let (_, title, body) = step;
        match (self.training.journey, step.0) {
            (12, Paint(..)) => {
                if let Some(x) = (43i32..=66)
                    .filter(|x| {
                        let id = tile(*x, 46).unwrap();
                        self.city.world.trade.depot != Some(id)
                            && self.city.world.lots.get(&id).is_some_and(|l| l.kind.road())
                    })
                    .min_by_key(|x| x.abs_diff(55))
                {
                    (Paint(x, 46, x, 46), title, body)
                } else {
                    (
                        Choose(LeaveLesson),
                        "Restore your street",
                        "Use Free play to connect a staffed market to the road.",
                    )
                }
            }
            (14, Paint(..)) => {
                if let Some(x) = self.sites_for_keep().next() {
                    (Paint(x, 44, x, 44), title, body)
                } else {
                    (Choose(LeaveLesson),"A Keep needs space","In Free play, clear a roadside square three tiles wide and save 900 crowns.")
                }
            }
            (14, Choose(Follow(_))) => self
                .watch_post()
                .map_or(step, |id| (Choose(Follow(Focus::Patrol(id))), title, body)),
            _ => step,
        }
    }

    pub(super) fn expansion_alternative(&self, expected: Button, b: Button) -> bool {
        matches!(
            (self.training.journey, expected, b),
            (12, Region(5), Region(4)) | (15, Legacy(Pledge::Pledge), Legacy(Pledge::NextGoal))
        )
    }

    // Changes of selection alone never count as a successful order.
    pub(super) fn expansion_action(&mut self, b: Button) -> bool {
        let previous_sites = self.city.world.wilds.ruins.len();
        self.act(b);
        let w = &self.city.world;
        let issue = match b {
            SetGate if w.trade.gate.is_none() || w.trade.gate != self.selected => {
                "Finish the current trade trip first."
            }
            Region(n @ 4..=5) if !self.city.reaches()[usize::from(n - 4)].works => {
                "Check funds and open borders."
            }
            Breach(Defense::Scout) if w.wilds.ruins.len() == previous_sites => {
                "Check open land and funding."
            }
            Legacy(Pledge::NextGoal) => {
                self.hud = true;
                return false;
            }
            Legacy(Pledge::Pledge) if self.city.total.people == 0 => {
                "Invite residents before pledging."
            }
            _ => return true,
        };
        self.training.error = issue;
        self.hud = true;
        false
    }

    pub(super) fn enter_expansion_step(&mut self, i: usize) {
        let trip = &self.city.world.neighbors.circuit;
        match (self.training.journey, self.steps()[i].0) {
            (12, Choose(SetGate)) => self.act(Tray(23)),
            (12, Choose(Region(0))) => self.act(Tray(30)),
            (12, Choose(Region(5))) if !self.city.reaches().iter().any(|r| r.works) => {
                self.act(Tray(30))
            }
            (12, Choose(Region(5))) => {
                self.act(Tray(30));
                self.advance();
            }
            (12, Choose(Circuit)) if trip.enabled => self.advance(),
            (13, Choose(Breach(Defense::Scout))) if !self.city.world.wilds.ruins.is_empty() => {
                self.advance()
            }
            (12, Choose(Region(2))) if trip.origin.is_none() => {
                // A previously completed trip has no moving caravan to follow.
                self.act(Region(1));
                self.advance();
            }
            (14, Choose(Estate(_)) | Paint(..)) if self.watch_post().is_some() => self.advance(),
            (14, Run(124)) => {
                self.act(Tool(Inspect));
                self.selected = self.watch_post();
            }
            (15, Choose(History(Record::Locate)))
                if !self
                    .city
                    .world
                    .wilds
                    .ruins
                    .iter()
                    .any(|r| r.returned.is_some()) =>
            {
                self.advance()
            }
            (15, Choose(GoalsPage(6))) => self.act(Tray(8)),
            _ => {}
        }
    }

    pub(super) fn expansion_ready(&self, id: u8) -> bool {
        let w = &self.city.world;
        let trip = &w.neighbors.circuit;
        match id {
            120 => trip.sold() > 0 || trip.origin.is_some() && trip.position >= 48,
            121 => trip.sold() > 0,
            122 => w.wilds.ruins.last().is_some_and(|r| r.found.is_some()),
            123 => w.wilds.ruins.last().is_some_and(|r| r.returned.is_some()),
            124 => self
                .watch_post()
                .is_some_and(|i| w.castle.estates[&i].patrol.is_some()),
            125 => w.ticks.saturating_sub(self.training.start_tick) >= 96,
            _ => false,
        }
    }

    pub(super) fn expansion_status(&self, id: u8) -> String {
        let w = &self.city.world;
        match id {
            120 | 121 => self.city.circuit_state().into(),
            122 | 123 => w.wilds.ruins.last().map_or_else(
                || "Clear land by a road for a survey".into(),
                |r| {
                    if r.found.is_some() {
                        format!("Returning with {}", r.relic())
                    } else if r.company.is_some() {
                        "Searching the ruins".into()
                    } else {
                        self.city.departure_status(r, self.paused).into()
                    }
                },
            ),
            124 => "Keep needs a road and an idle worker".into(),
            _ => "Watching the patrol route".into(),
        }
    }

    pub(super) fn expansion_stats(&self) -> String {
        let w = &self.city.world;
        match self.training.journey {
            12 => format!(
                "Loads sold {}    /    Trading profit {} crowns",
                w.neighbors.circuit.sold(),
                w.neighbors.circuit.sold() * 6
            ),
            13 => w.wilds.ruins.last().map_or_else(String::new, |r| {
                format!("{}    /    {} research earned", r.relic(), r.reward())
            }),
            14 => self.watch_post().map_or_else(String::new, |id| {
                format!(
                    "Keep staff {}    /    Road defense +{}",
                    w.castle.estates[&id].staff,
                    self.city
                        .estate_road(id)
                        .map_or(0, |road| self.city.guard_bonus(road))
                )
            }),
            _ => self.city.legacy_lines(2)[0].clone(),
        }
    }
}

#[test]
fn late_chapters_from_first_street() {
    use super::playtest::click;
    let mut town = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    town.size = (1280, 720);
    town.walk_opening(29);
    town.training.completed = 4095;
    let homes = town.city.total.households;
    for n in 12..=15 {
        town.lesson_action(Journey(n));
        assert_eq!(town.training.journey, n);
        if n == 12 {
            for _ in 0..6 {
                town.exercise_step();
            }
            click(&mut town, Region(4));
            assert!(town.city.reaches()[0].works);
        }
        if n == 15 {
            for _ in 0..8 {
                town.exercise_step();
            }
            let first = town.city.legacy_lines(2)[0].clone();
            click(&mut town, Legacy(Pledge::NextGoal));
            assert_ne!(first, town.city.legacy_lines(2)[0]);
        }
        town.walk_visit();
        assert!(town.journey_end());
        assert!(town.city.encode().is_ok());
        town.lesson_action(ExploreBack);
    }
    assert!(town.city.total.households >= homes);
    assert!(town.city.world.neighbors.circuit.sold() > 0);
    assert!(town
        .city
        .world
        .wilds
        .ruins
        .iter()
        .any(|r| r.returned.is_some()));
    assert_eq!(town.city.world.castle.estates.len(), 1);
    // Revisiting a lesson should reuse its working Keep and preserve our pledge.
    town.lesson_action(Journey(14));
    town.walk_visit();
    assert_eq!(town.city.world.castle.estates.len(), 1);
    assert!(town.city.legacy_lines(2)[2].starts_with("Pledged day"));
}
