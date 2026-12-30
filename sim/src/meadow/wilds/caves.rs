//! Each cave has a sheltered route, a cache route and sometimes a shortcut.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Passage {
    Gallery,
    Cache,
    Chute,
}
impl Passage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Gallery => "Echo gallery",
            Self::Cache => "Sealed armory",
            Self::Chute => "Crystal chute",
        }
    }
}
impl Ruin {
    pub fn depth(&self, t: &Company) -> u8 {
        if !self.dungeon() {
            return 0;
        }
        if t.study == 4 && self.mission.lock > 0 && self.mission.stranded.is_none() {
            2
        } else {
            t.study.div_ceil(4)
        }
    }
    pub fn passages(&self, seed: u32) -> Vec<Passage> {
        use Passage::*;
        let roll = (seed ^ u32::from(self.at)).wrapping_mul(2654435761);
        let mut routes = vec![Gallery, Cache];
        if roll & 0x8000 != 0 {
            routes.push(Chute);
        }
        if roll & 1 == 1 {
            routes.reverse();
        }
        routes
    }
    pub(super) fn explore(&mut self, team: &mut Company, heroes: &[Adventurer; 9], seed: u32) {
        use Passage::*;
        let room = team.study / 4;
        self.mission.mapped = self.mission.mapped.max(room + 1);
        let mut step = 1 + self.skill(heroes, 0);
        if room == 1 {
            if self.mission.passage.is_none() {
                let paths = self.passages(seed);
                self.mission.passage = Some(if self.setbacks > 0 || self.pressure > 4 {
                    Gallery
                } else if self.has_role(0) && !heroes[self.party.unwrap()[0] as usize].rare {
                    Cache
                } else if paths.contains(&Chute) {
                    Chute
                } else {
                    Gallery
                });
            }
            match self.mission.passage {
                Some(Cache) if self.mission.lock < 4 => {
                    self.mission.lock = (self.mission.lock + step).min(4);
                    return;
                }
                Some(Gallery) if self.has_role(1) => step += 1,
                Some(Chute) => step = 4,
                _ => {}
            }
        }
        if room == 2 && self.skill(heroes, 2) >= 2 {
            step += 1;
        }
        team.study = (team.study + step).min(4 * (room + 1));
    }
    pub fn cache(&self) -> bool {
        self.mission.passage == Some(Passage::Cache) && self.mission.lock == 4
    }
    pub(super) fn valid_passage(&self, seed: u32) -> bool {
        let m = &self.mission;
        (m.mapped >= 2) == m.passage.is_some()
            && m.passage.is_none_or(|p| self.passages(seed).contains(&p))
            && m.lock <= 4
            && (m.lock == 0 || m.passage == Some(Passage::Cache))
            && (m.mapped < 3 || m.passage != Some(Passage::Cache) || self.cache())
    }
}
