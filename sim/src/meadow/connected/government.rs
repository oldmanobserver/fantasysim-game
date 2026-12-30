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
    pub enabled: bool,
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
        }) && self.history.len() <= 12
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
    fn session(&mut self, c: &mut City, day: u64) {
        use Mandate::*;
        let f = &mut c.world.finance;
        if !self.enabled {
            return;
        }
        if f.households.is_empty() {
            self.elected = None;
            self.votes = [0; 3];
            return;
        }
        if self.elected.is_none_or(|d| day >= d + 28) {
            let mut votes = [0; 3];
            for a in f.households.values() {
                votes[if a.cash < 8 {
                    0
                } else if a.wages == 0 {
                    1
                } else {
                    2
                }] += 1;
            }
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
        if f.unlimited || f.arrears > 0 || f.cash - f.debt < (30 * f.spending).max(500) + 6 {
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
                .filter(|(_, a)| a.cash < 44)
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
            m.government
                .session(town.as_mut().unwrap_or(&mut *live), day);
        }
        self.diplomacy(live, day);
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
        g.session(&mut c, 7);
        assert_eq!(c.world.finance.cash, 1000);
        g.enabled = true;
        g.session(&mut c, 7);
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
        g.session(&mut c, 28);
        assert_eq!(g.mandate, Mandate::Care);
        g.session(&mut c, 35);
        assert_eq!(g.mandate, Mandate::Work);
        c.world.finance.cash = 500;
        for a in c.world.finance.households.values_mut() {
            a.wages = 3;
        }
        g.session(&mut c, 63);
        assert_eq!(g.mandate, Mandate::Trade);
        assert_eq!(c.world.finance.cash, 500);
        assert!(g.valid(63) && !g.valid(62));
    }
}
