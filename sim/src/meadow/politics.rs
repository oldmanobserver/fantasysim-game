//! Council ballots use the local household roll, including the charter and
//! income of the last weekly session. Tax resistance runs on live midnights.
use super::*;

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Politics {
    tick: u64,
    ballot_day: u64,
    chair: Option<Id>,
    former: Option<Id>,
    votes: [u32; 2],
    guild: bool,
    pressure: u8,
    revolts: u64,
    respite: u8,
    aid: u64,
    // 0 manual, 1 automatic concessions, 2 permanent levy reform.
    response: u8,
    reforms: u64,
}
impl Politics {
    pub(super) fn guild_chair(&self) -> bool {
        self.chair.is_some() && self.guild
    }
    pub(super) fn rebellion(&self) -> bool {
        self.pressure == 14
    }
    pub(super) fn ballot(
        &mut self,
        day: u64,
        elected: bool,
        residents: impl Iterator<Item = (Id, i64, u32, u32)>,
    ) -> Option<Id> {
        let mut roster = Vec::new();
        let mut votes = [0u32; 2];
        for (id, cash, confidence, skill) in residents {
            let guild = cash >= 100 && confidence >= 50 && !self.rebellion();
            votes[usize::from(guild)] += 1;
            roster.push((id, cash, confidence, skill, guild));
        }
        if roster.is_empty() {
            return None;
        }
        // The merchant charter gives the guild the deciding vote. A tax
        // rebellion can still unseat its chair without rewriting the charter.
        self.guild = (!elected || votes[1] > votes[0]) && !self.rebellion();
        self.votes = votes;
        self.ballot_day = day;
        let winner = roster
            .into_iter()
            .max_by_key(|&(id, cash, confidence, skill, guild)| {
                let eligible = !self.rebellion() || Some(id) != self.chair;
                let score = if self.guild {
                    cash
                } else {
                    i64::from(confidence + skill)
                };
                (eligible, self.guild == guild, score, id)
            })
            .map(|r| r.0);
        if self.chair != winner {
            self.former = self.chair;
            self.chair = winner;
        }
        winner
    }
}
impl City {
    pub(super) fn politics_day(&mut self) {
        let day = self.day();
        let w = &mut self.world;
        let p = &mut w.politics;
        if w.ticks % 720 != 480 || w.ticks <= p.tick {
            return;
        }
        p.tick = w.ticks;
        let f = &w.finance;
        if f.households.is_empty() {
            p.pressure = 0;
            p.respite = 0;
            return;
        }
        if p.respite > 0 {
            p.respite -= 1;
            return;
        }
        let active = p.rebellion();
        let delta = if f.tax >= 30 {
            2
        } else if f.tax >= 25 || (f.arrears > 0 && f.tax > 10) {
            1
        } else {
            -2
        };
        // Grievances follow sustained unmet needs regardless of origin.
        let strain = w.society.social_strain();
        // A low levy provides a cash-free way out even during a prolonged shortage.
        let delta = if f.tax <= 10 && (active || f.arrears > 0) {
            -2
        } else if strain == 14 {
            delta.max(1)
        } else if strain >= 7 {
            delta.max(0)
        } else {
            delta
        };
        p.pressure = p.pressure.saturating_add_signed(delta).min(14);
        if p.pressure >= 7 {
            if p.response == 1 && f.cash >= 560 && f.arrears == 0 {
                self.grant_concessions();
                return;
            }
            if p.response == 2 && f.tax > 10 {
                w.finance.tax = 10;
                p.reforms += 1;
            }
        }
        if p.rebellion() && !active {
            p.revolts += 1;
            w.society.resolve(day, p);
        }
    }
    pub fn protest_policy(&mut self) -> &'static str {
        self.checkpoint();
        let p = &mut self.world.politics;
        p.response = (p.response + 1) % 3;
        match p.response {
            1 => "At pressure 7, share 60 crowns if 500 remain and no bills are late.",
            2 => "At pressure 7, cut taxes to 10% until you change them.",
            _ => "Manual response. Tax strikes can stop household revenue.",
        }
    }
    pub fn politics_action(&mut self) -> Result<&'static str, String> {
        let w = &self.world;
        if w.politics.pressure == 0 || w.finance.households.is_empty() {
            return Err("No active tax grievance.".into());
        }
        if w.finance.cash < 60 || w.finance.arrears > 0 {
            return Err("Clear arrears and reserve 60 crowns.".into());
        }
        self.checkpoint();
        self.grant_concessions();
        Ok("60 crowns shared. Tax protests pause for 14 days.")
    }
    fn grant_concessions(&mut self) {
        let w = &mut self.world;
        let f = &mut w.finance;
        let mut poorest = f
            .households
            .iter()
            .map(|(&id, a)| (a.cash, id))
            .collect::<Vec<_>>();
        poorest.sort_unstable();
        poorest.truncate(6);
        let n = poorest.len() as i64;
        f.cash -= 60;
        for (i, (_, id)) in poorest.into_iter().enumerate() {
            f.households.get_mut(&id).unwrap().cash += 60 / n + i64::from((i as i64) < 60 % n);
        }
        w.politics.aid += 60;
        w.politics.pressure = 0;
        w.politics.respite = 14;
    }
    pub(super) fn valid_politics(&self) -> bool {
        let p = &self.world.politics;
        let reviews = p.tick.saturating_add(240) / 720;
        p.tick <= self.world.ticks
            && (p.tick == 0 || p.tick % 720 == 480)
            && p.ballot_day <= self.day()
            && p.chair.into_iter().chain(p.former).all(|id| id < SIZE)
            && (p.chair.is_some() == (p.votes != [0, 0]))
            && p.former.is_none_or(|id| p.chair.is_some_and(|c| c != id))
            && p.votes.iter().map(|&n| u64::from(n)).sum::<u64>() <= u64::from(SIZE)
            && p.response <= 2
            && p.reforms <= reviews
            && p.pressure <= 14
            && p.respite <= 14
            && (p.respite == 0 || p.pressure == 0)
            && p.revolts <= reviews
            && (!p.rebellion() || p.revolts > 0)
            && p.aid.is_multiple_of(60)
            && p.aid / 60 <= reviews
    }
    /// A sample election uses current household balances and neutral trust.
    pub fn practice_ballot(&self) -> String {
        let mut p = Politics::default();
        p.ballot(
            self.day(),
            true,
            self.world
                .finance
                .households
                .iter()
                .map(|(&id, a)| (id, a.cash, 50, 0)),
        );
        format!(
            "Practice vote    /    Commons {}    Guild {}    /    Trust 50",
            p.votes[0], p.votes[1]
        )
    }
    pub fn last_election_day(&self) -> Option<u64> {
        let p = &self.world.politics;
        p.chair.map(|_| p.ballot_day)
    }
    pub fn tax_strike(&self) -> bool {
        self.world.politics.rebellion()
    }
    pub fn treasury_advice(&self) -> Vec<String> {
        let f = &self.world.finance;
        let mut lines = Vec::new();
        if self.world.politics.rebellion() {
            lines.push("Tax strike. Homes pay nothing.".into());
            lines.push("Cut tax to 10% for relief.".into());
        } else if self.world.politics.pressure >= 7 || f.tax >= 25 {
            lines.push(format!(
                "Strike pressure   {} / 14",
                self.world.politics.pressure
            ));
            lines.push("Lower tax before a strike.".into());
        }
        if f.arrears > 0 || self.finance_budget() != f.funding {
            lines.push("Crisis cap limits funding to 50%.".into());
            lines.push(
                if f.arrears >= 1500 {
                    "Banking offers restructuring."
                } else {
                    "Check Banking for Haven aid."
                }
                .into(),
            );
        } else if f.net < 0 {
            lines.push(format!("At this loss, {} days of cash.", f.cash / (-f.net)));
            lines.push("Review the daily breakdown.".into());
        } else {
            lines.push("Daily income settles at midnight.".into());
        }
        if f.hardship > 0 {
            lines.push(format!("{} homes under strain", f.hardship));
        }
        if f.breakdown.payroll > f.spending / 2 {
            lines.push("Payroll exceeds half of expenses.".into());
        }
        if !f.exports {
            lines.push("Exports stopped. Review trade.".into());
        }
        lines.push(format!("7-day trend   {:+}", f.weekly_net()));
        lines.truncate(6);
        lines
    }
    pub fn politics_lines(&self) -> Vec<String> {
        let p = &self.world.politics;
        let name = |id: Option<Id>| id.map_or("-".into(), |n| n.to_string());
        let state = if p.rebellion() {
            "Tax rebellion"
        } else if p.pressure > 0 {
            "Protests"
        } else {
            "Orderly"
        };
        vec![
            format!("{state}   Pressure {} / 14", p.pressure),
            format!(
                "Housing and work strain {} / 14",
                self.world.society.social_strain()
            ),
            if p.chair.is_none() {
                "No election yet".into()
            } else {
                format!("Last election Day {}", p.ballot_day)
            },
            format!("Commons {}   Guild {}", p.votes[0], p.votes[1]),
            format!(
                "Chair home {}   {}",
                name(p.chair),
                if p.chair.is_none() {
                    "Vacant"
                } else if p.guild {
                    "Guild"
                } else {
                    "Commons"
                }
            ),
            format!("Previous home {}", name(p.former)),
            "Guild vote needs 100 crowns and 50 trust".into(),
            match p.response {
                1 => "At 7 pay 60, keep 500".into(),
                2 => format!("At 7 cut to 10%   Cuts {}", p.reforms),
                _ => "Manual response before pressure 14".into(),
            },
            if p.response == 1 && (self.world.finance.cash < 560 || self.world.finance.arrears > 0)
            {
                "Auto aid blocked by budget"
            } else {
                "Change policy selects a response"
            }
            .into(),
            "25% tax or late bills   +1/day".into(),
            "30% tax   +2/day".into(),
            "Tax 10% calms even late bills".into(),
            "Pressure 14 triggers a revolt and vote".into(),
            "Homes stop paying during revolt".into(),
            format!("Rebellions {}   Aid {} crowns", p.revolts, p.aid),
            "60 crowns to poorest households".into(),
            format!("Truce {} of 14 live days", p.respite),
        ]
    }
}

#[test]
fn paid_concessions_end_a_tax_strike() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 10 {
        c.step();
    }
    c.society_action(society::Action::Vote)?;
    let old = c.world.politics.chair.unwrap();
    for _ in 0..4 {
        c.finance_action(finance::Action::TaxUp)?;
    }
    for _ in 0..8 * 720 {
        c.step();
    }
    assert!(c.world.politics.rebellion() && c.world.politics.former == Some(old));
    assert!(c.world.finance.households.values().all(|h| h.levy == 0));
    let mut replay = c.clone();
    replay.restore(&c.encode()?)?;
    let mut reform = c.clone();
    for _ in 0..2 {
        reform.finance_action(finance::Action::TaxDown)?;
    }
    for _ in 0..8 * 720 {
        reform.step();
    }
    assert_eq!(reform.world.politics.pressure, 0);
    for town in [&mut c, &mut replay] {
        let balance = town.world.finance.cash;
        town.politics_action()?;
        assert_eq!(town.world.finance.cash, balance - 60);
        assert!(town.politics_action().is_err());
        for _ in 0..720 {
            town.step();
        }
        assert!(town.world.finance.households.values().any(|h| h.levy > 0));
        assert!(town.valid_politics() && town.valid_finance() && !town.world.finance.unlimited);
    }
    assert_eq!(c.world, replay.world);
    c.world.politics.pressure = 15;
    assert!(!c.valid_politics());
    Ok(())
}

#[test]
fn protest_responses_have_distinct_costs() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 8 {
        c.step();
    }
    for _ in 0..4 {
        c.finance_action(finance::Action::TaxUp)?;
    }
    let mut aid = c.clone();
    aid.protest_policy();
    let mut reform = aid.clone();
    reform.protest_policy();
    let mut copy = City::new(46, c.capacity);
    copy.restore(&aid.encode()?)?;
    for t in [&mut c, &mut aid, &mut reform, &mut copy] {
        for _ in 0..10 * 720 {
            t.step();
        }
        assert!(t.valid_finance() && !t.world.finance.unlimited);
    }
    assert!(c.world.politics.rebellion());
    assert!(aid.world == copy.world);
    assert_eq!(aid.world.politics.aid, 60);
    assert!(aid.world.politics.respite > 0 && aid.world.finance.tax == 30);
    assert_eq!(reform.world.finance.tax, 10);
    assert_eq!(reform.world.politics.pressure, 0);
    assert_eq!(reform.world.politics.aid, 0);
    Ok(())
}
