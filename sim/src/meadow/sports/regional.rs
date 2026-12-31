//! A venue hosts three qualifying visits, then a cup against the best available
//! visiting club. A closed route delays that club's visit, never a local match.
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct League {
    last_week: Option<u64>,
    visits: [u8; 2],
    points: [u8; 3],
    seasons: u64,
    champion: Option<Club>,
    last_guest: Option<Club>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Club {
    Home,
    Haven,
    Copperdeep,
}

impl Club {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Haven => "Haven",
            Self::Copperdeep => "Copperdeep",
        }
    }
}

impl League {
    fn stage(&self) -> u16 {
        u16::from(self.visits[0]) + u16::from(self.visits[1])
    }

    pub fn opponent(
        &self,
        haven_available: bool,
        copperdeep_available: bool,
    ) -> Option<&'static str> {
        let haven = match (haven_available, copperdeep_available) {
            (false, false) => return None,
            (true, false) => true,
            (false, true) => false,
            (true, true) if self.stage() == 3 && self.points[1] != self.points[2] => {
                self.points[1] > self.points[2]
            }
            (true, true) if self.visits[0] != self.visits[1] && self.stage() < 3 => {
                self.visits[0] < self.visits[1]
            }
            _ => self.last_guest != Some(Club::Haven),
        };
        Some(if haven { Club::Haven } else { Club::Copperdeep }.name())
    }

    pub fn record(&mut self, week: u64, winner: Option<usize>, opponent: &str) {
        if self.last_week.is_some_and(|w| w >= week) {
            return;
        }
        let (slot, guest) = match opponent {
            "Haven" => (1, Club::Haven),
            "Copperdeep" => (2, Club::Copperdeep),
            _ => return,
        };
        self.last_week = Some(week);
        self.last_guest = Some(guest);
        if self.stage() == 3 {
            // In a drawn final, qualifying points decide. The challenger takes
            // a level tie on away advantage.
            let home = winner.map_or(self.points[0] > self.points[slot], |lane| lane == 0);
            self.champion = Some(if home { Club::Home } else { guest });
            self.seasons += 1;
            self.visits = [0; 2];
            self.points = [0; 3];
        } else {
            self.visits[slot - 1] += 1;
            match winner {
                Some(0) => self.points[0] += 3,
                Some(_) => self.points[slot] += 3,
                None => {
                    self.points[0] += 1;
                    self.points[slot] += 1;
                }
            }
        }
    }

    pub fn lines(&self) -> Vec<String> {
        let Some(last) = self.last_guest else {
            return Vec::new();
        };
        let stage = self.stage();
        let mut lines = vec![
            format!(
                "{}   Last vs {}",
                if stage == 3 {
                    "Cup final next".to_owned()
                } else {
                    format!("League {stage}/3")
                },
                last.name()
            ),
            format!(
                "Home {}  Haven {}  Copperdeep {}",
                self.points[0], self.points[1], self.points[2]
            ),
        ];
        if let Some(club) = self.champion {
            lines.push(format!("Cup {}: {}", self.seasons, club.name()));
        }
        lines
    }

    pub fn valid(&self) -> bool {
        let Some(week) = self.last_week else {
            return self == &Self::default();
        };
        let stage = self.stage();
        if stage > 3
            || self.seasons > week / 4 + 1
            || (self.seasons > 0) != self.champion.is_some()
            || !matches!(self.last_guest, Some(Club::Haven | Club::Copperdeep))
            || (stage == 0 && self.seasons == 0)
        {
            return false;
        }
        // Each visitor's points determine wins and draws uniquely in up to
        // two games. Three draws and one win are ambiguous in three games.
        let mut possible = vec![0u8];
        for (slot, &games) in self.visits.iter().enumerate() {
            let mut next = Vec::new();
            for wins in 0..=games {
                for draws in 0..=games - wins {
                    if self.points[slot + 1] == wins * 3 + draws {
                        let home = 3 * (games - wins - draws) + draws;
                        next.extend(possible.iter().map(|&p| p + home));
                    }
                }
            }
            possible = next;
        }
        possible.contains(&self.points[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qualifying_points_choose_the_visiting_finalist_and_restart() {
        let mut league = League::default();
        assert_eq!(league.opponent(false, false), None);
        assert_eq!(league.opponent(false, true), Some("Copperdeep"));
        for (week, result) in [Some(0), Some(2), None].into_iter().enumerate() {
            let guest = league.opponent(true, true).unwrap();
            assert_eq!(guest, ["Haven", "Copperdeep", "Haven"][week]);
            league.record(week as u64, result, guest);
            assert!(league.valid());
        }
        assert_eq!(league.points, [4, 1, 3]);
        assert_eq!(league.opponent(true, true), Some("Copperdeep"));
        assert_eq!(league.opponent(true, false), Some("Haven"));
        let mut restored: League =
            serde_json::from_str(&serde_json::to_string(&league).unwrap()).unwrap();
        restored.record(2, Some(0), "Haven");
        assert_eq!(league, restored);
        restored.record(3, None, "Copperdeep");
        assert_eq!(restored.champion, Some(Club::Home));
        assert_eq!(restored.stage(), 0);
        assert!(restored.valid());
        assert!(restored.lines().iter().all(|line| line.len() <= 34));
        restored.points[0] = 1;
        assert!(!restored.valid());
    }

    #[test]
    fn one_open_route_suffices_and_three_draws_are_valid() {
        let mut league = League::default();
        for week in 1..=3 {
            league.record(week, None, "Haven");
            assert!(league.valid());
        }
        league.record(6, Some(1), "Haven");
        assert_eq!(league.champion, Some(Club::Haven));
        assert!(league.valid());
    }
}
