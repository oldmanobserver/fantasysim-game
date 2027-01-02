//! Open-ended civic goals. History advances these daily from the same staffing
//! snapshot used by the economy. No construction or combat is mandatory.
use super::*;
#[path = "events.rs"]
mod events;
pub use events::HearingOption;

const FIELDS: [&str; 3] = ["Agriculture", "Metallurgy", "Medicine"];
const STUDY: u32 = 90;
const WORK: u32 = 360 * 40;
const CHARTERS: [(&str, &str, &str); 6] = [
    (
        "Millers",
        "Staff a farm and market",
        "Zone both along connected roads",
    ),
    (
        "Parents",
        "Staff a school",
        "Check school access and staffing",
    ),
    (
        "Healers",
        "Open a staffed clinic",
        "Connect a clinic to local homes",
    ),
    (
        "Artisans",
        "Staff a workshop",
        "Zone industry beside a road",
    ),
    (
        "Treasurer",
        "Clear all arrears",
        "Reduce costs or collect revenue",
    ),
    (
        "Scholars",
        "Complete a discovery",
        "Prioritize study or fund a grant",
    ),
];
const RECORDS: [&str; 7] = [
    "Village of 25",
    "Town of 100",
    "First harvest",
    "Breadbasket",
    "City of learning",
    "Guild capital",
    "Great Forge",
];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    EventA,
    EventB,
    EventWait,
    Accept,
    Decline,
    Fund,
    Study,
    Wonder,
    Next,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Petition {
    opened: u64,
    accepted: u64,
    until: u64,
    streak: u8,
    done: u64,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ambitions {
    hearings: events::Hearings,
    petitions: [Petition; 6],
    cursor: usize,
    records: [u64; 7],
    priority: usize,
    discoveries: [u32; 3],
    grants: [u32; 3],
    sources: [u32; 3],
    directed: [u32; 3],
    project: u64,
    work: u32,
    contributions: u64,
    pub happiness: u32,
    pub prosperity: u32,
    // Monthly readings for a year, ordered oldest to newest.
    trend: VecDeque<(u64, u32, u32, u32)>,
    last: u64,
}
impl Ambitions {
    pub fn agriculture(&self) -> bool {
        self.discoveries[0] == STUDY
    }
    pub fn metallurgy(&self) -> bool {
        self.discoveries[1] == STUDY
    }
    pub fn medicine(&self) -> bool {
        self.discoveries[2] == STUDY
    }
    pub fn wonder(&self) -> bool {
        self.work == WORK
    }
    /// Permanent record dates for the illustrated history, including earned
    /// titles even if a district later loses its workshop or school.
    pub fn honors(&self) -> impl Iterator<Item = (u64, &'static str)> + '_ {
        self.records
            .iter()
            .copied()
            .zip(RECORDS)
            .filter(|(d, _)| *d != 0)
    }
    pub fn review_day(&self) -> u64 {
        self.last
    }
    pub fn awaiting_decision(&self) -> bool {
        self.selected()
            .is_some_and(|i| self.petitions[i].accepted == 0)
    }
    pub fn open_petitions(
        &self,
    ) -> impl Iterator<Item = (usize, u64, &'static str, &'static str, Option<u8>)> + '_ {
        self.petitions.iter().enumerate().filter_map(|(i, p)| {
            (p.opened != 0).then_some((
                i,
                p.opened,
                CHARTERS[i].0,
                CHARTERS[i].1,
                (p.accepted != 0).then_some(p.streak),
            ))
        })
    }
    pub fn review_petition(&mut self, index: usize, opened: u64) -> bool {
        if opened == 0 || self.petitions.get(index).is_none_or(|p| p.opened != opened) {
            return false;
        }
        self.cursor = index;
        true
    }
    pub fn prompt(&self) -> Option<String> {
        let i = self.selected()?;
        let request = &self.petitions[i];
        Some(if request.accepted > 0 {
            format!("{}   {} of 3 days", CHARTERS[i].1, request.streak)
        } else {
            format!("{} petition   /   Review goals", CHARTERS[i].0)
        })
    }
    pub fn prestige(&self) -> u32 {
        self.petitions.iter().filter(|p| p.done > 0).count() as u32 * 10
            + self.records.iter().filter(|&&d| d > 0).count() as u32 * 5
            + u32::from(self.wonder()) * 50
    }
    fn visible(&self) -> Vec<usize> {
        (0..CHARTERS.len())
            .filter(|&i| self.petitions[i].opened != 0)
            .collect()
    }
    pub fn petition_set_aside(&self, issuer: usize, day: u64) -> bool {
        self.petitions.get(issuer).is_some_and(|p| p.until > day)
    }
    pub fn completed_petitions(&self) -> impl Iterator<Item = (usize, u64)> + '_ {
        self.petitions
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p.done != 0).then_some((i, p.done)))
    }
    pub fn completed_petition_names(&self) -> impl Iterator<Item = (&'static str, u64)> + '_ {
        self.completed_petitions()
            .map(|(i, day)| (CHARTERS[i].0, day))
    }
    pub fn selected(&self) -> Option<usize> {
        let options = self.visible();
        options
            .iter()
            .copied()
            .find(|&i| i >= self.cursor)
            .or_else(|| options.first().copied())
    }
}
impl City {
    pub fn ambitions_day(&mut self) {
        let day = self.day();
        if self.world.ambitions.last >= day {
            return;
        }
        self.hearing_day(day);
        let household_joy = self.household_happiness();
        let joy_bonus = self.service_effect(services::Kind::Temple, 3);
        let trust = self.service_effect(services::Kind::TownHall, 3);
        let d = &self.total;
        let places = std::array::from_fn::<_, 5, _>(|i| self.effective_capacity(i));
        let w = &mut self.world;
        let a = &mut w.ambitions;
        a.last = day;
        if d.people == 0 {
            a.happiness = 0;
            a.prosperity = 0;
            for p in &mut a.petitions {
                p.streak = 0
            }
            return;
        }
        let s = &w.services;
        let f = &w.finance;
        let [farm, market, forge, clinic, school] = d.staffed;
        let comfort = (100 - (100 * f.hardship.min(d.households)) / d.households.max(1)).min(100);
        let access = d
            .staffed
            .iter()
            .enumerate()
            .map(|(i, n)| {
                if i == 4 && d.pupils == 0 {
                    100
                } else {
                    (*n * places[i] * 100 / if i == 4 { d.pupils } else { d.people }).min(100)
                }
            })
            .sum::<u32>()
            / 5;
        a.prosperity = (comfort * 2
            + access * 2
            + s.prosperity
            + u32::from(f.net >= 0 && f.arrears == 0) * 100)
            / 6;
        a.happiness = ((comfort * 2
            + access * 2
            + s.health
            + s.safety
            + s.culture
            + (a.prestige() + w.legacy.prestige()).min(100))
            / 8)
        .saturating_sub(f.tax.saturating_sub(15))
        .min(100);
        // Carry the latest completed household review through projections.
        if let Some(score) = household_joy {
            a.happiness = (a.happiness * 3 + score) / 4;
        }
        let participation = |k| {
            s.sites
                .values()
                .filter(|site| site.kind == k)
                .map(|site| site.served)
                .sum::<u32>()
                .min(d.people)
        };
        let uplift = |k, pct| participation(k) * pct / d.people;
        a.happiness = (a.happiness + uplift(services::Kind::Temple, joy_bonus)).min(100);
        if day.is_multiple_of(30) && w.lineage.leader().is_some() {
            w.lineage.mandate =
                (w.lineage.mandate + uplift(services::Kind::TownHall, trust)).min(100);
        }
        let (joy, wealth) = a.hearings.effects(day);
        a.happiness = a.happiness.saturating_add_signed(joy).min(100);
        a.prosperity = a.prosperity.saturating_add_signed(wealth).min(100);
        let conditions = [
            farm > 0 && market > 0,
            school > 0,
            clinic > 0,
            forge > 0,
            f.arrears == 0,
            a.discoveries.contains(&STUDY),
        ];
        let frontier = w.settlement_source.is_some();
        let thresholds = if frontier {
            [16, 31, 31, 31, 76, 31]
        } else {
            [1, 12, 8, 4, 1, 20]
        };
        let mut busy = a.hearings.active() || a.petitions.iter().any(|p| p.opened != 0);
        for (i, p) in a.petitions.iter_mut().enumerate() {
            if p.done > 0 || p.until > day {
                continue;
            }
            if p.accepted != 0 {
                p.streak = if conditions[i] { p.streak + 1 } else { 0 };
                if p.streak == 3 {
                    p.done = day;
                    p.opened = 0;
                    p.accepted = 0;
                    p.streak = 0;
                    if w.lineage.leader().is_some() {
                        w.lineage.mandate = (w.lineage.mandate + 10).min(100)
                    }
                }
            } else if conditions[i] {
                p.opened = 0
            } else if p.opened == 0 && d.people >= thresholds[i] && (!frontier || !busy) {
                busy = true;
                p.opened = day
            }
        }
        let research = s.research.saturating_sub(a.contributions).min(8) as u32;
        a.contributions = s.research;
        a.sources = [farm.min(6), forge.min(6), clinic.min(6)];
        for (i, score) in a.discoveries.iter_mut().enumerate() {
            let directed = if a.priority == i + 1 {
                2 + school.min(3) + research
            } else {
                0
            };
            a.sources[i] += u32::from(research > 0);
            let organic = a.sources[i]
                + if i == 1 {
                    s.specialties.engineering_today
                } else {
                    0
                };
            a.directed[i] = directed;
            *score = (*score + directed + organic).min(STUDY)
        }
        if a.project > 0 && forge > 0 && (f.arrears == 0 || f.unlimited) {
            a.work = (a.work + forge.min(2)).min(WORK);
        }
        let earned = [
            d.people >= 25,
            d.people >= 100,
            w.economy.produced > 0,
            farm >= 2 && market > 0 && a.agriculture(),
            school > 0 && a.discoveries == [STUDY; 3],
            forge >= 2 && a.metallurgy(),
            a.wonder(),
        ];
        for (date, ok) in a.records.iter_mut().zip(earned) {
            if *date == 0 && ok {
                *date = day
            }
        }
        if a.trend.back().is_none_or(|(at, ..)| day - at >= 30) {
            if a.trend.len() >= 13 {
                a.trend.pop_front();
            }
            a.trend
                .push_back((day, d.people, a.prosperity, a.happiness));
        }
    }
    pub fn ambition(&mut self, action: self::Action) -> Result<&'static str, String> {
        use self::Action::*;
        if matches!(action, EventA | EventB | EventWait) {
            return self.rule_on_event(action);
        }
        let day = self.day();
        let a = &self.world.ambitions;
        let current = a.selected();
        let goal = current.unwrap_or_default();
        let ix = a.priority.saturating_sub(1);
        let charge = match action {
            Accept | Decline | Next if current.is_none() => {
                return Err("No petitions. Revisit as needs change.".into())
            }
            Accept if a.petitions[goal].accepted > 0 => return Err("Already accepted".into()),
            Fund if self.total.people == 0 || a.priority == 0 || a.discoveries[ix] == STUDY => {
                return Err("Choose an unfinished field in a populated town.".into())
            }
            Fund => 100,
            Wonder if a.project > 0 => return Err("Great Forge already commissioned".into()),
            Wonder if !a.metallurgy() || self.total.staffed[2] == 0 => {
                return Err("Research metallurgy and staff a workshop first.".into())
            }
            Wonder => 600,
            _ => 0,
        };
        if charge > 0 && self.world.finance.available() < charge {
            return Err("The treasury cannot afford this.".into());
        }
        if action != Next {
            self.checkpoint()
        }
        if charge > 0 {
            self.finance_charge(charge);
        }
        let a = &mut self.world.ambitions;
        Ok(match action {
            EventA | EventB | EventWait => unreachable!(),
            Accept => {
                a.petitions[goal].accepted = day;
                "Accepted. Meet the goal at three consecutive midnights."
            }
            Decline => {
                a.petitions[goal] = Petition {
                    until: day + 30,
                    ..Default::default()
                };
                "Set aside for thirty days."
            }
            Next => {
                a.cursor = (goal + 1) % CHARTERS.len();
                "Review another petition."
            }
            Study => {
                a.priority = (a.priority + 1) % 4;
                "Changed priority. Practice continues in all fields."
            }
            Fund => {
                let added = 30.min(STUDY - a.discoveries[ix]);
                a.discoveries[ix] += added;
                a.grants[ix] += added;
                "Study grant authorized."
            }
            Wonder => {
                a.project = day;
                "Great Forge commissioned. Workshops contribute daily."
            }
        })
    }
    pub fn scorecard(&self) -> String {
        let a = &self.world.ambitions;
        format!(
            "Day {}  Prosperity {}  Happiness {}  Fame {}",
            self.day(),
            a.prosperity,
            a.happiness,
            a.prestige() + self.world.legacy.prestige() + self.world.objectives.fame()
        )
    }
    pub fn ambition_lines(&self, page: u8) -> Vec<String> {
        let a = &self.world.ambitions;
        let mut lines = vec![format!(
            "Day {}    Fame {}",
            self.day(),
            a.prestige() + self.world.legacy.prestige() + self.world.objectives.fame()
        )];
        match page {
            0 => {
                lines.push(format!(
                    "{} requests   {} active",
                    a.visible().len(),
                    a.petitions.iter().filter(|p| p.accepted > 0).count()
                ));
                if let Some(i) = a.selected() {
                    let (issuer, condition, tip) = CHARTERS[i];
                    let p = a.petitions[i];
                    lines.extend([
                        format!("{issuer}   Day {}", p.opened),
                        condition.into(),
                        if p.accepted == 0 {
                            "Optional   /   Hold for 3 days".into()
                        } else {
                            format!("Held {} / 3 days", p.streak)
                        },
                        self.world.lineage.advisor.map_or_else(
                            || "Council advice".into(),
                            |id| format!("Advisor {}", lineage::Lineage::label(id)),
                        ),
                        tip.into(),
                        "Earn 10 fame and 10 mandate".into(),
                    ]);
                } else {
                    lines.push("No outstanding petitions.".into());
                    lines.push("Review after the next day.".into())
                }
                for (i, p) in a
                    .petitions
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.done > 0)
                    .take(5)
                {
                    lines.push(format!("Day {}   {} helped", p.done, CHARTERS[i].0))
                }
            }
            1 => {
                lines.push(format!(
                    "Priority   {}",
                    if a.priority == 0 {
                        "Free study"
                    } else {
                        FIELDS[a.priority - 1]
                    }
                ));
                for (i, name) in FIELDS.iter().enumerate() {
                    lines.push(format!("{name}  {} / 90", a.discoveries[i]));
                    lines.push(if a.discoveries[i] == STUDY {
                        [
                            "Double harvest",
                            "Better tool repairs",
                            "Service staffing +15",
                        ][i]
                            .into()
                    } else {
                        format!(
                            "Work +{} Focus +{} Grants {}",
                            a.sources[i], a.directed[i], a.grants[i]
                        )
                    })
                }
                lines.push("Focus adds study and schoolwork".into());
                lines.push("Great Forge   /   40 work years".into());
                lines.push(if a.wonder() {
                    "Complete   +1 meal per repair".into()
                } else if a.project == 0 {
                    "Needs metallurgy and workshop".into()
                } else {
                    format!("Day {}   {} of {} work", a.project, a.work, WORK)
                });
                lines.push("At most two shops. Debt arrears halt.".into());
            }
            2 => {
                lines.push("P prosperity   H happiness".into());
                lines.push("Food, services and income matter".into());
                for (d, title) in a.honors() {
                    lines.push(format!("Day {d}   {title}"))
                }
                for (d, pop, p, h) in a.trend.iter().rev().step_by(6).take(3) {
                    lines.push(format!(
                        "Day {d}   {pop} people  Prosperity {p}  Happiness {h}"
                    ))
                }
            }
            _ => {
                lines.push("District service coverage".into());
                let mut rows = vec![];
                for (id, d) in &self.districts {
                    if d.people == 0 {
                        continue;
                    }
                    let score = d
                        .staffed
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            if i == 4 && d.pupils == 0 {
                                100
                            } else {
                                (*n * self.effective_capacity(i) * 100
                                    / if i == 4 { d.pupils } else { d.people })
                                .min(100)
                            }
                        })
                        .sum::<u32>()
                        / 5;
                    rows.push((std::cmp::Reverse(score), id, d.people))
                }
                rows.sort_unstable();
                for (i, (std::cmp::Reverse(score), id, pop)) in rows.iter().take(10).enumerate() {
                    lines.push(format!("{}. #{}  {} people   {}%", i + 1, id, pop, score))
                }
            }
        }
        lines
    }
    pub fn valid_ambitions(&self) -> bool {
        let day = self.day();
        let a = &self.world.ambitions;
        a.hearings.valid(day)
            && a.cursor < 6
            && a.priority < 4
            && a.last == self.world.archive.through
            && a.sources.iter().all(|&v| v <= 7)
            && a.directed.iter().all(|&v| v <= 13)
            && a.contributions <= self.world.services.research
            && a.wonder() == (a.records[6] != 0)
            && a.last <= day
            && a.work <= WORK
            && a.project <= day
            && (a.project != 0 || a.work == 0)
            && a.happiness <= 100
            && a.prosperity <= 100
            && a.records.iter().all(|&d| d <= day)
            && a.discoveries
                .iter()
                .zip(a.grants)
                .all(|(&d, g)| d <= STUDY && g <= d)
            && a.trend.len() <= 13
            && a.trend
                .iter()
                .all(|&(d, _, p, h)| d <= day && h <= 100 && p <= 100)
            && a.petitions.iter().all(|p| {
                p.streak <= 2
                    && p.done <= day
                    && p.opened <= day
                    && p.until <= day + 30
                    && p.accepted <= day
                    && (p.accepted == 0 || p.opened > 0)
                    && (p.done == 0 || p.opened == 0)
            })
    }
}

pub fn ambitions_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let site = |x, z| tile(x, z).unwrap();
    c.edit(site(1, 5), site(45, 5), Road);
    c.edit(site(1, 6), site(12, 8), Homes);
    for _ in 0..40 {
        c.step();
    }
    c.project(1, None);
    c.ambition(Action::Accept)?;
    c.ambition(Action::Study)?;
    let before = c.world.finance.cash;
    c.ambition(Action::Fund)?;
    if before - c.world.finance.cash != 100 {
        return Err("Grant not charged".into());
    }
    c.edit(site(1, 1), site(4, 4), Farms);
    c.edit(site(30, 3), site(31, 4), Commerce);
    c.edit(site(36, 3), site(37, 4), Industry);
    for _ in 0..80 {
        c.step();
    }
    c.project(2, None);
    let checkpoint = c.encode()?;
    c.project(1, None);
    let done = c.world.ambitions.petitions[0].done;
    if done != c.day() || c.world.ambitions.discoveries[1] == 0 {
        return Err("Petition or organic study failed".into());
    }
    c.restore(&checkpoint)?;
    c.project(1, None);
    if c.world.ambitions.petitions[0].done != done {
        return Err("Petition replay drift".into());
    }
    c.project(90, None);
    if !c.world.ambitions.agriculture() || !c.world.ambitions.metallurgy() {
        return Err("Discovery missing".into());
    }
    c.ambition(Action::Wonder)?;
    c.project(u64::from(WORK), None);
    if !c.world.ambitions.wonder() {
        return Err("Great Forge stalled".into());
    }
    let data = c.encode()?;
    c.restore(&data)?;
    Ok(
        serde_json::json!({"completed":done,"wonder":c.world.ambitions.wonder(),"prestige":c.world.ambitions.prestige(),"score":c.scorecard()}),
    )
}
#[test]
fn open_ended_goals() {
    ambitions_check().unwrap();
}
#[test]
fn no_grant_or_early_monument() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let before = city.world.clone();
    assert!(city.ambition(Action::Fund).is_err());
    assert!(city.ambition(Action::Wonder).is_err());
    assert_eq!(city.world, before);
    city.world.ambitions.priority = 9;
    assert!(!city.valid_ambitions());
}

#[test]
fn optional_requests_decline_and_return() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(8, 48).unwrap();
    // A food petition needs occupied homes without local suppliers.
    c.edit(a, a + 6, Road);
    c.edit(a + SIDE, a + 2 * SIDE + 6, Homes);
    for _ in 0..35 {
        c.step();
    }
    c.project(1, None);
    c.ambition(Action::Decline).unwrap();
    c.project(29, None);
    assert_eq!(c.world.ambitions.petitions[0].opened, 0);
    c.project(1, None);
    assert_eq!(c.world.ambitions.petitions[0].opened, c.day());
    assert_eq!(c.world.ambitions.petitions[0].done, 0);
}
