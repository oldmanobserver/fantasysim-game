//! Free adventurers are itinerants, separate from the resident workforce.
use super::*;
pub const VOLUNTEERS: [&str; 9] = [
    "Rowan", "Vela", "Bran", "Kestrel", "Mira", "Toren", "Sage", "Pella", "Ivar",
];
pub const CALLINGS: [&str; 3] = ["Scout", "Medic", "Warden"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adventurer {
    pub renown: u8,
    pub purse: u8,
    pub wounds: u32,
    pub ready: u64,
    #[serde(default)]
    pub rare: bool,
}
impl Adventurer {
    pub fn level(&self) -> u8 {
        1 + (self.renown / 2).min(2)
    }
    pub fn equipped(&self) -> bool {
        self.level() >= 2
    }
    pub fn gear(&self, id: usize) -> &'static str {
        if self.rare {
            ["Star", "Balm", "Aegis"][id % 3]
        } else if self.equipped() {
            ["Lamp", "Kit", "Shield"][id % 3]
        } else {
            "-"
        }
    }
}
impl Wilds {
    pub(super) fn valid_roster(&self, now: u64) -> bool {
        let mut rare = [false; 9];
        let mut pay = [0u8; 9];
        let mut earned = [0u8; 9];
        for site in &self.ruins {
            if site.party.is_some() != (site.contract && site.company.is_some()) {
                return false;
            }
            if let Some([a, b]) = site.party {
                if a >= 9 || b >= 9 || a == b {
                    return false;
                }
                if site.returned.is_some() {
                    rare[a as usize] |= site.cache();
                    pay[a as usize] += site.job.pay();
                    pay[b as usize] += site.job.pay();
                    earned[a as usize] += 1;
                    earned[b as usize] += 1;
                }
            }
        }
        self.heroes
            .iter()
            .zip(earned)
            .zip(pay)
            .zip(rare)
            .all(|(((h, n), amount), gift)| {
                h.rare == gift
                    && h.purse == amount - 4 * u8::from(n >= 2)
                    && h.renown == n
                    && h.ready <= now.saturating_add(720)
                    && (h.wounds > 0 || h.ready == 0)
            })
    }
}
impl Ruin {
    pub fn skill(&self, heroes: &[Adventurer; 9], role: u8) -> u8 {
        self.party
            .and_then(|p| p.into_iter().find(|i| i % 3 == role))
            .map_or(0, |i| {
                heroes[i as usize].level() + u8::from(heroes[i as usize].rare)
            })
    }
    pub fn has_role(&self, role: u8) -> bool {
        self.party.is_some_and(|p| p.iter().any(|n| n % 3 == role))
    }
    pub(super) fn recruit(&mut self, heroes: &[Adventurer; 9], now: u64, hostile: bool) -> bool {
        if !self.contract {
            return true;
        }
        let first = if hostile { 2 } else { 0 };
        let second = if self.setbacks > 0 {
            1
        } else if hostile {
            0
        } else {
            1
        };
        let choose = |role, exclude| {
            (0..9u8)
                .filter(|&n| {
                    Some(n) != self.mission.stranded
                        && n != exclude
                        && heroes[n as usize].ready <= now
                })
                .max_by_key(|&n| {
                    (
                        n % 3 == role,
                        heroes[n as usize].renown,
                        (u16::from(n) + self.at + u16::from(self.setbacks)) % 9,
                    )
                })
        };
        let Some(a) = choose(first, 9) else {
            return false;
        };
        let Some(b) = choose(second, a) else {
            return false;
        };
        self.party = Some([a, b]);
        true
    }
    pub(super) fn injury(&mut self, heroes: &mut [Adventurer; 9], now: u64) {
        if let Some([a, _]) = self.party {
            self.setbacks = self.setbacks.saturating_add(1);
            let rest = 720 >> self.skill(heroes, 1);
            let h = &mut heroes[a as usize];
            h.wounds = h.wounds.saturating_add(1);
            h.ready = now.saturating_add(rest);
        }
    }
    pub(super) fn payday(&self, heroes: &mut [Adventurer; 9]) {
        if let Some(party) = self.party {
            if self.cache() {
                heroes[party[0] as usize].rare = true;
            }
            for i in party {
                let h = &mut heroes[i as usize];
                h.renown += 1;
                h.purse += self.job.pay();
                // Second bounty buys permanent trade equipment from itinerant suppliers.
                if h.renown == 2 {
                    h.purse -= 4;
                }
            }
        }
    }
}
