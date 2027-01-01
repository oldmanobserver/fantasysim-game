//! The low three bits retain the original identities. A resident may inherit
//! any nonempty combination. Architectural traditions remain a separate choice.
use super::*;

pub const PEOPLES: [&str; 8] = [
    "Human",
    "Dwarf",
    "Elf",
    "Gnome",
    "Halfling",
    "Draconian",
    "Orc",
    "Goblin",
];

pub fn heritage_label(roots: u8) -> &'static str {
    static LABELS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        (0u16..256)
            .map(|mask| {
                if mask == 0 {
                    return "Unknown".to_string();
                }
                PEOPLES
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &name)| (mask & (1 << i) != 0).then_some(name))
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .collect()
    });
    &labels[usize::from(roots)]
}

// New households retain the building's existing local style on rehousing.
// The original three groups can still carry their traditional style.
pub(super) fn local_style(mask: u8) -> u8 {
    match mask & 7 {
        0 => 0,
        n => n.trailing_zeros() as u8,
    }
}

impl City {
    pub fn welcome_all_peoples(&mut self) {
        self.world.economy.all_peoples = true;
    }
    pub(super) fn arriving_roots(&self, home: Id, id: u64, wide: bool) -> u8 {
        let traditional = Resident::founder(self.world.origins.get(&home), id);
        let rule = self.zone_rule(home);
        if !wide && rule.mask <= 7 {
            return traditional;
        }
        // Households usually share a background. A minority of households
        // have partners from different peoples, independent of housing style.
        let seed = (u64::from(home) ^ u64::from(self.world.seed)).wrapping_mul(0x9e3779b97f4a7c15);
        let offset = if seed % 5 == 0 { id } else { 0 };
        let eligible = match rule.mode {
            2 => rule.mask,
            1 if !(u32::from(home) ^ self.world.seed).is_multiple_of(4) => rule.mask,
            _ => u8::MAX,
        };
        let index = (seed >> 32).wrapping_add(offset) % u64::from(eligible.count_ones());
        (0..8)
            .map(|bit| 1u8 << bit)
            .filter(|v| v & eligible != 0)
            .nth(index as usize)
            .unwrap_or(traditional)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_lifespans_and_inherited_names_are_total() {
        for mask in 1..=u8::MAX {
            let life = lives::span(mask);
            assert!(life.grown > 0 && life.grown < life.elder && life.elder < life.end);
            assert_eq!(
                heritage_label(mask).split('/').count(),
                mask.count_ones() as usize
            );
            assert!(local_style(mask) < 3);
        }
    }
    #[test]
    fn all_peoples_walk_work_and_reload() -> Result<(), String> {
        let mut city = City::living_street([36, 12, 16, 30, 24])?;
        let mut roots = 0;
        for (&id, r) in &city.world.economy.residents {
            roots |= r.ancestry;
            assert!(!city.resident_name(id).is_empty());
            assert!(!city.resident_profile(id).unwrap()[0].contains("Unknown"));
            assert!(city.life_scale(id) > 0.);
        }
        assert_eq!(roots, 255);
        for _ in 0..1440 {
            city.step();
        }
        let bytes = city.encode()?;
        let mut copy = City::new(46, city.capacity);
        copy.restore(&bytes)?;
        assert!(copy.world.economy.all_peoples);
        assert_eq!(copy.encode()?, bytes);
        Ok(())
    }
    #[test]
    #[ignore = "Three live years of Living Street, monthly saves and resident checks"]
    fn living_street_three_years() -> Result<(), String> {
        let mut city = City::living_street([36, 12, 16, 30, 24])?;
        for month in 1..=36 {
            for _ in 0..30 * 720 {
                city.step();
            }
            let bytes = city.encode()?;
            let mut copy = City::new(46, city.capacity);
            copy.restore(&bytes)
                .map_err(|e| format!("month {month} {e}"))?;
            assert!(copy.encode()? == bytes, "month {month} round trip");
            for &id in copy.world.economy.residents.keys() {
                assert!(!copy.daily_action(id).is_empty());
                assert!(copy.life_scale(id) > 0.);
                assert!(copy.resident_profile(id).is_some());
            }
            println!(
                "Month {month}  {} residents  {} bytes",
                copy.world.economy.residents.len(),
                bytes.len()
            );
            assert!(!copy.world.economy.residents.is_empty());
            city = copy;
        }
        Ok(())
    }
    #[test]
    fn free_play_uses_the_selected_arrival_pool() -> Result<(), String> {
        for expanded in [false, true] {
            let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
            if expanded {
                city.welcome_all_peoples();
            }
            let a = tile(44, 46).unwrap();
            city.author(creator::Action::Village, a, a)?;
            for _ in 0..140 {
                city.step();
            }
            let mask = city
                .world
                .economy
                .residents
                .values()
                .fold(0, |a, r| a | r.ancestry);
            assert_ne!(mask, 0);
            assert_eq!(mask > 7, expanded);
            let bytes = city.encode()?;
            city.restore(&bytes)?;
            assert!(city.validate_economy());
        }
        Ok(())
    }
}
