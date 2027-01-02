//! Describe activity observed in the settlement. These labels grant no permissions.
use super::super::*;
fn stage(homes: u32, shops: u32, public: usize, linked: bool) -> &'static str {
    match (homes, shops, public, linked) {
        (0, _, _, _) => "Camp",
        (_, 2.., 3.., true) => "Regional center",
        (_, 1.., 2.., _) => "Town",
        (_, 1.., _, _) | (_, _, 1.., _) => "Village",
        _ => "Hamlet",
    }
}
impl City {
    pub fn village_report(&self) -> Vec<String> {
        let h = self.total.households;
        let shops = self.total.staffed[1];
        let institutions = self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.served > 0)
            .count()
            + (self.total.staffed[3] + self.total.staffed[4]) as usize;
        let linked = (0..3).any(|i| self.export_interest(i));
        let name = stage(h, shops, institutions, linked);
        let mut lines = vec![
            format!("{name} / {h} households / {shops} staffed shops"),
            format!(
                "{institutions} active institutions / {} connected districts / {}",
                self.districts.len(),
                if linked {
                    "recent export"
                } else {
                    "local trade"
                }
            ),
        ];
        if let Some(round) = &self.world.village_round {
            lines.extend(
                round
                    .work
                    .iter()
                    .map(|(who, (role, target))| format!("#{who} / {role:?} / #{target} / 1h")),
            );
        }
        lines
    }
}
#[test]
fn phase405_activity_defines_profile() {
    assert_ne!(stage(10, 0, 0, false), stage(10, 1, 0, false));
    assert_eq!(stage(10, 2, 3, true), "Regional center");
    assert_eq!(stage(0, 0, 0, false), "Camp");
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Kind {
    Council,
    Supper,
    Watch,
    Visit,
    Lesson,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Round {
    tick: u64,
    work: BTreeMap<u64, (Kind, u64)>,
}
impl Round {
    fn claim(&mut self, who: u64, kind: Kind, target: u64) -> bool {
        if let std::collections::btree_map::Entry::Vacant(slot) = self.work.entry(who) {
            slot.insert((kind, target));
            true
        } else {
            false
        }
    }
    fn busy(&self, who: u64, now: u64) -> bool {
        now.saturating_sub(self.tick) < 30 && self.work.contains_key(&who)
    }
}
impl City {
    pub(in crate::meadow) fn valid_round(&self) -> bool {
        self.world.village_round.as_ref().is_none_or(|r| {
            self.world.settlement_source.is_some()
                && r.tick <= self.world.ticks
                && r.tick % 720 == 30
                && self.world.ticks - r.tick < 720
                && r.work
                    .keys()
                    .all(|&id| id > 0 && id <= self.world.economy.next_id)
        })
    }
    pub(in crate::meadow) fn helping_neighbor(&self, who: u64) -> bool {
        self.world
            .village_round
            .as_ref()
            .is_some_and(|r| r.busy(who, self.world.ticks))
    }
    pub(in crate::meadow) fn family_lessons(&self) -> std::collections::BTreeSet<u64> {
        self.world
            .village_round
            .iter()
            .flat_map(|round| round.work.values())
            .filter_map(|&(k, id)| matches!(k, Kind::Lesson).then_some(id))
            .collect()
    }
    pub(in crate::meadow) fn household_round(&mut self) {
        let mut round = Round {
            tick: self.world.ticks,
            ..Default::default()
        };
        let mut hands = BTreeMap::<Id, Vec<u64>>::new();
        let mut pupils = BTreeMap::<Id, Vec<u64>>::new();
        let seats = self.learning_places();
        let excluded = self
            .world
            .services
            .sites
            .values()
            .flat_map(|s| s.workers.iter().copied())
            .chain(self.estate_workers())
            .collect::<std::collections::BTreeSet<_>>();
        for (&who, r) in &self.world.economy.residents {
            if r.blocked
                || r.at != r.next
                || self.door(r.home) != Some(r.at)
                || r.shopping
                || r.leisure
                || r.basket != 0
                || self.riding(who)
                || self.on_duty(who)
                || excluded.contains(&who)
            {
                continue;
            }
            if self.can_work(who, r.ancestry) {
                hands.entry(r.home).or_default().push(who);
            } else if self.requires_school(who, r.ancestry)
                && !self
                    .district(r.home)
                    .is_some_and(|net| seats.contains_key(&net))
            {
                pupils.entry(r.home).or_default().push(who);
            }
        }
        let mut patients = Vec::new();
        for (&who, &until) in &self.world.wilds.militia.wounded {
            let Some(patient) = self.world.economy.residents.get(&who) else {
                continue;
            };
            if until <= round.tick
                || self.door(patient.home) != Some(patient.at)
                || self.riding(who)
            {
                continue;
            }
            let home = patient.home;
            let Some(donor) = hands
                .iter()
                .filter(|(_, adults)| !adults.is_empty())
                .filter(|&(&site, _)| self.within_visit(site, home))
                .map(|(&site, _)| site)
                .min_by_key(|&site| site != home)
            else {
                continue;
            };
            let worker = hands.get_mut(&donor).unwrap().pop().unwrap();
            if round.claim(worker, Kind::Visit, who) {
                let clinic = self
                    .district(home)
                    .and_then(|d| self.districts.get(&d))
                    .is_some_and(|d| d.staffed[3] > 0);
                patients.push((who, convalescence(until, round.tick, clinic)));
            }
        }
        self.world.wilds.militia.wounded.extend(patients);
        for (home, kids) in pupils {
            let Some(adults) = hands.get_mut(&home) else {
                continue;
            };
            for kid in kids {
                if let Some(teacher) = adults.pop() {
                    round.claim(teacher, Kind::Lesson, kid);
                }
            }
        }
        if self.threats_enabled() || self.world.defense.active {
            let mut seen = std::collections::BTreeSet::new();
            for (&home, adults) in &mut hands {
                let Some(net) = self.district(home) else {
                    continue;
                };
                if adults.is_empty() || !seen.insert(net) {
                    continue;
                }
                let index = (self.day() as usize) % adults.len();
                let watcher = adults.swap_remove(index);
                round.claim(watcher, Kind::Watch, u64::from(home));
            }
        }
        let mut portions = BTreeMap::<Id, u32>::new();
        for r in self.world.economy.residents.values() {
            *portions.entry(r.home).or_default() += 1;
        }
        let mut donors = BTreeMap::<Id, Vec<Id>>::new();
        for (&home, &heads) in &portions {
            if hands.get(&home).is_some_and(|adults| !adults.is_empty())
                && self
                    .world
                    .economy
                    .stock
                    .get(&home)
                    .copied()
                    .unwrap_or_default()
                    > 2 * heads
            {
                if let Some(net) = self.district(home) {
                    donors.entry(net).or_default().push(home);
                }
            }
        }
        for &home in portions.keys() {
            if self.world.economy.stock.get(&home) != Some(&0) {
                continue;
            }
            let Some(group) = self.district(home).and_then(|net| donors.get_mut(&net)) else {
                continue;
            };
            let Some(index) = group
                .iter()
                .position(|&giver| self.within_visit(giver, home))
            else {
                continue;
            };
            let donor = group.swap_remove(index);
            if let Some(worker) = hands.get_mut(&donor).and_then(Vec::pop) {
                if share_supper(&mut self.world.economy.stock, donor, home, portions[&donor]) {
                    round.claim(worker, Kind::Supper, u64::from(home));
                }
            }
        }
        if self.day().is_multiple_of(7) && self.staffed_count(services::Kind::TownHall) == 0 {
            let mut first = BTreeMap::new();
            let mut met = std::collections::BTreeSet::new();
            for (&home, adults) in &hands {
                let Some(&adult) = adults.last() else {
                    continue;
                };
                let Some(net) = self.district(home) else {
                    continue;
                };
                if met.contains(&net) {
                    continue;
                }
                let (host, chair) = *first.entry(net).or_insert((home, adult));
                if host != home && self.within_visit(home, host) {
                    round.claim(chair, Kind::Council, adult);
                    round.claim(adult, Kind::Council, chair);
                    met.insert(net);
                }
            }
        }
        self.world.village_round = Some(round);
    }
}
#[test]
fn phase406_one_teacher_one_hour() {
    let mut r = Round::default();
    assert!(r.claim(1, Kind::Lesson, 2));
    assert!(!r.claim(1, Kind::Lesson, 3));
    assert!(r.busy(1, 29));
    assert!(!r.busy(1, 30));
}

fn convalescence(end: u64, now: u64, clinic: bool) -> u64 {
    end.saturating_sub(if clinic { 90 } else { 30 })
        .max(now + 1)
        .min(end)
}
impl City {
    fn within_visit(&self, from: Id, to: Id) -> bool {
        if from == to {
            return true;
        }
        let (Some(mut at), Some(dest)) = (self.door(from), self.door(to)) else {
            return false;
        };
        if self.district(from) != self.district(to) {
            return false;
        }
        for _ in 0..=5 {
            if at == dest {
                return true;
            }
            let Some(step) = self.route_step(at, dest, false) else {
                return false;
            };
            at = step;
        }
        false
    }
}
#[test]
fn phase407_care_takes_an_hour() {
    let mut r = Round::default();
    assert!(r.claim(1, Kind::Visit, 3));
    assert!(!r.claim(1, Kind::Lesson, 2));
    assert_eq!(convalescence(100, 20, false), 70);
    assert_eq!(convalescence(100, 20, true), 21);
}

#[test]
fn phase408_unconnected_brigade_has_no_water() {
    let c = City::new(46, [1; 5]);
    assert!(!c.brigade_water(200));
    let mut round = Round::default();
    assert!(round.claim(1, Kind::Watch, 5));
    assert!(!round.claim(1, Kind::Visit, 2));
}

fn share_supper(stock: &mut BTreeMap<Id, u32>, giver: Id, recipient: Id, heads: u32) -> bool {
    if stock.get(&recipient) != Some(&0)
        || stock
            .get(&giver)
            .is_none_or(|&food| food <= heads.saturating_mul(2))
    {
        return false;
    }
    *stock.get_mut(&giver).unwrap() -= 1;
    *stock.get_mut(&recipient).unwrap() = 1;
    true
}
#[test]
fn phase409_a_shared_meal_has_a_source() {
    let mut stock = BTreeMap::from([(1, 6), (2, 0), (3, 0)]);
    assert!(!share_supper(&mut stock, 1, 2, 3));
    assert!(share_supper(&mut stock, 1, 2, 2));
    assert!(!share_supper(&mut stock, 3, 2, 1));
    assert_eq!(stock[&2], 1);
    assert_eq!(stock.values().sum::<u32>(), 6);
}

#[test]
fn phase412_named_households_and_service_costs() {
    for seed in [3, 46] {
        for homes in [2u16, 20, 200] {
            let mut c = City::new(seed, [36, 12, 16, 30, 24]);
            c.begin_frontier(0).unwrap();
            // Controlled roster, independent of immigration, paint and construction timing.
            for n in 0..homes {
                let front = SIDE * (1 + 3 * (n / 100)) + n % 100;
                let home = front + SIDE;
                std::sync::Arc::make_mut(&mut c.network)[front as usize] = front - n % 100;
                c.world.lots.insert(
                    home,
                    Lot {
                        kind: Homes,
                        progress: 6,
                    },
                );
                c.world.plots.insert(
                    home,
                    Plot {
                        front,
                        width: 1,
                        depth: 1,
                        reverse: false,
                    },
                );
                c.settle(home, 50 * lives::YEAR);
                c.settle(home, 50 * lives::YEAR);
                c.settle(home, 8 * lives::YEAR);
                c.world
                    .economy
                    .stock
                    .insert(home, if n % 2 == 0 { 8 } else { 0 });
            }
            c.total.households = u32::from(homes);
            c.total.people = 3 * u32::from(homes);
            c.world.ticks = 30;
            c.household_round();
            let r = c.world.village_round.as_ref().unwrap();
            let lessons = r.work.values().filter(|(k, _)| *k == Kind::Lesson).count();
            assert_eq!(lessons, usize::from(homes));
            assert_eq!(
                c.world.economy.stock.values().sum::<u32>(),
                u32::from(homes) * 4
            );
            assert!(c.valid_round());
            assert!(r
                .work
                .keys()
                .all(|id| c.world.economy.residents.contains_key(id)));
            println!(
                "{} residents / {} provider hours / {:?}",
                c.total.people,
                r.work.len(),
                c.village_report().iter().take(6).collect::<Vec<_>>()
            );
        }
    }
}
#[test]
fn phase412_camp_has_no_institution_mandate() {
    let mut c = City::new_game(3, [8; 5]);
    c.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Wilderness, &mut c, 6000, 1).unwrap());
    c.start_frontier().unwrap();
    assert_eq!(c.register().camping.len(), 6);
    assert!(c
        .city_needs()
        .iter()
        .filter(|row| matches!(row.action, needs::Plan::Service(_)))
        .all(|row| row.priority == needs::Priority::Optional));
}
