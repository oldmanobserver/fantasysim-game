//! Decisions and outcome checks for the player's live town.
use super::*;
impl Meadow {
    pub(super) fn snapshot(&self) -> [i64; 4] {
        let t = &self.city.total;
        let f = &self.city.world.finance;
        [
            t.people.into(),
            if self.training.journey == 8 {
                self.city.planning_totals(None).hungry.into()
            } else {
                t.households.into()
            },
            f.cash,
            f.net,
        ]
    }
    pub(super) fn journey_speed(&self) -> u32 {
        match (self.training.journey, self.lesson) {
            (7, Some(8)) => 240,
            (7, Some(10)) => 8,
            (6, _) => 45,
            (9..=10, _) => 120,
            (12..=15, _) => 24,
            _ => 16,
        }
    }
    pub(super) fn mission_ready(&mut self) -> bool {
        let Some(i) = self.lesson else { return false };
        let elapsed = self
            .city
            .world
            .ticks
            .saturating_sub(self.training.start_tick);
        let k = self.training.journey;
        let c = &self.city;
        let t = &c.total;
        let built = |x, z| {
            c.world
                .lots
                .get(&tile(x, z).unwrap())
                .is_some_and(|l| l.built())
        };
        let ready = match self.steps()[i].0 {
            Run(id) => self.expansion_ready(id),
            Wait => match k {
                1 => built(57, 47) && t.staffed[2] > 0,
                2 => built(59, 47),
                3 => {
                    (built(61, 47) && built(63, 47))
                        || (elapsed >= 72 && c.total.elves > 0 && c.total.dwarves > 0)
                }
                4 => built(65, 47) && t.staffed[1] > 0,
                5 => {
                    built(60, 45)
                        && t.staffed[if self.training.decision == 11 { 4 } else { 3 }] >= 1
                }
                6 => elapsed >= 360,
                7 if i == 3 => c.next_arena(None).is_some_and(|a| c.arena_open(a)),
                7 if i == 8 => {
                    c.match_day()
                        && (1090..1260).contains(&c.minute())
                        && c.next_arena(None).is_some_and(|a| c.arena_open(a))
                }
                7 => c.minute() >= 1260,
                8 => {
                    elapsed >= 90
                        && (built(20, 47) || t.needs[0] == 0)
                        && (c.planning_totals(None).hungry == 0 || elapsed >= 720)
                }
                9 | 10 => c.minute() == 0,
                _ => false,
            },
            _ => return false,
        };
        if ready && (elapsed >= 24 || k >= 7) {
            return true;
        }
        if elapsed >= if k == 7 && i == 8 { 5040 } else { 1440 } {
            self.paused = true;
            self.training.error = "Check roads and staff in Free play. Resume from F1.";
        }
        false
    }
    pub(super) fn decide(&mut self, n: u8, v: u8) {
        if !choices(n).iter().any(|&(_, id)| id == v) {
            return;
        }
        if v == 0 {
            self.training.error = "The Guild needs both 100 crowns and 50 trust. Try again.";
            self.hud = true;
            return;
        }
        self.training.decision = v;
        match v {
            10 | 11 => self.act(Tool(if v == 10 { Clinic } else { School })),
            14 => self.act(Money(finance::Action::TaxUp)),
            17 => self.act(Money(finance::Action::FundingDown)),
            15 => self.act(Money(finance::Action::TaxDown)),
            19 => self.act(ProtestPolicy),
            16 => self.act(Goal(ambitions::Action::Accept)),
            20 => {
                self.free_guide();
                return;
            }
            _ => {}
        }
        self.advance();
    }
    pub(super) fn results(&self) -> String {
        let c = &self.city;
        let t = &c.total;
        let f = &c.world.finance;
        let e = &c.world.economy;
        match self.training.journey {
            1 => format!(
                "Workshops staffed  {} of {}    /    Tools  {}",
                t.staffed[2], t.open[2], e.tools
            ),
            2 => format!(
                "Homes  {} to {}    /    Residents  {} to {}",
                self.training.before[1], t.households, self.training.before[0], t.people
            ),
            3 => format!(
                "Elves  {}    /    Dwarves  {}    /    All residents  {}",
                t.elves, t.dwarves, t.people
            ),
            4 => format!(
                "Stone crossing    /    Shops staffed {}    /    Meals delivered {}",
                t.staffed[1], e.received
            ),
            8 if self.training.before[1] == 0 && c.planning_totals(None).hungry == 0 => format!(
                "All homes fed    /    Emergency limit {} meals    /    Farms open {}",
                e.relief.policy.cap(),
                t.open[0]
            ),
            8 => format!(
                "Hungry homes  {} to {}    /    Emergency imports  {}",
                self.training.before[1],
                c.planning_totals(None).hungry,
                e.relief.imported
            ),
            5 => format!(
                "Clinics staffed  {} of {}    /    Schools staffed  {} of {}",
                t.staffed[3], t.open[3], t.staffed[4], t.open[4]
            ),
            6 => format!(
                "Residents  {}    /    With jobs  {}",
                t.people,
                e.residents.values().filter(|r| r.job.is_some()).count()
            ),
            7 => c
                .next_arena(None)
                .map(|id| {
                    c.venue_lines(id)
                        .into_iter()
                        .skip(5)
                        .collect::<Vec<_>>()
                        .join("    /    ")
                })
                .unwrap_or_default(),
            9 => format!(
                "Profit / loss  {} to {}    /    Treasury  {} to {}",
                self.training.before[3], f.net, self.training.before[2], f.cash
            ),
            10 => format!("Tax  {}%    /    {}", f.tax, c.politics_lines()[0]),
            11 => {
                if self.training.decision == 16 {
                    c.world
                        .ambitions
                        .prompt()
                        .unwrap_or_else(|| "No outstanding petitions".into())
                } else {
                    "Petition left for later".into()
                }
            }
            _ => self.expansion_stats(),
        }
    }
}
fn choices(n: u8) -> &'static [(&'static str, u8)] {
    match n {
        1 => &[("Commons", 0), ("Guild", 1)],
        10 => &[("Clinic", 10), ("School", 11)],
        12 => &[("Fast forward", 12), ("Free play", 20)],
        13 => &[("Watch match", 13)],
        14 => &[("Raise tax", 14), ("Trim funding", 17), ("Hold steady", 18)],
        15 => &[("Cut tax", 15), ("Cycle policy", 19), ("Hold steady", 18)],
        16 => &[("Accept", 16), ("Decide later", 18)],
        _ => &[],
    }
}
pub(super) fn options(g: &Meadow, c: &mut Canvas<Button>, n: u8) {
    let opts = choices(n);
    let w = 554. / opts.len() as f32;
    ribbon::frame(c, [246., 192., 578., 123.]);
    let f = &g.city.world.finance;
    let label = match n {
        1 => g.city.practice_ballot(),
        10 => format!(
            "Need  /  Clinics {}     Schools {}     Funds {}",
            g.city.total.needs[3], g.city.total.needs[4], f.cash
        ),
        12 => g.city.skyball_status(),
        13 => g.results(),
        15 => g.city.politics_lines()[0].clone(),
        16 => g
            .city
            .world
            .ambitions
            .prompt()
            .unwrap_or_else(|| "No current petition".into()),
        _ => format!(
            "Tax {}%    /    Funding {}%    /    Profit / loss {}",
            f.tax, f.funding, f.net
        ),
    };
    c.center(535., 206., 0, &label, GOLD);
    for (i, &(label, id)) in opts.iter().enumerate() {
        c.button(
            [260. + i as f32 * w, 235., w - 8., 39.],
            label,
            CivicAnswer(id),
            false,
        );
    }
    c.center(
        535.,
        285.,
        0,
        if !g.training.error.is_empty() {
            g.training.error
        } else if n == 1 {
            "Practice vote    /    No policy changes"
        } else {
            "Your decision carries into free play"
        },
        WHITE,
    );
}

pub(super) fn needs(g: &Meadow, c: &mut Canvas<Button>) {
    ribbon::frame(c, [358., 185., 480., 222.]);
    c.center(598., 203., 1, "City needs", GOLD);
    c.text(380., 234., 0, "Service", SOFT);
    c.text(540., 234., 0, "Staffed / Open", SOFT);
    c.text(730., 234., 0, "Needed", SOFT);
    let d = &g.city.total;
    let planning = g.city.planning_totals(None);
    for (i, label) in ["Farms", "Commerce", "Industry", "Healthcare", "Education"]
        .iter()
        .enumerate()
    {
        let y = 261. + i as f32 * 27.;
        c.text(380., y, 0, label, WHITE);
        c.text(
            540.,
            y,
            0,
            &format!("{} / {}", d.staffed[i], d.open[i]),
            WHITE,
        );
        c.text(
            730.,
            y,
            0,
            &planning.services[i].need.to_string(),
            if planning.services[i].need > 0 {
                GOLD
            } else {
                WHITE
            },
        );
    }
    c.buttons.push(([358., 185., 480., 222.], Ignore));
}
