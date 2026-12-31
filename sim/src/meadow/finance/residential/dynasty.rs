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
                for site in self.world.banking.portfolio(home).take(3) {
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
