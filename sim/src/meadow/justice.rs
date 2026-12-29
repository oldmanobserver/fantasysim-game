//! Property theft, district patrols and restitution on live street days.
//! No citizen is labelled a thief. Money outside the accounts represents
//! stolen goods until the watch and a hearing recover them.
use super::*;
use services::Kind::{TownHall, Watch};

const LOSS: i64 = 6;
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Justice {
    days: u64,
    reports: u64,
    resolved: u64,
    closed: u64,
    homes: BTreeMap<Id, File>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    // A new tenant at a reused address must not receive restitution.
    tenant: u64,
    exposure: u32,
    precautions: u16,
    patrol: u32,
    case: Option<Case>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    age: u8,
    evidence: u32,
    hearing: u8,
}
impl City {
    pub(super) fn justice_day(&mut self) {
        self.store_risks();
        // Actual coverage includes staff, available funding, service
        // capacity and stair/road closures, independently by district.
        let mut coverage = BTreeMap::<Id, [u32; 2]>::new();
        for site in self.world.services.sites.values().filter(|s| s.served > 0) {
            let slot = match site.kind {
                Watch => 0,
                TownHall => 1,
                _ => continue,
            };
            if let Some(road) = site.road {
                coverage.entry(self.network[road as usize]).or_default()[slot] += site.served;
            }
        }
        let mut tenants = BTreeMap::new();
        for (&id, r) in &self.world.economy.residents {
            tenants.entry(r.home).or_insert(id);
        }
        let mut j = std::mem::take(&mut self.world.justice);
        j.days += 1;
        j.homes.retain(|home, file| {
            let keep = tenants.get(home) == Some(&file.tenant);
            if !keep && file.case.is_some() {
                j.closed += 1;
            }
            keep
        });
        for (home, tenant) in tenants {
            let (patrol, hall, crowd) = self
                .district(home)
                .and_then(|net| {
                    let pop = self.districts.get(&net)?.people.max(1);
                    let [watch, hall] = coverage.get(&net).copied().unwrap_or_default();
                    Some(((100 * watch / pop).min(100), hall > 0, pop / 50))
                })
                .unwrap_or((0, false, 3));
            let net = self.district(home).unwrap_or(SIZE);
            let guard = self.district_effect(net, Watch, 2);
            let detect = self.district_effect(net, Watch, 3);
            let vault = self.district_effect(net, services::Kind::Bank, 2);
            let f = &mut self.world.finance;
            let Some(account) = f.households.get_mut(&home) else {
                continue;
            };
            let file = j.homes.entry(home).or_insert_with(|| File {
                tenant,
                exposure: (u32::from(home) * 37 + self.world.seed % 50) % 50,
                patrol,
                case: None,
                precautions: 0,
            });
            file.patrol = patrol;
            if let Some(case) = &mut file.case {
                case.age += 1;
                if case.evidence < 150 {
                    case.evidence = (case.evidence + patrol * (100 + detect) / 100).min(249);
                } else {
                    // Council hears cases locally in one day. A travelling
                    // magistrate can also hear a case over three days.
                    case.hearing += if hall { 3 } else { 1 };
                }
                if case.hearing >= 3 {
                    account.cash += LOSS;
                    f.outside -= LOSS;
                    j.resolved += 1;
                    file.case = None;
                } else if case.age >= 14 {
                    j.closed += 1;
                    file.case = None;
                }
                continue;
            }
            // Recently hit households secure their goods. Stagger the
            // protection period to avoid street-wide waves of repeat theft.
            if file.precautions > 0 {
                file.precautions -= 1;
                continue;
            }
            // Traffic raises exposure. Fully staffed patrols reduce it to
            // one point per day. A burglary requires six available crowns.
            let exposure = 1 + (4 + crowd.min(5)) * (100 - patrol) / 100;
            let risk = (100 - guard) * (100 - vault) / 100;
            file.exposure += specialties::distributed(
                u64::from(exposure),
                u64::from(risk),
                j.days + u64::from(home),
            ) as u32;
            if file.exposure >= 100 {
                file.exposure -= 100;
                if account.cash >= LOSS {
                    account.cash -= LOSS;
                    f.outside += LOSS;
                    j.reports += 1;
                    file.precautions = 120 + home % 91;
                    file.case = Some(Case {
                        age: 0,
                        evidence: 0,
                        hearing: 0,
                    });
                }
            }
        }
        self.world.justice = j;
    }

    pub(super) fn valid_justice(&self) -> bool {
        let j = &self.world.justice;
        let open = j.homes.values().filter(|p| p.case.is_some()).count() as u64;
        j.days <= self.day()
            && j.reports <= j.days.saturating_mul(u64::from(SIZE))
            && j.resolved
                .checked_add(j.closed)
                .and_then(|n| n.checked_add(open))
                == Some(j.reports)
            && j.homes.iter().all(|(&h, p)| {
                h < SIZE
                    && p.tenant > 0
                    && p.tenant <= self.world.economy.next_id
                    && p.patrol <= 100
                    && p.exposure < 100
                    && p.precautions <= 210
                    && p.case.as_ref().is_none_or(|c| {
                        c.age < 14
                            && u64::from(c.age) < j.days
                            && c.evidence < 250
                            && c.hearing < 3
                            && (c.hearing == 0 || c.evidence >= 150)
                    })
            })
    }

    pub fn justice_lines(&self, selected: Option<Id>) -> Vec<String> {
        let j = &self.world.justice;
        let open = j.reports - j.resolved - j.closed;
        let mut lines = vec![
            "Street safety / last live review".into(),
            format!("Thefts {}   Open {}", j.reports, open),
            format!("Repaid {}   Closed unpaid {}", j.resolved, j.closed),
            format!("Returned {} crowns", j.resolved.saturating_mul(LOSS as u64)),
        ];
        let selected = selected
            .filter(|&i| i < SIZE)
            .map(|i| self.root(i))
            .filter(|h| j.homes.contains_key(h));
        if let Some((&id, file)) = selected
            .and_then(|h| j.homes.get_key_value(&h))
            .or_else(|| j.homes.iter().find(|(_, f)| f.case.is_some()))
            .or_else(|| j.homes.iter().max_by_key(|(_, f)| f.exposure))
        {
            lines.push(format!("Home {id}   Patrol {}%", file.patrol));
            match &file.case {
                None if file.precautions > 0 => {
                    lines.push(format!("Precautions   {} days", file.precautions))
                }
                None => lines.push(format!("Theft exposure {} / 100", file.exposure)),
                Some(c) => {
                    lines.push(format!("6 crowns stolen   Day {} / 14", c.age + 1));
                    lines.push(if c.evidence < 150 {
                        format!("Watch evidence {} / 150", c.evidence)
                    } else {
                        format!("Hearing {} / 3", c.hearing)
                    });
                }
            }
        } else {
            lines.push("Awaiting occupied homes".into());
        }
        lines.push("Staff a local Watch house".into());
        lines.push("Town Hall speeds hearings".into());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn next_day(city: &mut City) {
        let day = city.day();
        while city.day() == day {
            city.step();
        }
        assert!(!city.world.finance.unlimited);
        assert!(city.valid_justice() && city.valid_finance());
    }

    #[test]
    fn watch_access_and_hearings_recover_stolen_savings() {
        let mut town = City::new(46, [36, 12, 16, 30, 24]);
        for (kind, x, z, end, last) in [
            (Road, 10, 48, 42, 48),
            (Homes, 11, 49, 22, 51),
            (Farms, 12, 44, 15, 47),
            (Commerce, 17, 46, 18, 47),
        ] {
            assert!(town.edit(tile(x, z).unwrap(), tile(end, last).unwrap(), kind) > 0);
        }
        for _ in 0..24 {
            next_day(&mut town);
            if town.world.justice.reports > 0 {
                break;
            }
        }
        assert!(town.world.justice.reports > 0);
        let mut unguarded = town.clone();
        let watch = tile(32, 47).unwrap() - SIDE;
        let hall = tile(36, 45).unwrap();
        let funds = town.world.finance.cash;
        town.place_service(watch, Watch).unwrap();
        town.place_service(hall, TownHall).unwrap();
        assert_eq!(
            funds - town.world.finance.cash,
            i64::from(Watch.cost() + TownHall.cost())
        );
        let cut = tile(30, 48).unwrap();
        assert!(town.edit(cut, cut, Erase) > 0);
        next_day(&mut town);
        assert_eq!(town.world.justice.resolved, 0);
        assert!(town.world.justice.homes.values().all(|f| f.patrol == 0));
        assert!(town.edit(cut, cut, Road) > 0);
        next_day(&mut town);
        assert!(town.world.justice.homes.values().any(|f| f.patrol == 100));
        let save = town.encode().unwrap();
        let mut copy = City::new(46, [36, 12, 16, 30, 24]);
        copy.restore(&save).unwrap();
        for _ in 0..2 {
            next_day(&mut town);
            next_day(&mut copy);
        }
        assert!(town.world == copy.world);
        assert!(town.world.justice.resolved > 0);
        for _ in 0..14 {
            next_day(&mut unguarded);
        }
        assert!(unguarded.world.justice.closed > 0);
        assert_eq!(unguarded.world.justice.resolved, 0);
        assert!(unguarded.world.justice.reports > town.world.justice.reports);
    }
}
