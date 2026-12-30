//! Town-wide mandates live in the Atlas. Village councils retain local jurisdiction.
use super::*;
#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Mandate {
    #[default]
    Care,
    Work,
    Trade,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Government {
    #[serde(default)]
    pub weariness: u8,
    pub enabled: bool,
    #[serde(default)]
    pub survey: Survey,
    #[serde(default)]
    pub ties: BTreeMap<u64, Relation>,
    #[serde(default)]
    pub leader: Option<Governor>,
    #[serde(default)]
    pub successions: u32,
    #[serde(default)]
    pub dissent: u8,
    #[serde(default)]
    pub partner: Option<u64>,
    #[serde(default)]
    pub weeks: u32,
    pub mandate: Mandate,
    pub votes: [u32; 3],
    pub elected: Option<u64>,
    pub history: VecDeque<String>,
}
fn winner(votes: [u32; 3]) -> Mandate {
    let i = (0..3)
        .max_by_key(|&i| (votes[i], std::cmp::Reverse(i)))
        .unwrap();
    [Mandate::Care, Mandate::Work, Mandate::Trade][i]
}
impl Government {
    pub(super) fn valid(&self, day: u64) -> bool {
        let ballots = self.votes.iter().map(|&n| u64::from(n)).sum::<u64>();
        self.elected.map_or(ballots == 0, |d| {
            self.enabled
                && ballots > 0
                && d <= day
                && d > 0
                && d.is_multiple_of(7)
                && day - d < 28
                && self.mandate == winner(self.votes)
        }) && self.survey.valid()
            && self.weariness <= 100
            && self.dissent <= 1
            && self.leader.is_none_or(|p| {
                self.elected.is_some()
                    && p.since > 0
                    && p.since <= day
                    && p.since.is_multiple_of(7)
                    && p.identity.map > 0
            })
            && self.history.len() <= 12
            && self
                .history
                .iter()
                .all(|s| s.len() <= 120 && !s.chars().any(char::is_control))
            && ballots <= u64::from(SIZE)
    }
    pub(super) fn record(&mut self, day: u64, detail: String) {
        if self.history.len() == 12 {
            self.history.pop_front();
        }
        self.history.push_back(format!("D{day}  {detail}"));
    }
    fn session(&mut self, c: &mut City, day: u64, world: u64, map: u64) {
        use Mandate::*;
        let f = &c.world.finance;
        if !self.enabled {
            return;
        }
        self.survey = Survey::collect(c);
        self.survey.seek_relief(self.weariness);
        if f.households.is_empty() {
            self.leader = None;
            self.dissent = 0;
            self.elected = None;
            self.votes = [0; 3];
            return;
        }
        let votes = self.survey.support;
        // Two consecutive weeks of two-thirds opposition trigger an early vote.
        let opposition = votes.iter().sum::<u32>() - votes[self.mandate as usize];
        if self.elected.is_some() && opposition * 3 >= votes.iter().sum::<u32>() * 2 {
            self.dissent += 1;
        } else {
            self.dissent = 0;
        }
        let election = self.elected.is_none_or(|d| day >= d + 28) || self.dissent == 2;
        if election {
            if self.dissent == 2 {
                self.record(day, "Council lost confidence / early vote".into());
            }
            self.dissent = 0;
            self.votes = votes;
            self.mandate = winner(votes);
            self.elected = Some(day);
            self.record(
                day,
                format!(
                    "{:?} elected   Care {} / Work {} / Trade {}",
                    self.mandate, votes[0], votes[1], votes[2]
                ),
            );
        }
        self.select_governor(c, world, map, day, election);
        let f = &mut c.world.finance;
        // Stewards protect an extra payroll buffer. Builders can reach
        // struggling workshops earlier, within the same weekly grant cap.
        let temper = self.leader.map(Governor::temper);
        let buffer = if temper == Some(Temper::Steward) {
            60
        } else {
            0
        };
        if f.unlimited || f.arrears > 0 || f.cash - f.debt < (30 * f.spending).max(500) + buffer + 6
        {
            self.record(
                day,
                "Local grants held / check funds, debt and reserves".into(),
            );
            return;
        }
        let target = match self.mandate {
            Care => f
                .households
                .iter_mut()
                .filter(|(_, a)| a.cash < 8)
                .min_by_key(|(i, a)| (a.cash, **i)),
            Work => f
                .firms
                .iter_mut()
                .filter(|(_, a)| {
                    a.cash
                        < if temper == Some(Temper::Builder) {
                            60
                        } else {
                            44
                        }
                })
                .min_by_key(|(i, a)| (a.cash, **i)),
            Trade => f
                .firms
                .iter_mut()
                .filter(|(_, a)| a.sales > a.wages + a.levy && a.cash < 230)
                .min_by_key(|(i, a)| (a.cash, **i)),
        };
        let Some((&id, a)) = target else {
            self.record(day, "No eligible grant request".into());
            return;
        };
        a.cash += 6;
        f.cash -= 6;
        let label = if self.mandate == Care { "home" } else { "firm" };
        self.record(
            day,
            format!("{:?} grant / 6 cr to {label} {id}", self.mandate),
        );
    }
}
impl Realm {
    pub fn toggle_government(&mut self) {
        let day = self.book.tick / DAY;
        self.book.withdraw(self.book.members[self.book.active].id);
        let g = &mut self.book.members[self.book.active].government;
        g.enabled = !g.enabled;
        g.survey = Survey::default();
        g.leader = None;
        g.dissent = 0;
        g.elected = None;
        g.votes = [0; 3];
        g.record(
            day,
            if g.enabled {
                "Elections authorized"
            } else {
                "Player control restored"
            }
            .into(),
        );
    }
    pub(super) fn govern_towns(&mut self, live: &mut City) {
        let day = self.book.tick / DAY;
        if day == 0 || !day.is_multiple_of(7) {
            return;
        }
        for (m, town) in self.book.members.iter_mut().zip(&mut self.towns) {
            m.government.weariness = self
                .book
                .security
                .camps
                .iter()
                .filter_map(|c| {
                    c.towns
                        .iter()
                        .position(|&id| id == m.id)
                        .map(|s| c.border.peace.weariness[s])
                })
                .max()
                .unwrap_or(0);
            m.government.session(
                town.as_mut().unwrap_or(&mut *live),
                day,
                self.book.world_id,
                m.id,
            );
        }
        self.diplomacy(live, day);
        self.regional_review(live);
    }
}

#[cfg(test)]
mod tests {
    use super::super::trade::tests::village;
    use super::*;
    #[test]
    fn ballots_and_budgets() {
        let mut c = village();
        for _ in 0..DAY {
            c.step();
        }
        let f = &mut c.world.finance;
        assert!(!f.households.is_empty());
        f.cash = 1000;
        f.debt = 0;
        f.spending = 0;
        for a in f.households.values_mut() {
            a.cash = 0;
        }
        let mut g = Government::default();
        g.session(&mut c, 7, 1, 1);
        assert_eq!(c.world.finance.cash, 1000);
        g.enabled = true;
        g.session(&mut c, 7, 1, 1);
        assert_eq!(g.mandate, Mandate::Care);
        assert_eq!(c.world.finance.cash, 994);
        assert_eq!(
            c.world
                .finance
                .households
                .values()
                .map(|a| a.cash)
                .sum::<i64>(),
            6
        );
        for a in c.world.finance.households.values_mut() {
            a.cash = 10;
            a.wages = 0;
        }
        g.session(&mut c, 14, 1, 1);
        assert_eq!(g.mandate, Mandate::Care);
        g.session(&mut c, 21, 1, 1);
        assert_eq!(g.elected, Some(21));
        assert_eq!(g.mandate, Mandate::Work);
        c.world.finance.cash = 500;
        for a in c.world.finance.households.values_mut() {
            a.wages = 3;
        }
        g.session(&mut c, 63, 1, 1);
        assert_eq!(g.mandate, Mandate::Trade);
        assert_eq!(c.world.finance.cash, 500);
        assert!(g.valid(63) && !g.valid(62));
    }
}
