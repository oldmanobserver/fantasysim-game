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
}
impl Politics {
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
        p.pressure = p.pressure.saturating_add_signed(delta).min(14);
        if p.rebellion() && !active {
            p.revolts += 1;
            w.society.resolve(day, p);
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
        Ok("60 crowns shared. Tax protests pause for 14 days.")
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
            && p.pressure <= 14
            && p.respite <= 14
            && (p.respite == 0 || p.pressure == 0)
            && p.revolts <= reviews
            && (!p.rebellion() || p.revolts > 0)
            && p.aid.is_multiple_of(60)
            && p.aid / 60 <= reviews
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
            format!("Last election D{}", p.ballot_day),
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
            "Guild voters need 100 cr".into(),
            "and 50 confidence".into(),
            "Merchant charter favors guild".into(),
            "25% tax or late bills   +1/day".into(),
            "30% tax   +2/day".into(),
            "Tax 10% calms even late bills".into(),
            "At 14 a new ballot opens".into(),
            "Homes stop paying during revolt".into(),
            format!("Rebellions {}   Aid {} cr", p.revolts, p.aid),
            "60 cr to poorest households".into(),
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
