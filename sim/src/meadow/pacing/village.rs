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
