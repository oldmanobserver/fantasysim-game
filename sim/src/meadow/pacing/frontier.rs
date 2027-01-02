use super::*;
use settlers::{Camp, Scenario, Settler};
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Origin {
    waiting: VecDeque<Household>,
    pub arrived: u32,
}
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
struct Household {
    members: BTreeMap<u64, Settler>,
    meals: u32,
    water: u32,
    distance: u32,
}
impl Origin {
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
    pub(in crate::meadow) fn valid(&self, w: &World) -> bool {
        let mut ids = BTreeSet::new();
        self.waiting.len() <= 120
            && self.waiting.iter().all(|h| {
                let Some((&first, _)) = h.members.first_key_value() else {
                    return false;
                };
                h.members.len() == 3
                    && (1..=7).contains(&h.distance)
                    && h.meals <= 24
                    && h.water <= 24
                    && h.members.iter().enumerate().all(|(i, (&id, p))| {
                        first > 0
                            && id <= w.economy.next_id
                            && id < u64::MAX / 16
                            && id == first + i as u64
                            && p.family == first
                            && ids.insert(id)
                            && (1..=7).contains(&p.ancestry)
                            && p.age_days < u32::MAX / 2
                            && p.name.len() <= 48
                            && !w.economy.residents.contains_key(&id)
                            && !w.camp.as_ref().is_some_and(|c| {
                                c.people.contains_key(&id) || c.home.moved.contains_key(&id)
                            })
                    })
            })
    }
}
impl City {
    /// One initial regional roster. Zero families selects an isolated settlement.
    pub fn begin_frontier(&mut self, families: u32) -> Result<(), String> {
        if self.world.settlement_source.is_some() || families > 120 || self.world.ticks != 0 {
            return Err("Choose the source once at founding".into());
        }
        let mut waiting = VecDeque::new();
        let mut next = self.world.economy.next_id;
        let mut source = City::new(self.world.seed, self.capacity);
        for n in 0..families {
            source.world.economy.next_id = 0;
            let roots = [1, 2, 4][(n as usize + self.world.seed as usize) % 3];
            let party = Camp::assemble(Scenario::Wilderness, &mut source, 5380, roots, 1, false)?;
            let first = next.checked_add(1).ok_or("No identity available")?;
            let mut members = BTreeMap::new();
            for mut p in party.people.into_values() {
                next = next.checked_add(1).ok_or("No identity available")?;
                p.family = first;
                let surname = [
                    "Brook", "Fern", "Moss", "Pine", "Oak", "Hill", "Dale", "Lake", "Vale", "Ford",
                    "Rose", "Elm",
                ][(n % 12) as usize];
                p.name = format!(
                    "{} {surname}",
                    p.name.split_whitespace().next().unwrap_or("Traveler")
                );
                members.insert(next, p);
            }
            waiting.push_back(Household {
                members,
                meals: 12,
                water: 12,
                distance: 1 + n % 3,
            });
        }
        self.world.economy.next_id = next;
        self.world.settlement_source = Some(Origin {
            waiting,
            arrived: 0,
        });
        Ok(())
    }
}
#[test]
fn finite_source() {
    for n in [0, 3, 120] {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.begin_frontier(n).unwrap();
        assert!(c.begin_frontier(1).is_err());
        assert_eq!(c.world.economy.next_id, 3 * u64::from(n));
        assert!(c.register().present().is_empty());
        let data = c.encode().unwrap();
        c.restore(&data).unwrap();
        assert_eq!(c.world.settlement_source.unwrap().waiting(), n as usize);
    }
}
