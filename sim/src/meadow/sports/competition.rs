//! Four weekly contests. Store just the progress required to resume after a save.
//! Club entries stand in when the town cannot yet fill all four places.
use super::Sport;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contest {
    round: u16,
    // Seconds for the track, successful returns for the field, points elsewhere.
    marks: [u16; 4],
    entrants: [u64; 4],
    wind: u16,
    #[serde(default)]
    training: [u16; 4],
    // Round of elimination at the range, zero while still in contention.
    out: [u16; 4],
    rune: Rune,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Rune {
    #[default]
    Central,
    Carried(usize),
    Ward,
    Blink,
    Overtime,
}

fn draw(mut seed: u64, lane: usize) -> u16 {
    seed = seed.wrapping_add((lane as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d049bb133111eb);
    (seed ^ (seed >> 31)) as u16
}

impl Contest {
    pub(crate) fn marks(&self) -> ([u16; 4], [u16; 4]) {
        (self.marks, self.out)
    }
    pub(crate) fn train(&mut self, skills: [u16; 4]) {
        self.training = skills;
    }
    pub fn prepare(&mut self, weather: &str, entrants: [u64; 4]) {
        if self.round == 0 {
            self.entrants = entrants;
            self.wind = match weather {
                "Storm" => 3,
                "Heavy rain" | "Hard frost" => 2,
                "Snow" | "Showers" | "Drought" => 1,
                _ => 0,
            };
        }
    }

    pub fn advance(&mut self, sport: Sport, round: u16, seed: u64, crowd: u32) {
        if sport == Sport::Skyball || round <= self.round || round > 15 {
            return;
        }
        self.round = round;
        if sport == Sport::Rune {
            self.capture(seed, crowd);
            return;
        }
        for lane in 0..4 {
            let form = draw(self.entrants[lane], lane);
            let roll = draw(seed, lane);
            let pace = form % 5;
            let focus = ((form / 5) % 5 + self.training[lane]).min(4);
            let stamina = (form / 25) % 5;
            self.marks[lane] += match sport {
                Sport::Drake => {
                    // Each of five laps consists of a straight, a bend and a climb.
                    let terrain = match round % 3 {
                        1 => 4 - pace,
                        2 => (4 - focus) * (1 + self.wind),
                        _ => (4 - stamina) * round / 3,
                    };
                    12 + roll % 7 + terrain + self.wind
                }
                Sport::Moonbow if self.out[lane] == 0 => {
                    let distance = (round - 1) / 5;
                    let misses = (roll % 9 + distance + self.wind)
                        .saturating_sub((focus + stamina + pace) / 3);
                    10u16.saturating_sub(misses)
                }
                Sport::Craft => {
                    // Each judging pass scores finish, originality and punctuality.
                    let skill = match round % 3 {
                        1 => focus,
                        2 => stamina,
                        _ => pace,
                    };
                    (1 + skill + roll % 8).min(10)
                }
                _ => 0,
            };
        }
        if sport == Sport::Moonbow && matches!(round, 5 | 10) {
            let last = self
                .order(sport)
                .into_iter()
                .rev()
                .find(|&i| self.out[i] == 0);
            if let Some(i) = last {
                self.out[i] = round;
            }
        }
    }

    fn capture(&mut self, seed: u64, crowd: u32) {
        let attack = usize::from(draw(seed, 0) % 100 >= 50 + crowd.min(12) as u16);
        let roll = draw(seed, 1) % 100;
        self.rune = match self.rune {
            Rune::Carried(side) if side == attack || roll < 30 => {
                self.marks[side] += 1;
                Rune::Central
            }
            Rune::Ward => Rune::Central,
            _ if roll < 15 => Rune::Ward,
            _ if roll >= 85 => {
                self.marks[attack] += 1;
                Rune::Blink
            }
            _ => Rune::Carried(attack),
        };
        if self.round == 15 && self.marks[0] == self.marks[1] {
            self.marks[attack] += 1;
            self.rune = Rune::Overtime;
        }
    }

    fn order(&self, sport: Sport) -> [usize; 4] {
        let mut lanes = [0, 1, 2, 3];
        // In a tie the better seeded entry advances.
        lanes.sort_by_key(|&i| {
            (
                self.out[i] != 0,
                15 - self.out[i],
                if sport == Sport::Drake {
                    self.marks[i]
                } else {
                    u16::MAX - self.marks[i]
                },
                draw(self.entrants[i], i),
            )
        });
        lanes
    }

    pub fn winner(&self, sport: Sport) -> Option<usize> {
        (self.round == 15 && sport != Sport::Skyball).then(|| self.order(sport)[0])
    }

    pub fn entrant(&self, slot: usize) -> Option<u64> {
        self.entrants.get(slot).copied().filter(|&id| id != 0)
    }

    pub fn label(sport: Sport, slot: usize) -> &'static str {
        let names: &[&str] = match sport {
            Sport::Skyball => &["Kites", "Drakes"],
            Sport::Rune => &["Owls", "Foxes"],
            Sport::Drake => &["Emberwing", "Stormclaw", "Nightscale", "Copperfang"],
            Sport::Moonbow => &["Ash", "Yew", "Elm", "Willow"],
            Sport::Craft => &["Smith", "Carver", "Tailor", "Enchanter"],
        };
        names.get(slot).copied().unwrap_or("Reserve")
    }

    pub fn lines(&self, sport: Sport) -> Vec<String> {
        if sport == Sport::Skyball || self.round == 0 {
            return Vec::new();
        }
        let round = self.round;
        if sport == Sport::Rune {
            let play = match self.rune {
                Rune::Central => "Rune reset",
                Rune::Carried(0) => "Owls carry the rune",
                Rune::Carried(_) => "Foxes carry the rune",
                Rune::Ward => "Ward blocks next raid",
                Rune::Blink => "Blink! Instant return",
                Rune::Overtime => "Overtime return",
            };
            return vec![
                format!("Raid {round}/15   {play}"),
                format!("Owls {}  -  {} Foxes", self.marks[0], self.marks[1]),
            ];
        }
        let heading = match sport {
            Sport::Drake => format!("Lap {}/5   Wind {}/3", round.div_ceil(3), self.wind),
            Sport::Moonbow => format!("Arrow {round}/15   {} paces", 20 * round.div_ceil(5)),
            _ => format!(
                "Pass {}/5   {}",
                round.div_ceil(3),
                ["Speed", "Quality", "Creativity"][usize::from(round % 3)]
            ),
        };
        let mut lines = vec![heading];
        for (place, i) in self.order(sport).into_iter().enumerate() {
            let label = Self::label(sport, i);
            let mark = self.marks[i];
            let score = if sport == Sport::Drake {
                format!("{}:{:02}", mark / 60, mark % 60)
            } else if self.out[i] != 0 {
                format!("{mark} out")
            } else {
                format!("{mark} pts")
            };
            lines.push(format!("{}. {label}  {score}", place + 1));
        }
        lines
    }

    pub fn valid(&self, sport: Sport) -> bool {
        if self.round == 0 || sport == Sport::Skyball {
            return self == &Self::default();
        }
        if self.round > 15 || self.wind > 3 || self.training.iter().any(|&n| n > 3) {
            return false;
        }
        if sport != Sport::Moonbow && self.out != [0; 4] {
            return false;
        }
        if sport != Sport::Rune && self.rune != Rune::Central {
            return false;
        }
        let round = self.round;
        match sport {
            Sport::Drake => self.marks.iter().all(|&m| (12..=41 * round).contains(&m)),
            Sport::Rune => {
                self.marks[2..] == [0, 0]
                    && u32::from(self.marks[0]) + u32::from(self.marks[1]) <= u32::from(round) + 1
                    && !matches!(self.rune, Rune::Carried(i) if i > 1)
                    && (self.rune != Rune::Overtime || round == 15)
                    && (round < 15 || self.marks[0] != self.marks[1])
            }
            Sport::Moonbow => {
                self.out
                    .iter()
                    .all(|&v| matches!(v, 0 | 5 | 10) && v <= round)
                    && [5, 10]
                        .iter()
                        .all(|v| self.out.iter().filter(|n| *n == v).count() <= 1)
                    && self
                        .marks
                        .iter()
                        .zip(self.out)
                        .all(|(&m, out)| m <= 10 * if out == 0 { round } else { out })
            }
            Sport::Craft => self.marks.iter().all(|&m| m > 0 && m <= round * 10),
            Sport::Skyball => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_disciplines_replay_from_each_midpoint() {
        for sport in [Sport::Drake, Sport::Rune, Sport::Moonbow, Sport::Craft] {
            let mut contest = Contest::default();
            contest.prepare("Storm", [12, 33, 35, 67]);
            for round in 1..=15 {
                let mut restored: Contest =
                    serde_json::from_str(&serde_json::to_string(&contest).unwrap()).unwrap();
                let seed = 947 * u64::from(round);
                contest.advance(sport, round, seed, 30);
                restored.advance(sport, round, seed, 30);
                restored.advance(sport, round, 0, 0);
                assert_eq!(contest, restored);
                assert!(contest.valid(sport));
                assert!(contest.lines(sport).iter().all(|s| s.len() <= 34));
                assert_eq!(contest.winner(sport).is_some(), round == 15);
            }
            match sport {
                Sport::Drake => assert_eq!(
                    contest.marks[contest.winner(sport).unwrap()],
                    *contest.marks.iter().min().unwrap()
                ),
                Sport::Moonbow => assert_eq!(contest.out.iter().filter(|&&n| n == 0).count(), 2),
                Sport::Rune => assert_ne!(contest.marks[0], contest.marks[1]),
                Sport::Craft => assert!(contest.marks.iter().all(|&n| n > 0)),
                _ => unreachable!(),
            }
            contest.marks[0] = u16::MAX;
            assert!(!contest.valid(sport));
        }
    }

    #[test]
    fn wind_slows_riders_and_eliminated_archers_stop_scoring() {
        let mut clear = Contest::default();
        let mut storm = Contest::default();
        let mut range = Contest::default();
        storm.prepare("Storm", [0; 4]);
        for r in 1..=5 {
            clear.advance(Sport::Drake, r, 9, 0);
            storm.advance(Sport::Drake, r, 9, 0);
            range.advance(Sport::Moonbow, r, 9, 0);
        }
        assert!(clear.marks.iter().zip(storm.marks).all(|(&a, b)| a < b));
        let i = range.out.iter().position(|&n| n == 5).unwrap();
        let score = range.marks[i];
        for r in 6..=15 {
            range.advance(Sport::Moonbow, r, 17, 0);
        }
        assert_eq!(range.marks[i], score);
        assert_ne!(range.winner(Sport::Moonbow), Some(i));
    }
}
