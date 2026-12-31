//! Signature institutions. One strongest daily contribution per tradition and
//! institution, requiring an eligible population, a connected road and full staff.
use super::*;
use services::Kind::{self, *};
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heritage {
    pub stone: u32,
    pub morale: u32,
    pub injuries: BTreeMap<Id, u32>,
    pub recovered: u64,
    #[serde(default)]
    pub waiting: u32,
    #[serde(default)]
    pub treated: u32,
    pub injury_day: u64,
    pub technical: u64,
    pub arcane: u64,
    pub integration: u64,
}
impl City {
    pub fn signature_lock(&self, k: Kind) -> Option<String> {
        let tier = services::SIGNATURES.iter().position(|&v| v == k)? % 5;
        let population = [25, 50, 75, 100, 150][tier];
        let research = [0, 5, 15, 30, 60][tier];
        let culture = [0, 0, 5, 10, 15][tier];
        if self.total.people < population
            || self.world.services.research < research
            || self.world.services.culture < culture
        {
            Some(format!(
                "Need {population} residents {research} research {culture} culture"
            ))
        } else {
            None
        }
    }
    pub(super) fn signature_units(&self, id: Id) -> u32 {
        let s = &self.world.services.sites[&id];
        if s.bonus == 0 {
            return 0;
        }
        (s.served * (100 + s.bonus)).div_ceil(1000)
    }
    pub(super) fn signature_day(&mut self) {
        self.world.heritage.morale = 0;
        let mut output = BTreeMap::<Kind, u32>::new();
        for (&id, s) in &self.world.services.sites {
            if s.kind.signature().is_some()
                && s.bonus > 0
                && s.road.is_some_and(|r| self.network[r as usize] != SIZE)
            {
                let best = output.entry(s.kind).or_default();
                *best = (*best).max(self.signature_units(id));
            }
        }
        for (k, n) in output {
            let w = &mut self.world;
            let s = &mut w.services;
            let led = &mut s.specialties;
            let mut study = 0;
            match k {
                Exchange => s.prosperity += n,
                Mint | Vault => {
                    let f = &mut w.finance;
                    let gain = if k == Mint {
                        i64::from(n).min(f.revenue.max(0))
                    } else {
                        (f.available().max(0) / 1000).min(n.into())
                    };
                    f.cash += gain;
                    f.revenue += gain;
                    f.net += gain;
                    f.outside -= gain;
                }
                Engineering => {
                    study = u64::from(n);
                    led.engineering = led.engineering.saturating_add(study);
                    led.engineering_today = (led.engineering_today + n).min(8)
                }
                Merchants => {
                    s.prosperity += n;
                    s.culture += n / 2
                }
                Cathedral => {
                    s.culture += n;
                    w.lineage.mandate = (w.lineage.mandate + 1).min(100)
                }
                GreatForge => {
                    s.prosperity += n;
                    s.safety += n / 2
                }
                Runes => {
                    study = u64::from(n);
                    led.enchantment = led.enchantment.saturating_add(study)
                }
                Masons => {
                    let count = n.min(1_000_000u32.saturating_sub(w.heritage.stone));
                    w.heritage.stone += count;
                    w.strata.stone += count
                }
                Ancestors => {
                    s.culture += n;
                    w.heritage.morale = w.heritage.morale.max(n)
                }
                SacredGrove => {
                    s.health += n;
                    s.culture += n / 2
                }
                Moonwell => {
                    study = u64::from(n);
                    led.mana = led.mana.saturating_add(study)
                }
                Archive => study = u64::from(n) * 2,
                Druids => {
                    s.health += n / 2;
                    s.culture += n
                }
                LifeTree => {
                    s.health += n;
                    w.heritage.morale = w.heritage.morale.max(n)
                }
                _ => unreachable!(),
            }
            s.health = s.health.min(100);
            s.culture = s.culture.min(100);
            s.safety = s.safety.min(100);
            s.prosperity = s.prosperity.min(100);
            s.research = s.research.saturating_add(study);
        }
    }
    // A family can use only an accessible, staffed local institution.
    pub(super) fn local_service(&self, net: Id, roots: u8, k: Kind, style: u8) -> u32 {
        self.world
            .services
            .sites
            .iter()
            .filter(|(id, s)| {
                let p = self.world.civics.get(**id);
                s.kind == k
                    && p.style == style
                    && p.permits(roots)
                    && s.served > 0
                    && s.road.is_some_and(|r| self.network[r as usize] == net)
            })
            .map(|(_, s)| s.bonus)
            .max()
            .unwrap_or_default()
    }
    pub(super) fn school_or_clinic(&self, k: Use) -> BTreeMap<Id, Vec<(CivicPlan, u32)>> {
        let mut result = BTreeMap::<Id, Vec<(CivicPlan, u32)>>::new();
        for (&id, p) in &self.world.plots {
            if self.world.lots[&id].kind != k {
                continue;
            }
            let staff = self.basic_staff(id, k);
            let bonus = self.basic_rate(id, k, &staff);
            if bonus > 0 {
                result
                    .entry(self.network[p.front as usize])
                    .or_default()
                    .push((self.world.civics.get(id), bonus))
            }
        }
        result
    }
    // Injury burdens use hundredths of a recovery day. Live shifts only.
    pub(super) fn injury_review(
        &mut self,
        day: u64,
        clinics: &BTreeMap<Id, Vec<(CivicPlan, u32)>>,
    ) {
        if self.world.heritage.injury_day >= day {
            return;
        }
        self.world.heritage.injury_day = day;
        let mut injuries = std::mem::take(&mut self.world.heritage.injuries);
        let residents = &self.world.economy.residents;
        for (&id, r) in residents {
            if r.job
                .is_some_and(|j| self.world.lots.get(&j).is_some_and(|l| l.kind == Industry))
                && !r.blocked
                && (day % 90 + id % 90).is_multiple_of(90)
            {
                injuries.entry(r.home).or_insert(600);
            }
        }
        let homes = self.roots_by_home();
        let extra = self.trauma_rates();
        let mut visits = self.public_places(Clinic);
        // One daily treatment slot per ten covered residents. Rotate equal
        // priority households rather than always serving low plot IDs first.
        let mut cases = injuries.into_iter().collect::<Vec<_>>();
        cases.sort_by_key(|&(id, burden)| {
            (
                std::cmp::Reverse(burden),
                (u64::from(id) + day * 7919) % u64::from(SIZE),
            )
        });
        self.world.heritage.waiting = 0;
        self.world.heritage.treated = 0;
        for (home, burden) in cases {
            let Some(&roots) = homes.get(&home) else {
                continue;
            };
            let rate = self
                .district(home)
                .and_then(|net| clinics.get(&net))
                .into_iter()
                .flatten()
                .filter(|(p, _)| p.permits(roots) && matches!(p.style, 2 | 3))
                .chain(
                    self.district(home)
                        .and_then(|net| extra.get(&net))
                        .into_iter()
                        .flatten()
                        .filter(|(p, _)| p.permits(roots)),
                )
                .map(|(_, r)| *r)
                .max()
                .unwrap_or_default();
            let seen = self
                .district(home)
                .and_then(|n| visits.get_mut(&n))
                .is_some_and(|q| q.take(roots, 10) > 0);
            let recovery = if seen {
                self.world.heritage.treated += 1;
                100 + rate
            } else {
                self.world.heritage.waiting += 1;
                80
            };
            let left = burden.saturating_sub(recovery);
            if left > 0 {
                self.world.heritage.injuries.insert(home, left);
            } else {
                self.world.heritage.recovered = self.world.heritage.recovered.saturating_add(1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settlement() -> (City, Id) {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let street = tile(42, 46).unwrap();
        c.edit(street, street + 64, Road);
        c.edit(street + SIDE, street + SIDE + 64, Homes);
        for _ in 0..420 {
            c.step();
        }
        (c, street)
    }
    #[test]
    fn all_signatures_gate_staff_replay_and_cut_off() -> Result<(), String> {
        let (mut town, r) = settlement();
        assert!(town.total.people >= 150, "{}", town.total.people);
        assert!(town.signature_lock(LifeTree).is_some());
        town.world.services.research = 60;
        town.world.services.culture = 15;
        for k in services::SIGNATURES {
            let mut c = town.clone();
            let site = r + 3 - 3 * SIDE;
            c.place_service_with(
                site,
                k,
                CivicPlan {
                    style: 4,
                    access: 0,
                },
            )?;
            assert_eq!(
                c.civic_plan(site + SIDE).unwrap().style,
                k.signature().unwrap()
            );
            for _ in 0..12 {
                c.step();
            }
            let s = &c.world.services.sites[&site];
            assert_eq!(s.staff, 4, "{k:?}");
            assert!((20..=35).contains(&s.bonus));
            assert!(c.bonus_lines(site + 1)[0].contains(&format!("+{}%", s.bonus)));
            c.signature_day();
            assert!(c.valid_finance() && c.valid_strata());
            let data = c.encode()?;
            let mut other = town.clone();
            other.restore(&data)?;
            assert_eq!(c.world, other.world);
            let road = c.service_road(site).unwrap();
            c.edit(road, road, Erase);
            assert_eq!(c.world.services.sites[&site].bonus, 0);
            assert_eq!(c.signature_units(site), 0);
            c.edit(road, road, Road);
            c.step();
            assert!(c.signature_units(site) > 0);
        }
        Ok(())
    }
    #[test]
    fn staffed_hospital_shares_places_only_on_connected_roads() -> Result<(), String> {
        let (mut c, road) = settlement();
        let site = road + 3 - 3 * SIDE;
        c.place_service_with(
            site,
            services::Kind::Hospital,
            CivicPlan {
                style: 1,
                access: 0,
            },
        )?;
        for _ in 0..12 {
            c.step();
        }
        let front = c.service_road(site).unwrap();
        let network = c.network[front as usize];
        let available = c.hospital_places(Some(network));
        assert!(available >= 60);
        assert!(c.public_places(Clinic)[&network].accepts(1));
        assert_eq!(c.hospital_places(Some(SIZE)), 0);
        c.edit(front, front, Erase);
        assert_eq!(c.hospital_places(None), 0);
        c.edit(front, front, Road);
        c.step();
        assert_eq!(c.hospital_places(None), available);
        Ok(())
    }
    #[test]
    fn clinic_wings_charge_once_restore_and_change_live_care() -> Result<(), String> {
        use services::Wing;
        let (mut c, road) = settlement();
        let site = road + 8 - SIDE;
        assert_eq!(
            c.place_civic(
                site,
                Clinic,
                CivicPlan {
                    style: 3,
                    access: 0
                }
            ),
            4
        );
        for _ in 0..90 {
            c.step();
        }
        let old = c.care_report(Some(site), None).unwrap();
        assert!(old.active);
        let mut ward = c.clone();
        ward.fit_clinic_wing(site, Wing::Ward)?;
        assert_eq!(ward.civic_capacity(site), old.places * 3 / 2);
        assert!(ward.fit_clinic_wing(site, Wing::Trauma).is_err());
        let data = ward.encode()?;
        c.restore(&data)?;
        assert_eq!(c.civic_capacity(site), old.places * 3 / 2);
        c = settlement().0;
        c.place_civic(
            site,
            Clinic,
            CivicPlan {
                style: 3,
                access: 0,
            },
        );
        for _ in 0..90 {
            c.step();
        }
        let cash = c.world.finance.cash;
        c.fit_clinic_wing(site, Wing::Trauma)?;
        assert_eq!(c.world.finance.cash, cash - Wing::Trauma.cost());
        let report = c.care_report(Some(site), None).unwrap();
        assert_eq!(report.speed, old.speed + 20);
        let home = c.world.economy.residents.values().next().unwrap().home;
        c.world.heritage.injuries.insert(home, 600);
        c.injury_review(c.day() + 1, &c.school_or_clinic(Clinic));
        assert_eq!(c.world.heritage.injuries[&home], 500 - report.speed);
        Ok(())
    }

    #[test]
    fn clinic_majority_landscape_and_cap() {
        let (mut c, road) = settlement();
        let clinic = road + 8 - SIDE;
        assert_eq!(
            c.place_civic(
                clinic,
                Clinic,
                CivicPlan {
                    style: 3,
                    access: 0,
                },
            ),
            4
        );
        for _ in 0..90 {
            c.step();
        }
        let workers = c.basic_staff(clinic, Clinic);
        assert!(!workers.is_empty());
        for i in &workers {
            c.world.economy.residents.get_mut(i).unwrap().ancestry = 4;
        }
        c.world.strata.trees.insert(clinic - 1);
        assert_eq!(c.basic_rate(clinic, Clinic, &workers), 35);
        assert_eq!(c.bonus_lines(clinic)[0], "Healing  +35%");
        assert!(c
            .bonus_lines(clinic)
            .iter()
            .any(|line| line.contains("135 units per day")));
        assert!(c
            .clinic_preview(
                CivicPlan {
                    style: 3,
                    access: 0
                },
                Some(clinic)
            )
            .iter()
            .any(|l| l.contains("130 units per day")));
        assert_eq!(c.basic_rate(clinic, Clinic, &[]), 0);
    }
}
