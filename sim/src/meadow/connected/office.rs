use super::*;
use society::Passport;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    Steward,
    Envoy,
    Builder,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Governor {
    pub identity: Passport,
    pub since: u64,
}
impl Governor {
    // A resident keeps the same name, ambition and temperament after moving.
    fn signature(self) -> u64 {
        let p = self.identity;
        let n = p.world.rotate_left(21) ^ p.map.wrapping_mul(7919) ^ p.person;
        let n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        n ^ (n >> 31)
    }
    pub fn name(self) -> String {
        let n = self.signature() as usize;
        let given = [
            "Anwen", "Bryn", "Calla", "Dorin", "Eira", "Fenn", "Galen", "Halla", "Ivo", "Jora",
            "Kiran", "Lysa", "Mara", "Niall", "Orla", "Perrin",
        ];
        let family = [
            "Ash", "Birch", "Copper", "Dawn", "Elm", "Fern", "Glen", "Hill", "Iron", "Juniper",
            "Lake", "Moss", "Oak", "Reed", "Stone", "Vale",
        ];
        format!(
            "{} {}{}",
            given[n % 16],
            family[n / 16 % 16],
            ["brook", "well", "wood", "ford", "mere", "fall", "bank", "field"][n / 256 % 8]
        )
    }
    pub fn temper(self) -> Temper {
        [Temper::Steward, Temper::Envoy, Temper::Builder][(self.signature() / 2048 % 3) as usize]
    }
    pub fn ambition(self) -> Mandate {
        [Mandate::Care, Mandate::Work, Mandate::Trade][(self.signature() / 6144 % 3) as usize]
    }
}
impl Government {
    pub(super) fn select_governor(
        &mut self,
        c: &City,
        world: u64,
        map: u64,
        day: u64,
        election: bool,
    ) {
        let previous = self.leader;
        let mut best = None;
        for (&id, r) in &c.world.economy.residents {
            if !c.working_age(id)
                || c.on_duty(id)
                || r.blocked
                || c.world
                    .finance
                    .councils
                    .iter()
                    .any(|v| v.governor == Some(id))
            {
                continue;
            }
            let candidate = Governor {
                identity: c.world.society.passport(world, map, id),
                since: day,
            };
            let incumbent = previous.is_some_and(|p| p.identity == candidate.identity);
            if incumbent && !election {
                return;
            }
            let score = (
                candidate.ambition() == self.mandate,
                incumbent,
                candidate.signature(),
            );
            if best.is_none_or(|(rank, _)| score > rank) {
                best = Some((score, candidate));
            }
        }
        let next = best.map(|(_, g)| g);
        if next.map(|g| g.identity) == previous.map(|g| g.identity) {
            return;
        }
        self.leader = next;
        if let Some(p) = previous {
            self.successions = self.successions.saturating_add(1);
            self.record(day, format!("{} leaves office", p.name()));
        }
        if let Some(p) = next {
            self.record(day, format!("{} takes office / {:?}", p.name(), p.temper()));
        } else {
            self.record(day, "Vacant / council keeps standing policy".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::trade::tests::village;
    use super::*;
    #[test]
    fn succession_keeps_identity() {
        let mut c = village();
        let mut g = Government::default();
        g.select_governor(&c, 71, 1, 7, true);
        let first = g.leader.unwrap();
        g.select_governor(&c, 71, 1, 14, false);
        assert_eq!(g.leader, Some(first));
        c.world
            .economy
            .residents
            .retain(|&id, _| c.world.society.passport(71, 1, id) != first.identity);
        g.select_governor(&c, 71, 1, 21, false);
        assert_ne!(g.leader.unwrap().identity, first.identity);
        assert_eq!(g.successions, 1);
        assert_eq!(first.name(), Governor { since: 42, ..first }.name());
    }
}
