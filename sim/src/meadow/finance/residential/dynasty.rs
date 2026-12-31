//! Combine branches by founder, never by a potentially repeated surname.
use super::*;
#[derive(Default)]
struct House {
    value: i128,
    properties: usize,
    firms: usize,
    generation: u32,
    name: String,
    homes: Vec<Id>,
}
impl City {
    pub fn prominent_families(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let Some(m) = &f.housing else {
            return vec!["Start the private market first.".into()];
        };
        let mut houses = BTreeMap::<u64, House>::new();
        let focus = selected.filter(|&i| i < SIZE).map(|i| self.root(i));
        for (&home, a) in &f.households {
            let Some((founder, head, generation, _)) = self.dynasty(home) else {
                continue;
            };
            let h = houses.entry(founder).or_default();
            if h.name.is_empty() {
                h.name = self
                    .resident_name(head)
                    .split_whitespace()
                    .last()
                    .unwrap_or("Family")
                    .to_owned();
            }
            h.value +=
                i128::from(a.cash) + i128::from(m.equity(home)) - i128::from(a.emergency_due);
            h.properties += usize::from(m.owns(home)) + usize::from(m.rentals.contains_key(&home));
            h.homes.push(home);
            h.generation = h.generation.max(generation.saturating_add(1));
            for site in self.world.banking.portfolio(home) {
                if let Some(firm) = f.firms.get(&site) {
                    h.firms += 1;
                    h.value += i128::from(firm.value) + i128::from(firm.cash);
                }
            }
        }
        let mut ranked: Vec<_> = houses.into_iter().collect();
        ranked.sort_by_key(|(id, h)| (std::cmp::Reverse(h.value), *id));
        let mut lines = vec![format!(
            "{} families · {} exchanges",
            ranked.len(),
            m.exchanges
        )];
        if let Some((a, b, n)) = m.contest {
            lines.push(format!("Patrons {a} vs {b} · {n} cr donated"));
            lines.push(format!("Home {a} leads · council confidence +2"));
        }
        if let Some((id, buyer, price)) = m.auction {
            lines.push(format!(
                "Auction {id} · {} · {price} cr",
                buyer.map_or_else(|| "outside".to_string(), |b| format!("home {b}"))
            ));
        }
        if let Some(home) = focus {
            if let Some((pos, (_, h))) = ranked
                .iter()
                .enumerate()
                .find(|(_, (_, h))| h.homes.contains(&home))
            {
                lines.push(format!(
                    "Selected #{} · {} · {} cr",
                    pos + 1,
                    h.name,
                    h.value
                ));
                lines.push(format!(
                    "{} households · generation {}",
                    h.homes.len(),
                    h.generation
                ));
                lines.push(format!("Family outlook: {}", self.taste(home).label()));
                if let Some((founder, ..)) = self.dynasty(home) {
                    lines.extend(
                        m.family_dates(founder)
                            .take(17usize.saturating_sub(lines.len())),
                    );
                }
                for site in self
                    .world
                    .banking
                    .portfolio(home)
                    .take(17usize.saturating_sub(lines.len()).min(3))
                {
                    lines.push(format!("{} · {}", site, self.street_address(site)));
                }
            }
        }
        lines.push("Family · crowns · properties / firms / gen".into());
        for (i, (_, h)) in ranked.iter().take(18 - lines.len()).enumerate() {
            lines.push(format!(
                "{}. {}  {}  · {} / {} / {}",
                i + 1,
                h.name,
                h.value,
                h.properties,
                h.firms,
                h.generation
            ));
        }
        lines
    }
}

impl HousingMarket {
    pub(in crate::meadow) fn patron_bonus(&self, id: Id) -> u32 {
        if self.owns(id) && self.contest.is_some_and(|(i, _, _)| i == id) {
            2
        } else {
            0
        }
    }
}
impl City {
    // Rival branches compete to sponsor one struggling household each month.
    pub(super) fn patronage(&mut self) {
        let f = &self.world.finance;
        let market = f.housing.as_ref().unwrap();
        let mut bids = Vec::new();
        for (&id, a) in &f.households {
            if a.cash < 800 || market.grade(id) < 2 || !market.owns(id) || market.wear(id) > 0 {
                continue;
            }
            let Some((founder, _, _, _)) = self.dynasty(id) else {
                continue;
            };
            let Some(net) = self.district(id) else {
                continue;
            };
            let ceiling = (a.cash - 700).min(1500);
            let gift = self.taste(id).donation(ceiling);
            bids.push((gift, market.prestige(id), id, founder, net));
        }
        bids.sort_unstable();
        let mut award = None;
        for &(gift, _, a, line, net) in bids.iter().rev() {
            let Some(&(other, _, b, _, _)) = bids.iter().rev().find(|v| v.3 != line && v.4 == net)
            else {
                continue;
            };
            if let Some((&to, _)) = f
                .households
                .iter()
                .filter(|&(&id, h)| h.cash < 100 && self.district(id) == Some(net))
                .min_by_key(|&(&id, h)| (h.cash, id))
            {
                award = Some((a, gift, b, other, to));
                break;
            }
        }
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        m.contest = None;
        if let Some((a, x, b, y, to)) = award {
            f.households.get_mut(&a).unwrap().cash -= x;
            f.households.get_mut(&b).unwrap().cash -= y;
            f.households.get_mut(&to).unwrap().cash += x + y;
            m.contest = Some((a, b, x + y));
        }
    }
}

impl City {
    pub(in crate::meadow) fn owner_families(&self) -> BTreeMap<Id, u64> {
        self.world
            .finance
            .households
            .keys()
            .map(|&i| (i, self.dynasty(i).map_or(u64::MAX - u64::from(i), |v| v.0)))
            .collect()
    }
}
impl HousingMarket {
    pub(super) fn landlords(&self, branches: &BTreeMap<Id, u64>) -> BTreeMap<u64, usize> {
        let mut held = BTreeMap::new();
        for i in self.rentals.keys() {
            if let Some(&line) = branches.get(i) {
                *held.entry(line).or_default() += 1;
            }
        }
        held
    }
}
#[test]
fn related_buyers_leave_room_for_other_families() {
    let mut m = HousingMarket::default();
    let mut accounts = BTreeMap::new();
    let mut branches = BTreeMap::new();
    for id in 1..=8 {
        accounts.insert(
            id,
            Account {
                cash: 3000 - i64::from(id),
                ..Default::default()
            },
        );
        m.contracts.insert(
            id,
            Tenure {
                owned: id <= 4,
                price: 100,
                rent: 2,
                ..Default::default()
            },
        );
        branches.insert(id, if id < 4 { 1 } else { u64::from(id) });
    }
    let mut outside = 0;
    m.invest(&mut accounts, &mut outside, &branches);
    m.invest(&mut accounts, &mut outside, &branches);
    assert_eq!(m.rentals.len(), 3);
    assert!(m.rentals.contains_key(&4));
    assert_eq!(outside, 300);
    assert!(m.valid_rentals());
}
