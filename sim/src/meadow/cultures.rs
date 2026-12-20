//! Local traditions use the same staffed seats and road districts as civic services.
use super::*;
use services::Kind::{Forge, Grove, Guild, Library};
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cultures {
    population: [u32; 3],
    served: [u32; 3],
    pub(super) exchange: u32,
    homes: BTreeMap<Id, ([u32; 3], u32, u32)>,
}
impl Cultures {
    pub(super) fn joy(&self, id: Id) -> u32 {
        self.homes.get(&id).map_or(0, |(p, h, s)| {
            (6 * h + 4 * s) / p.iter().sum::<u32>().max(1)
        })
    }
}
impl City {
    pub(super) fn cultures_day(&mut self) {
        let mut review = Cultures::default();
        for (&id, r) in &self.world.economy.residents {
            let i = if self.elves(r.home) {
                2
            } else {
                usize::from(self.family(r.home).1 || self.mixed(r.home) && id.is_multiple_of(2))
            };
            review.population[i] += 1;
            review.homes.entry(r.home).or_default().0[i] += 1;
        }
        let mut seats = BTreeMap::<Id, [u32; 4]>::new();
        for s in self.world.services.sites.values().filter(|s| s.served > 0) {
            let Some(road) = s.road else { continue };
            let Some(i) = [Guild, Forge, Grove, Library]
                .iter()
                .position(|k| *k == s.kind)
            else {
                continue;
            };
            seats.entry(self.network[road as usize]).or_default()[i] += s.served;
        }
        for (&home, (people, local, shared)) in &mut review.homes {
            let Some(net) = self.district(home) else {
                continue;
            };
            let Some(left) = seats.get_mut(&net) else {
                continue;
            };
            for (i, &n) in people.iter().enumerate() {
                let take = n.min(left[i]);
                left[i] -= take;
                review.served[i] += take;
                *local += take;
            }
            if self
                .districts
                .get(&net)
                .is_some_and(|d| d.dwarves.max(d.elves) > 0 && d.dwarves.max(d.elves) < d.people)
            {
                *shared = left[3].min(people.iter().sum());
                left[3] -= *shared;
                review.exchange += *shared;
            }
        }
        self.world.cultures = review;
    }
    pub(super) fn valid_cultures(&self) -> bool {
        let c = &self.world.cultures;
        let mut pop = [0; 3];
        let mut local = 0;
        let mut shared = 0;
        for (&h, (p, l, s)) in &c.homes {
            if h >= SIZE || p.iter().any(|&n| n > 48) {
                return false;
            }
            let total = p.iter().sum::<u32>();
            if total == 0 || *l > total || *s > total {
                return false;
            }
            for i in 0..3 {
                pop[i] += p[i];
            }
            local += l;
            shared += s;
        }
        pop == c.population
            && (0..3).all(|i| c.served[i] <= pop[i])
            && c.served.iter().sum::<u32>() == local
            && c.exchange == shared
    }
    pub fn culture_lines(&self, selected: Option<Id>) -> Vec<String> {
        let c = &self.world.cultures;
        let mut v = vec!["Last midnight   Seats / people".into()];
        for (i, name) in [
            "Humans   Guild fairs",
            "Dwarves   Forge craft",
            "Elves   Grove tending",
        ]
        .iter()
        .enumerate()
        {
            v.push((*name).into());
            v.push(format!(
                "{} / {}   Need {}",
                c.served[i],
                c.population[i],
                c.population[i] - c.served[i]
            ));
        }
        v.extend([
            "Libraries in mixed districts".into(),
            format!("Shared stories   {}", c.exchange),
            "Local custom +6   Stories +4".into(),
            "Joy scales with participation".into(),
        ]);
        if let Some((id, (p, l, s))) = selected
            .filter(|&h| h < SIZE)
            .map(|h| self.root(h))
            .and_then(|h| c.homes.get_key_value(&h))
        {
            v.push(format!("Home {id}   Joy +{}", c.joy(*id)));
            v.push(format!("Human {}  Dwarf {}  Elf {}", p[0], p[1], p[2]));
            v.push(format!("Local {l}   Shared {s}"));
        } else {
            v.push("Select a home for attendance".into());
        }
        v
    }
}
#[test]
fn mixed_district_loses_and_recovers_shared_stories() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(12, 44).unwrap();
    c.edit(a, a + 40, Road);
    c.edit(a + SIDE, a + SIDE + 25, Homes);
    for (i, k) in [Guild, Forge, Library].into_iter().enumerate() {
        c.place_service(a + 4 * i as Id - k.size() * SIDE, k)?;
    }
    for _ in 0..900 {
        c.step();
    }
    let r = &c.world.cultures;
    assert!(r.served[0] > 0 && r.served[1] > 0 && r.exchange > 0 && r.exchange <= 75);
    assert!(r.homes.keys().any(|&h| r.joy(h) == 10));
    c.edit(a + 8, a + 9, Erase);
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.cultures.exchange, 0);
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut copy] {
        town.edit(a + 8, a + 9, Road);
        for _ in 0..720 {
            town.step();
        }
    }
    assert!(
        c.world == copy.world
            && c.world.cultures.exchange > 0
            && !c.world.finance.unlimited
            && c.world.finance.cash > 0
    );
    Ok(())
}
