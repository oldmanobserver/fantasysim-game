//! Council hearings. Daily reviews use the latest town snapshot, including
//! during projection. Only explicit player decisions can spend city funds.
use super::*;

const WINDOW: u64 = 3;
const TERM: u64 = 10;
const INTERVAL: u64 = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum Issue {
    Bread,
    Clinic,
    Guild,
    Academy,
    Welcome,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum Vote {
    First,
    Second,
    Delegated,
}

struct Plan {
    name: &'static str,
    fee: i64,
    study: Option<usize>,
    joy: i32,
    wealth: i32,
}
impl Issue {
    fn title(self) -> &'static str {
        match self {
            Self::Bread => "Bread prices",
            Self::Clinic => "Healers on call",
            Self::Guild => "Guild contracts",
            Self::Academy => "School funding request",
            Self::Welcome => "New neighbors",
        }
    }
    fn cause(self) -> &'static str {
        match self {
            Self::Bread => "Meals missed at last serving",
            Self::Clinic => "No staffed clinic at opening",
            Self::Guild => "Workshop crews ask for bonuses",
            Self::Academy => "Schools seek a research grant",
            Self::Welcome => "Residents request a town fair",
        }
    }
    fn plan(self, vote: Vote) -> Plan {
        use Issue::*;
        use Vote::*;
        let (name, fee, study, joy, wealth) = match (self, vote) {
            (Bread, First) => ("Family grants", 100, None, 14, -2),
            (Bread, Second) => ("Seed trials", 50, Some(0), -3, 6),
            (Clinic, First) => ("Visiting medics", 120, Some(2), 10, 0),
            (Clinic, Second) => ("Volunteer rounds", 0, None, 6, -6),
            (Guild, First) => ("Crew bonuses", 80, None, 13, -5),
            (Guild, Second) => ("Forge trials", 0, Some(1), -8, 11),
            (Academy, First) => ("Medical grants", 95, Some(2), 8, 2),
            (Academy, Second) => ("Guild tuition", 0, Some(1), -6, 7),
            (Welcome, First) => ("Public banquet", 75, None, 12, 1),
            (Welcome, Second) => ("Trader stalls", 0, None, -4, 9),
            (Bread | Clinic, Delegated) => ("Mutual support", 0, None, 2, -3),
            (_, Delegated) => ("Local sponsors", 0, None, -2, 2),
        };
        Plan {
            name,
            fee,
            study,
            joy,
            wealth,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ruling {
    issue: Issue,
    vote: Vote,
    on: u64,
    spent: i64,
    relief: i64,
    study: u32,
}
#[derive(Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Hearings {
    pending: Option<(Issue, u64)>,
    history: VecDeque<Ruling>,
    manual: u32,
}
impl Hearings {
    pub(super) fn active(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn effects(&self, day: u64) -> (i32, i32) {
        if let Some(r) = self.history.back() {
            if day > r.on && day <= r.on + TERM {
                let p = r.issue.plan(r.vote);
                return (p.joy, p.wealth);
            }
        }
        (0, 0)
    }
    fn record(&mut self, r: Ruling) {
        self.pending = None;
        if r.vote != Vote::Delegated {
            self.manual = self.manual.saturating_add(1);
        }
        if self.history.len() == 4 {
            self.history.pop_front();
        }
        self.history.push_back(r);
    }
    pub(super) fn valid(&self, day: u64) -> bool {
        if self.history.len() > 4 || u64::from(self.manual) > day.div_ceil(INTERVAL) {
            return false;
        }
        let mut next = 2;
        let mut manual = 0;
        for r in &self.history {
            let p = r.issue.plan(r.vote);
            if r.on < next
                || r.on > day
                || (r.spent != 0 && r.spent != p.fee)
                || !(0..=p.fee).contains(&r.relief)
                || (r.relief > 0 && (r.issue != Issue::Bread || r.vote != Vote::First))
                || r.study > 15
                || (p.study.is_none() && r.study != 0)
            {
                return false;
            }
            manual += u32::from(r.vote != Vote::Delegated);
            next = r.on + INTERVAL;
        }
        manual <= self.manual
            && self
                .pending
                .is_none_or(|(_, opened)| opened >= next && opened <= day && day < opened + WINDOW)
    }
}
pub struct HearingOption {
    pub name: &'static str,
    pub cost: i64,
    pub joy: i32,
    pub wealth: i32,
    pub extra: Option<String>,
}
impl City {
    pub fn hearing_options(&self) -> Option<(&'static str, [HearingOption; 3])> {
        let a = &self.world.ambitions;
        let (issue, _) = a.hearings.pending?;
        let options = [Vote::First, Vote::Second, Vote::Delegated].map(|vote| {
            let p = issue.plan(vote);
            let extra = if issue == Issue::Bread && vote == Vote::First {
                Some("20 crowns each for up to 5 homes".into())
            } else {
                p.study.map(|i| {
                    format!(
                        "{} research +{}",
                        FIELDS[i],
                        (STUDY - a.discoveries[i]).min(15)
                    )
                })
            };
            HearingOption {
                name: p.name,
                cost: if self.world.finance.unlimited {
                    0
                } else {
                    p.fee
                },
                joy: p.joy,
                wealth: p.wealth,
                extra,
            }
        });
        Some((issue.cause(), options))
    }

    pub fn rulings(&self) -> u32 {
        self.world.ambitions.hearings.manual
    }
    pub(super) fn hearing_day(&mut self, day: u64) {
        let w = &mut self.world;
        let h = &mut w.ambitions.hearings;
        if let Some((issue, opened)) = h.pending {
            if day >= opened + WINDOW || self.total.people == 0 {
                h.record(Ruling {
                    issue,
                    on: day,
                    vote: Vote::Delegated,
                    spent: 0,
                    study: 0,
                    relief: 0,
                });
            }
            return;
        }
        if day < 2
            || (w.settlement_source.is_some() && self.total.people < 16)
            || self.total.people == 0
            || h.history.back().is_some_and(|r| day < r.on + INTERVAL)
        {
            return;
        }
        use Issue::*;
        let eligible = [
            (Bread, w.economy.relief.missed > 0),
            (Clinic, self.total.staffed[3] == 0),
            (Guild, self.total.staffed[2] > 0),
            (Academy, self.total.staffed[4] > 0),
            (Welcome, true),
        ];
        // Bring neglected groups to the front without repeating the same
        // complaint whenever a city faces several simultaneous pressures.
        if let Some((issue, _)) = eligible
            .into_iter()
            .filter(|(_, ok)| *ok)
            .min_by_key(|(i, _)| {
                h.history
                    .iter()
                    .rev()
                    .find(|r| r.issue == *i)
                    .map_or(0, |r| r.on)
            })
        {
            h.pending = Some((issue, day));
        }
    }
    pub(super) fn rule_on_event(&mut self, action: Action) -> Result<&'static str, String> {
        let (issue, _) = self
            .world
            .ambitions
            .hearings
            .pending
            .ok_or("No open hearing.")?;
        let vote = match action {
            Action::EventA => Vote::First,
            Action::EventB => Vote::Second,
            Action::EventWait => Vote::Delegated,
            _ => return Err("Unknown decision.".into()),
        };
        let p = issue.plan(vote);
        let on = self.day();
        let spent = if self.world.finance.unlimited {
            0
        } else {
            p.fee
        };
        if self.world.finance.cash < spent {
            return Err("Not enough crowns. Try the council.".into());
        }
        self.checkpoint();
        let w = &mut self.world;
        w.finance.cash -= spent;
        // Money changes hands without creating any food or bypassing shoppers.
        // Unclaimed funds cover the relief office. Unlimited play sources grants
        // from outside the city just like other public subsidies.
        let mut relief = 0;
        if issue == Issue::Bread && vote == Vote::First {
            let mut accounts: Vec<_> = w.finance.households.values_mut().collect();
            accounts.sort_by_key(|h| h.cash);
            for h in accounts.into_iter().take(5) {
                if h.cash < 1_000 {
                    h.cash += 20;
                    relief += 20;
                }
            }
        }
        w.finance.outside += spent - relief;
        let a = &mut w.ambitions;
        let study = p.study.map_or(0, |i| {
            let add = (STUDY - a.discoveries[i]).min(15);
            a.discoveries[i] += add;
            a.grants[i] += add;
            add
        });
        a.hearings.record(Ruling {
            issue,
            vote,
            on,
            spent,
            study,
            relief,
        });
        Ok("Ruling recorded. City scores change at next review.")
    }
    pub fn event_prompt(&self) -> Option<String> {
        let (issue, opened) = self.world.ambitions.hearings.pending?;
        Some(format!(
            "{} / Decide by Day {}",
            issue.title(),
            opened + WINDOW - 1
        ))
    }
    pub fn hearing_deadline(&self) -> Option<(&'static str, u64)> {
        let (issue, opened) = self.world.ambitions.hearings.pending?;
        Some((issue.title(), opened + WINDOW - 1))
    }
    pub fn event_lines(&self) -> Vec<String> {
        let a = &self.world.ambitions;
        let h = &a.hearings;
        let f = &self.world.finance;
        let mut lines = vec![if f.unlimited {
            "Unlimited funds".into()
        } else {
            format!("Treasury   {} crowns", f.cash)
        }];
        if let Some((issue, opened)) = h.pending {
            lines.push(format!("{}   Day {}", issue.title(), opened));
            lines.push(issue.cause().into());
            lines.push(format!("Council acts on Day {}", opened + WINDOW));
            lines.push("10 days of joy and prosperity".into());
            if issue == Issue::Bread {
                lines.push("A gives up to 5 homes 20 crowns each".into());
            }
            for (key, vote) in [
                ("A", Vote::First),
                ("B", Vote::Second),
                ("Council", Vote::Delegated),
            ] {
                let p = issue.plan(vote);
                let cost = if f.unlimited { 0 } else { p.fee };
                lines.push(format!("{key}   {}   {cost} crowns", p.name));
                lines.push(format!("Joy {:+}  Prosperity {:+}", p.joy, p.wealth));
                if let Some(i) = p.study {
                    lines.push(format!(
                        "{} +{}",
                        FIELDS[i],
                        (STUDY - a.discoveries[i]).min(15)
                    ));
                }
            }
        } else if let Some(r) = h.history.back() {
            let p = r.issue.plan(r.vote);
            lines.push(format!("Day {}   {}", r.on, r.issue.title()));
            lines.push(format!("{}   {} crowns", p.name, r.spent));
            if r.issue == Issue::Bread && r.vote == Vote::First {
                lines.push(format!("Families received {} crowns", r.relief));
            }
            if let Some(i) = p.study {
                lines.push(format!("{} +{}", FIELDS[i], r.study));
            }
            lines.push(format!("Day {} to Day {}", r.on + 1, r.on + TERM));
            lines.push(format!("Joy {:+}  Prosperity {:+}", p.joy, p.wealth));
            lines.push(format!("Next review from Day {}", r.on + INTERVAL));
        } else {
            lines.push("Settle homes, then wait for".into());
            lines.push("the daily review from day 2.".into());
        }
        lines.push(format!("Manual rulings   {}", h.manual));
        for r in h.history.iter().rev().take(2) {
            lines.push(format!("Day {}   {}", r.on, r.issue.plan(r.vote).name));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn docket() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(tile(1, 5).unwrap(), tile(45, 5).unwrap(), Road);
        c.edit(tile(1, 6).unwrap(), tile(12, 8).unwrap(), Homes);
        for _ in 0..40 {
            c.step();
        }
        c.project(1, None);
        assert!(c.event_prompt().unwrap().contains("Healers"));
        c
    }
    #[test]
    fn school_deadline_matches_automatic_delegation() {
        let mut c = docket();
        c.world.ambitions.hearings.pending = Some((Issue::Academy, 2));
        assert_eq!(c.hearing_deadline(), Some(("School funding request", 4)));
        assert!(c.event_lines().iter().any(|s| s == "Council acts on Day 5"));
        c.project(2, None);
        assert!(c.event_prompt().unwrap().contains("Decide by Day 4"));
        c.project(1, None);
        assert_eq!(c.hearing_deadline(), None);
        assert_eq!(c.rulings(), 0);
    }
    #[test]
    fn hearing_spends_once_and_expires() {
        let mut c = docket();
        let before = c.world.finance.cash;
        c.ambition(Action::EventA).unwrap();
        assert_eq!(before - c.world.finance.cash, 120);
        assert_eq!(c.rulings(), 1);
        assert_eq!(c.world.ambitions.discoveries[2], 15);
        assert!(c.ambition(Action::EventB).is_err());
        assert!(c.valid_finance());
        c.project(1, None);
        assert_eq!(c.world.ambitions.hearings.effects(c.day()), (10, 0));
        c.project(TERM, None);
        assert_eq!(c.world.ambitions.hearings.effects(c.day()), (0, 0));
        c.restore(&c.encode().unwrap()).unwrap();
    }
    #[test]
    fn families_receive_cash_without_new_meals() {
        let mut c = docket();
        c.world.economy.relief.missed = 2;
        c.ambition(Action::EventWait).unwrap();
        c.project(INTERVAL, None);
        assert!(c.event_prompt().unwrap().contains("Bread"));
        let balance = |town: &City| {
            town.world
                .finance
                .households
                .values()
                .map(|h| h.cash)
                .sum::<i64>()
        };
        let before = balance(&c);
        let economy = c.world.economy.clone();
        c.ambition(Action::EventA).unwrap();
        assert!(balance(&c) > before);
        assert_eq!(c.world.economy, economy);
        assert!(c.valid_finance());
    }
    #[test]
    fn poor_town_can_delegate_and_replay() {
        let mut c = docket();
        assert!(c.finance_charge(c.world.finance.cash));
        let data = c.encode().unwrap();
        assert!(c.ambition(Action::EventA).is_err());
        assert_eq!(data, c.encode().unwrap());
        c.project(WINDOW, None);
        assert!(c.event_prompt().is_none());
        assert_eq!(c.rulings(), 0);
        let after = c.encode().unwrap();
        c.restore(&data).unwrap();
        c.project(WINDOW, None);
        assert_eq!(after, c.encode().unwrap());
        c.world.ambitions.hearings.pending = Some((Issue::Clinic, 1));
        assert!(!c.valid_ambitions());
    }
}
