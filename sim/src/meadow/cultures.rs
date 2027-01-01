//! Local traditions use the same staffed seats and road districts as civic services.
use super::*;
use services::Kind::{Forge, Grove, Guild, Library};
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cultures {
    seasons: [u8; 3],
    patron: Option<usize>,
    population: [u32; 3],
    served: [u32; 3],
    pub(super) exchange: u32,
    #[serde(default)]
    attendance: BTreeMap<Id, u8>,
    homes: BTreeMap<Id, ([u32; 3], u32, u32)>,
}
impl Cultures {
    pub(super) fn participation(&self, id: Id) -> u8 {
        self.attendance.get(&id).copied().unwrap_or_default()
            | if self.homes.get(&id).is_some_and(|h| h.2 > 0) {
                8
            } else {
                0
            }
    }
    pub(super) fn benefit(&self, i: usize) -> bool {
        self.patron == Some(i) && self.seasons[i] == 90 && self.served[i] > 0
    }
    pub(super) fn joy(&self, id: Id) -> u32 {
        self.homes.get(&id).map_or(0, |(p, h, s)| {
            (6 * h + 4 * s) / p.iter().sum::<u32>().max(1)
        })
    }
}
impl City {
    pub fn endow(&mut self, i: usize) -> Result<&'static str, String> {
        let c = &self.world.cultures;
        if i >= 3 || c.seasons[i] < 90 || c.served[i] == 0 {
            return Err("Need 90 days of attendance and an active tradition.".into());
        }
        if c.patron == Some(i) {
            return Err("Already sponsored.".into());
        }
        if self.world.finance.available() < 300 {
            return Err("Reserve 300 crowns to endow a tradition.".into());
        }
        self.checkpoint();
        let f = &mut self.world.finance;
        if !f.unlimited {
            f.cash -= 300;
            f.outside += 300;
        }
        self.world.cultures.patron = Some(i);
        Ok([
            "Guild fairs add one crown per export job.",
            "Forge craft recovers two more meals per repair.",
            "Grove tending protects crops to 85%.",
        ][i])
    }
    pub(super) fn cultures_day(&mut self) {
        let mut review = Cultures::default();
        let mut storytellers = std::collections::BTreeSet::new();
        let mut districts = BTreeMap::<Id, u8>::new();
        for (&id, r) in &self.world.economy.residents {
            if let Some(district) = self.district(r.home) {
                *districts.entry(district).or_default() |= r.ancestry;
            }
            // The three patronages track customs, not the census. A
            // newcomer without forge or grove eligibility can attend fairs.
            let i = if r.ancestry & !7 != 0 {
                if r.ancestry & 4 != 0 {
                    2
                } else {
                    usize::from(r.ancestry & 2 != 0)
                }
            } else if self.elves(r.home) {
                2
            } else {
                usize::from(self.family(r.home).1 || self.mixed(r.home) && id.is_multiple_of(2))
            };
            // A family carrying multiple traditions can share stories even
            // after moving to a district with only one local custom.
            if r.ancestry.count_ones() > 1 {
                storytellers.insert(r.home);
            }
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
                if take > 0 {
                    *review.attendance.entry(home).or_default() |= 1 << i;
                }
                review.served[i] += take;
                *local += take;
            }
            let represented = districts.get(&net).copied().unwrap_or_default();
            let mixed = if represented & !7 != 0 {
                represented.count_ones() > 1
            } else {
                self.districts.get(&net).is_some_and(|d| {
                    d.dwarves.max(d.elves) > 0 && d.dwarves.max(d.elves) < d.people
                })
            };
            if storytellers.contains(&home) || mixed {
                *shared = left[3].min(people.iter().sum());
                left[3] -= *shared;
                review.exchange += *shared;
            }
        }
        let old = &self.world.cultures;
        review.patron = old.patron;
        for i in 0..3 {
            review.seasons[i] = (old.seasons[i] + u8::from(review.served[i] > 0)).min(90);
        }
        self.world.cultures = review;
    }
    pub(super) fn valid_cultures(&self) -> bool {
        let c = &self.world.cultures;
        if c.attendance.iter().any(|(id, &mask)| {
            !(1..=7).contains(&mask)
                || !c.homes.get(id).is_some_and(|(p, local, _)| {
                    *local >= mask.count_ones()
                        && p.iter()
                            .enumerate()
                            .all(|(i, &n)| n > 0 || mask & (1 << i) == 0)
                })
        }) {
            return false;
        }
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
        c.seasons
            .iter()
            .all(|&d| d <= 90 && u64::from(d) <= self.world.ticks.saturating_add(240) / 720)
            && c.patron.is_none_or(|i| i < 3 && c.seasons[i] == 90)
            && pop == c.population
            && (0..3).all(|i| c.served[i] <= pop[i])
            && c.served.iter().sum::<u32>() == local
            && c.exchange == shared
    }
    pub fn culture_lines(&self, selected: Option<Id>) -> Vec<String> {
        let c = &self.world.cultures;
        let mut v = vec!["Last midnight   Seats / people".into()];
        for (i, name) in ["Guild fairs", "Forge craft", "Grove tending"]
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
            "Mixed districts or ancestry".into(),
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
            v.push(format!("Guild {}  Forge {}  Grove {}", p[0], p[1], p[2]));
            v.push(format!("Local {l}   Shared {s}"));
        } else {
            v.push("Select a home for attendance".into());
        }
        v.push("One patronage   300 to switch".into());
        for (i, title) in ["Guild +1 export", "Forge +2 repair", "Grove 85% yield"]
            .into_iter()
            .enumerate()
        {
            let state = if c.benefit(i) {
                "On"
            } else if c.patron == Some(i) {
                "Idle"
            } else {
                ""
            };
            v.push(format!("{title}  {}/90 {state}", c.seasons[i]));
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

#[test]
fn seasonal_customs_require_actual_participation() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(12, 44).unwrap();
    c.edit(a, a + 44, Road);
    c.edit(a + SIDE, a + SIDE + 25, Homes);
    for (i, k) in [Guild, Forge].into_iter().enumerate() {
        c.place_service(a + 4 * i as Id - k.size() * SIDE, k)?;
    }
    c.edit(a + 10 - 2 * SIDE, a + 15 - SIDE, Commerce);
    c.edit(a + 17 - SIDE, a + 21 - SIDE, Industry);
    c.edit(a + 23 - 4 * SIDE, a + 34 - SIDE, Farms);
    assert!(c.endow(0).is_err());
    for _ in 0..95 * 720 {
        c.step();
    }
    let mut craft = c.clone();
    let before = c.world.finance.cash;
    c.endow(0)?;
    craft.endow(1)?;
    assert_eq!(c.world.finance.cash, before - 300);
    assert!(c.endow(2).is_err());
    let mut copy = City::new(46, c.capacity);
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut craft, &mut copy] {
        for _ in 0..720 {
            town.step();
        }
        assert!(
            town.valid_finance() && !town.world.finance.unlimited && town.world.economy.conserved()
        );
    }
    assert!(c.world == copy.world);
    assert!(c.world.cultures.benefit(0) && craft.world.cultures.benefit(1));
    assert!(
        c.world.finance.firms.values().map(|a| a.sales).sum::<i64>()
            > craft
                .world
                .finance
                .firms
                .values()
                .map(|a| a.sales)
                .sum::<i64>()
    );
    c.endow(1)?;
    assert!(!c.world.cultures.benefit(0));
    Ok(())
}

#[test]
fn extended_district_shares_stories_and_counts_every_public_place() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(12, 44).unwrap();
    c.edit(a, a + 40, Road);
    c.edit(a + SIDE, a + SIDE + 25, Homes);
    let library = a - Library.size() * SIDE;
    c.place_service(library, Library)?;
    for _ in 0..900 {
        c.step();
    }
    let total = c.world.economy.residents.len() as u32;
    assert!(total > 1);
    for r in c.world.economy.residents.values_mut() {
        r.ancestry = 128;
    }
    let h = c.world.economy.residents.values().next().unwrap().home;
    assert_eq!(c.civic_design(h, CivicPlan::default()).style, 4);
    c.service_staff();
    c.cultures_day();
    assert_eq!(c.world.services.sites[&library].demand, total);
    assert_eq!(c.world.cultures.exchange, 0);
    c.world
        .economy
        .residents
        .values_mut()
        .next()
        .unwrap()
        .ancestry = 8;
    c.cultures_day();
    assert!(c.world.cultures.exchange > 0);
    assert_eq!(c.world.cultures.population.iter().sum::<u32>(), total);
    assert!(c.valid_cultures());
    Ok(())
}
