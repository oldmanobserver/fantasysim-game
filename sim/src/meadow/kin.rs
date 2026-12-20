//! Stewardship of a live household account is distinct from archived regional titles.
use super::*;
#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Family {
    head: u64,
    pub(super) last_birth: Option<u64>,
    since: u64,
    partner: Option<(u64, u64)>,
    pub(super) parents: BTreeMap<u64, [u64; 2]>,
    inheritance: Option<(u64, u64, i64)>,
}
impl Family {
    pub(super) fn can_move(&self, members: &[(u64, u32)], max: u64) -> bool {
        let present = |id| members.iter().any(|&(i, a)| i == id && a >= 18 * YEAR);
        present(self.head)
            && self.partner.is_none_or(|(i, _)| present(i))
            && self
                .parents
                .iter()
                .all(|(&c, &[a, b])| c <= max && a < c && b < c)
    }
    pub(super) fn relocate(&mut self, map: &BTreeMap<u64, u64>) {
        let new_id = |i| map.get(&i).copied().unwrap_or(i);
        self.head = new_id(self.head);
        if let Some((i, _)) = &mut self.partner {
            *i = new_id(*i);
        }
        self.parents = std::mem::take(&mut self.parents)
            .into_iter()
            .filter(|(i, _)| map.contains_key(i))
            .map(|(i, [a, b])| (new_id(i), [new_id(a), new_id(b)]))
            .collect();
    }

    fn kin(&self, a: u64, b: u64) -> bool {
        let pa = self.parents.get(&a);
        let pb = self.parents.get(&b);
        pa.is_some_and(|p| p.contains(&b))
            || pb.is_some_and(|p| p.contains(&a))
            || pa
                .zip(pb)
                .is_some_and(|(x, y)| x.iter().any(|i| y.contains(i)))
    }
}
impl City {
    pub(super) fn family_review(
        &mut self,
        home: Id,
        members: &[u64],
        day: u64,
    ) -> Option<[u64; 2]> {
        let w = &mut self.world;
        let p = &mut w.society.population;
        let f = p.families.entry(home).or_default();
        let adult = |i: &&u64| p.ages[i] >= 18 * YEAR;
        if !members.contains(&f.head) {
            let old = f.head;
            // Adult children first, then spouse, then other adult residents.
            f.head = *members
                .iter()
                .filter(adult)
                .min_by_key(|i| {
                    let child = f.parents.get(i).is_some_and(|pair| pair.contains(&old));
                    (!child, f.partner.is_none_or(|(s, _)| s != **i), **i)
                })
                .unwrap();
            f.since = day;
            f.partner = None;
            if old != 0 {
                let cash = w.finance.households.get(&home).map_or(0, |a| a.cash);
                f.inheritance = Some((old, day, cash));
                p.successions += 1;
                w.lineage.succeed(w.archive.through, home, old, f.head);
            }
        }
        if f.partner.is_some_and(|(s, _)| !members.contains(&s)) {
            f.partner = None;
            f.since = day;
        }
        if f.partner.is_none() && day >= f.since + 7 {
            if let Some(&spouse) = members
                .iter()
                .filter(adult)
                .find(|&&i| i != f.head && !f.kin(f.head, i))
            {
                f.partner = Some((spouse, day));
                p.weddings += 1;
            }
        }
        let spouse = f.partner?.0;
        (p.ages[&f.head].min(p.ages[&spouse]) < 46 * YEAR).then_some([f.head, spouse])
    }
    pub(in crate::meadow) fn valid_families(&self) -> bool {
        let w = &self.world;
        let p = &w.society.population;
        let now = (w.ticks + 240) / 720;
        p.families.iter().all(|(&h, f)| {
            let live = |id| {
                w.economy.residents.get(&id).is_some_and(|r| r.home == h) && self.working_age(id)
            };
            let known = |id| id > 0 && id <= w.economy.next_id;
            f.last_birth.is_none_or(|d| d <= now)
                && f.since <= now
                && live(f.head)
                && f.partner
                    .is_none_or(|(i, d)| i != f.head && live(i) && d <= now && !f.kin(f.head, i))
                && f.parents.iter().all(|(&i, &[a, b])| {
                    known(i) && known(a) && known(b) && a != b && a < i && b < i
                })
                && f.inheritance
                    .is_none_or(|(i, d, n)| known(i) && d <= now && n >= 0)
        })
    }
    pub fn family_lines(&self, selected: Option<Id>) -> Vec<String> {
        let p = &self.world.society.population;
        let mut lines = vec![
            format!("Marriages {}   Transfers {}", p.weddings, p.successions),
            "Shared home and savings".into(),
        ];
        let Some((&h, f)) = selected
            .and_then(|h| p.families.get_key_value(&self.root(h)))
            .or_else(|| p.families.iter().next())
        else {
            lines.push("Awaiting live midnight".into());
            return lines;
        };
        lines.push(format!("Home {h}   Head {}", f.head));
        lines.push(f.partner.map_or("No current spouse".into(), |(i, d)| {
            format!("Spouse {i}   Live day {d}")
        }));
        if let Some((i, d, n)) = f.inheritance {
            lines.push(format!("Succeeded {i} on live day {d}"));
            lines.push(format!("Inherited account {n} cr"));
        }
        for (id, [a, b]) in f.parents.iter().rev().take(7) {
            lines.push(format!("Child {id}   Parents {a}, {b}"));
        }
        lines.push("Adult child inherits first".into());
        lines
    }
}
#[test]
fn child_inherits_shared_savings() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let home = tile(46, 8).unwrap();
    for (k, x, z, u, v) in [
        (Road, 39, 7, 52, 7),
        (Homes, 46, 8, 46, 10),
        (Farms, 39, 3, 42, 6),
        (Commerce, 43, 5, 44, 6),
    ] {
        c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
    }
    let due = (32..32 + u64::from(YEAR))
        .find(|d| (d + u64::from(home) * 17).is_multiple_of(u64::from(YEAR)))
        .unwrap();
    while c.day() <= due {
        c.step();
    }
    let p = &mut c.world.society.population;
    let f = &p.families[&home];
    let child = *f.parents.keys().next().unwrap();
    assert_eq!(f.parents[&child], [1, 2]);
    p.ages.insert(child, 18 * YEAR - 1);
    p.ages.insert(1, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    let f = &c.world.society.population.families[&home];
    assert_eq!(f.head, child);
    assert_eq!(c.world.lineage.owner(home), Some(child));
    assert_eq!(
        f.inheritance.unwrap().2,
        c.world.finance.households[&home].cash
    );
    assert!(!c.world.finance.unlimited);
    c.restore(&c.encode().unwrap()).unwrap();
}
