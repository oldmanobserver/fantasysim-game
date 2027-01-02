//! Civic specialties. Additional work accrues in hundredths so even a small
//! research desk can contribute and saves never discard fractional progress.
use super::*;
use services::{Kind, Kind::*, Site};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    pub engineering: u64,
    pub magic: u64,
    pub enchantment: u64,
    pub mana: u64,
    pub preserved: u64,
    pub spoiled: u64,
    pub fires: u64,
    pub burned: u64,
    fractions: [u64; 6],
    reserve: u64,
    pub(super) engineering_today: u32,
}
impl Ledger {
    pub(super) fn valid(&self) -> bool {
        self.fractions.iter().all(|&f| f < 100)
            && self.reserve <= self.preserved
            && self.engineering_today <= 8
    }
}
impl Site {
    pub fn daily_upkeep(&self) -> u32 {
        self.kind.upkeep() + 2 * u32::from(self.grandstand)
    }
    pub fn base_places(&self) -> u32 {
        self.kind.capacity() * (2 + u32::from(self.grandstand)) / 2
    }
    pub fn stadium_seats(&self) -> u32 {
        self.base_places() * u32::from(self.staff) / u32::from(self.kind.required())
    }
    pub(super) fn capacity(&self, style: u8) -> u32 {
        let extra = match (self.kind, style) {
            (Hospital | Watch | Granary | Kitchen | Shelter | Temple, 1)
            | (Granary | Kitchen | Shelter, 4) => self.bonus,
            _ => 0,
        };
        self.base_places() * (100 + extra) / 100
    }
}
#[derive(Default)]
pub(super) struct Daily([u64; 6]);
impl Daily {
    pub(super) fn contribute(
        &mut self,
        site: &Site,
        style: u8,
        day: u64,
        pts: &mut [u64; 4],
    ) -> u64 {
        let n = u64::from(site.served);
        let bonus = u64::from(site.bonus);
        let extra = distributed(n, bonus, day);
        match (site.kind, style) {
            (University, 1..=3) => self.0[style as usize - 1] += n.div_ceil(20) * bonus,
            (Academy, 1) => self.0[0] += n.div_ceil(25) * bonus,
            (Academy, 2 | 3) => self.0[style as usize + 1] += n.div_ceil(25) * bonus,
            (Library, 2) => self.0[5] += n.div_ceil(40) * bonus,
            (Library, 3) => pts[2] += extra,
            (Fire, _) => pts[1] += 2 * extra,
            (Forge | Grove, _) | (_, 4) => return n + extra,
            _ => {}
        }
        n
    }
    pub(super) fn settle(&self, services: &mut services::Services, learning: &mut u64) {
        let l = &mut services.specialties;
        let mut points = [0; 6];
        for (i, f) in l.fractions.iter_mut().enumerate() {
            *f += self.0[i];
            points[i] = *f / 100;
            *f %= 100;
        }
        l.engineering_today = points[1].min(8) as u32;
        l.engineering = l.engineering.saturating_add(points[1]);
        l.magic = l.magic.saturating_add(points[2]);
        l.enchantment = l.enchantment.saturating_add(points[3]);
        l.mana = l.mana.saturating_add(points[4]);
        l.preserved = l.preserved.saturating_add(points[5]);
        l.reserve = l.reserve.saturating_add(points[5]);
        *learning += points[..5].iter().sum::<u64>();
        // Archived findings keep teaching going through a closure or shortage.
        if *learning == 0 && l.reserve > 0 {
            *learning = 1;
            l.reserve -= 1;
        }
    }
}
pub(super) fn distributed(n: u64, pct: u64, day: u64) -> u64 {
    let product = n * pct;
    product / 100 + u64::from((day % 100) * (product % 100) % 100 < product % 100)
}
impl City {
    pub(super) fn storage_limit(&self, net: Id) -> u32 {
        // Store actual surplus through 90 winter days and 15 days of spring growth.
        // Allow half a year's harvest at rated capacity, including a buffer for losses.
        let capacity = if self.world.works.is_some() {
            self.capacity[0].min(256) * (180 * 720 / MEAL_INTERVAL as u32)
        } else {
            144
        };
        capacity.max(144) * (100 + self.district_effect(net, Granary, 2)) / 100
    }
    pub fn service_effect(&self, kind: Kind, style: u8) -> u32 {
        self.best_effect(None, kind, style)
    }
    pub fn district_effect(&self, net: Id, kind: Kind, style: u8) -> u32 {
        self.best_effect(Some(net), kind, style)
    }
    fn best_effect(&self, net: Option<Id>, kind: Kind, style: u8) -> u32 {
        self.world
            .services
            .sites
            .iter()
            .filter(|(id, s)| {
                s.kind == kind
                    && s.served > 0
                    && self.world.civics.get(**id).style == style
                    && s.road.is_some_and(|r| {
                        self.network[r as usize] != SIZE
                            && net.is_none_or(|n| n == self.network[r as usize])
                    })
            })
            .map(|(_, s)| s.bonus)
            .max()
            .unwrap_or(0)
    }
    // Live days only. Never touch meals already promised to a cart.
    pub(super) fn store_risks(&mut self) {
        let day = self.day();
        let mut losses = vec![];
        for (&id, &stock) in &self.world.economy.stock {
            if stock <= 36
                || !self.world.lots.get(&id).is_some_and(|l| l.kind == Farms)
                || self.world.economy.deliveries.contains_key(&id)
            {
                continue;
            }
            let net = self.district(id).unwrap_or(SIZE);
            let age = day + u64::from(id);
            let spoil = distributed(
                // Frontier farms dry surplus in their barns. Keep the first day's
                // working stock perishable and the older bulk stores slow to spoil.
                if self.world.works.is_some() {
                    u64::from((stock - 36).min(108)) / 12
                        + u64::from(stock.saturating_sub(144)) / 720
                } else {
                    u64::from(stock - 36) / 12
                },
                u64::from(100 - self.district_effect(net, Granary, 3)),
                age,
            );
            let spark = (age * 43 + u64::from(self.world.seed)) % 10000;
            let fire = spark < u64::from(100 - self.district_effect(net, Fire, 3));
            let damage = if fire {
                let loss = u64::from(stock) / 4;
                let reduction = (self.district_effect(net, Fire, 2)
                    + self.district_effect(net, Fire, 1))
                .min(35);
                loss * u64::from(100 - reduction) / 100
            } else {
                0
            };
            losses.push((id, spoil, damage));
        }
        let l = &mut self.world.services.specialties;
        for (id, spoil, burn) in losses {
            *self.world.economy.stock.get_mut(&id).unwrap() -= (spoil + burn) as u32;
            self.world.economy.lost += spoil + burn;
            l.spoiled = l.spoiled.saturating_add(spoil);
            l.fires = l.fires.saturating_add(u64::from(burn > 0));
            l.burned = l.burned.saturating_add(burn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn staffed(kind: Kind, bonus: u32) -> Site {
        Site {
            grandstand: false,
            staffing: 0,
            kind,
            served: 20,
            staff: kind.required(),
            progress: 6,
            demand: 20,
            total: 0,
            road: None,
            workers: vec![],
            bonus,
        }
    }
    #[test]
    fn specialty_output_uses_real_units() {
        let ward = staffed(Hospital, 20);
        assert_eq!(ward.capacity(1), 116 * 120 / 100);
        assert_eq!(ward.capacity(2), 10 * 8 + 3 * 12);
        assert_eq!(staffed(Shelter, 25).capacity(1), 15);
        assert_eq!(staffed(Kitchen, 25).capacity(4), 20);
        assert_eq!(staffed(Granary, 20).capacity(1), 28);
        assert_eq!(
            (1..=100).map(|day| distributed(3, 25, day)).sum::<u64>(),
            75
        );
    }
    #[test]
    fn specialist_research_and_archives_survive_reloading() {
        let mut s = services::Services::default();
        let mut learned = 0;
        for d in 1..=20 {
            let mut work = Daily::default();
            for (kind, style, bonus) in [
                (University, 2, 25),
                (University, 3, 25),
                (Academy, 3, 30),
                (Academy, 2, 25),
                (Library, 2, 20),
            ] {
                work.contribute(&staffed(kind, bonus), style, d, &mut [0; 4]);
            }
            let mut daily = 1;
            work.settle(&mut s, &mut daily);
            learned += daily;
            if d == 7 {
                s = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            }
        }
        let l = &s.specialties;
        assert_eq!(
            [l.engineering, l.magic, l.mana, l.enchantment, l.preserved],
            [5, 5, 6, 5, 4]
        );
        assert_eq!(learned, 41);
        for expected in [1, 1, 1, 1, 0] {
            let mut restored = 0;
            Daily::default().settle(&mut s, &mut restored);
            assert_eq!(restored, expected);
        }
        assert!(s.specialties.valid());
    }
}
