//! Founder milestones survive moves, sale, demolition and the last living heir.
//! Keep each first achievement, independent of the age of a saved city.
use super::*;
const LABELS: [&str; 12] = [
    "Humble beginnings",
    "First purchase",
    "Family house",
    "Prosperous home",
    "Manor",
    "Mansion",
    "Grand estate",
    "Family compound",
    "Rags to riches",
    "Inherited estate",
    "Ancestral estate lost",
    "Ancestral estate recovered",
];
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    dates: Vec<(u64, Id, u8)>,
}
impl Record {
    fn has(&self, event: u8) -> bool {
        self.dates.iter().any(|v| v.2 == event)
    }
    fn add(&mut self, day: u64, id: Id, event: u8) {
        if !self.has(event) {
            self.dates.push((day, id, event));
        }
    }
    pub(super) fn valid(&self, day: u64) -> bool {
        let mut seen = 0;
        self.dates.len() <= LABELS.len()
            && self.dates.iter().all(|&(d, i, k)| {
                if d > day || i >= SIZE || usize::from(k) >= LABELS.len() || seen & (1 << k) != 0 {
                    return false;
                }
                seen |= 1 << k;
                true
            })
            && self.dates.windows(2).all(|p| p[0].0 <= p[1].0)
    }
}
impl HousingMarket {
    pub(super) fn family_dates(&self, founder: u64) -> impl Iterator<Item = String> + '_ {
        self.chronicles
            .get(&founder)
            .into_iter()
            .flat_map(|r| r.dates.iter().rev())
            .map(|&(d, i, k)| format!("D{d} {} #{i}", LABELS[k as usize]))
    }
    pub(super) fn family_news(&self, day: u64) -> Option<String> {
        let (k, i) = self
            .chronicles
            .values()
            .filter_map(|r| r.dates.last())
            .filter(|&&(d, _, k)| d == day && k >= 8)
            .map(|&(_, i, k)| (k, i))
            .max()?;
        Some(format!(
            "Estate news - Day {day} - {} at home {i}",
            LABELS[k as usize]
        ))
    }
}
impl City {
    pub(super) fn record_houses(&mut self) {
        let day = self.day();
        let f = &self.world.finance;
        let owners: BTreeMap<_, _> = f
            .households
            .keys()
            .filter_map(|&i| Some((i, self.dynasty(i)?.0)))
            .collect();
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        for (&i, &line) in &owners {
            let g = m.grade(i);
            if !m.owns(i) {
                if f.households[&i].cash < 100 && !m.chronicles.contains_key(&line) {
                    m.chronicles.entry(line).or_default().add(day, i, 0);
                }
                continue;
            }
            if g >= 4 {
                m.ancestral.entry(i).or_insert(line);
            }
            let r = m.chronicles.entry(line).or_default();
            r.add(day, i, 1);
            if g >= 2 {
                r.add(day, i, g);
            }
            if g >= 5 && r.has(0) {
                r.add(day, i, 8);
            }
            if g >= 4 && m.deeds.get(&i).is_some_and(|d| d.transfers > 0) {
                r.add(day, i, 9);
            }
        }
        for (&i, &founder) in &m.ancestral {
            let held = m.owns(i) && owners.get(&i) == Some(&founder);
            let event = if held && m.lost.remove(&i) {
                11
            } else if !held && m.lost.insert(i) {
                10
            } else {
                continue;
            };
            m.chronicles.entry(founder).or_default().add(day, i, event);
        }
    }
}
#[test]
fn family_milestones_persist_and_do_not_repeat() {
    let mut r = Record::default();
    for day in 1..5000 {
        for k in 0..12 {
            r.add(day, 124, k);
        }
    }
    assert!(r.valid(5000));
    assert_eq!(r.dates.len(), 12);
    let copy: Record = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
    assert_eq!(r, copy);
    r.dates.push((3, 7, 99));
    assert!(!r.valid(5000));
}
