//! Physical losses retain the footprint so rebuilding respects existing plans.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recovery {
    pub sites: BTreeMap<Id, u8>,
    pub finished: u64,
    pub spent: u64,
}
fn duration(kind: Use) -> u8 {
    match kind {
        Road | Stone => 7,
        Homes => 21,
        _ => 30,
    }
}

impl City {
    pub(super) fn valid_recovery(&self) -> bool {
        let r = &self.world.crises.recovery;
        r.spent.is_multiple_of(4)
            && r.spent <= self.day().saturating_mul(4)
            && r.finished <= r.spent / 28
            && r.sites.iter().all(|(&id, &left)| {
                self.world.lots.get(&id).is_some_and(|l| {
                    left > 0
                        && left <= duration(l.kind)
                        && (l.kind.road()
                            || (!l.kind.special()
                                && l.progress == 1
                                && self.world.plots.contains_key(&id)))
                })
            })
    }
    pub(super) fn repair_line(&self) -> String {
        let sites = &self.world.crises.recovery.sites;
        if sites.is_empty() {
            return "No damaged sites".into();
        }
        let days: u32 = sites.values().map(|&n| u32::from(n)).sum();
        format!("{} sites / {} days / {} cr", sites.len(), days, days * 4)
    }
    pub(super) fn repair_day(&mut self) {
        let w = &mut self.world;
        let r = &mut w.crises.recovery;
        let Some((&id, left)) = r
            .sites
            .iter_mut()
            .min_by_key(|(id, _)| duration(w.lots[id].kind))
        else {
            return;
        };
        if !w.finance.unlimited {
            if w.finance.arrears > 0 || w.finance.cash < 4 {
                return;
            }
            w.finance.cash -= 4;
            w.finance.outside += 4;
        }
        r.spent += 4;
        *left -= 1;
        if *left == 0 {
            r.sites.remove(&id);
            r.finished += 1;
            if w.lots[&id].kind.road() {
                self.rebuild()
            }
        }
    }
    fn wreck(&mut self, id: Id) {
        let w = &mut self.world;
        let l = w.lots.get_mut(&id).unwrap();
        w.crises.recovery.sites.insert(id, duration(l.kind));
        if !l.kind.road() {
            l.progress = 1;
            w.finance.leases.remove(&id);
            if let Some(m) = &mut w.finance.housing {
                m.demolish(id);
            }
        }
    }
    pub(super) fn flood_damage(&mut self, origin: Id) {
        let Some(net) = self.district(origin) else {
            return;
        };
        for kind in [Road, Homes, Farms] {
            let target = self
                .world
                .lots
                .iter()
                .filter(|&(&id, l)| {
                    id < PLANE
                        && l.built()
                        && l.kind == kind
                        && !self.world.crises.recovery.sites.contains_key(&id)
                        && if kind == Road {
                            self.network[id as usize] == net && !self.street_protected(id)
                        } else {
                            self.district(id) == Some(net)
                        }
                })
                .min_by_key(|&(&id, _)| distance(origin, id))
                .map(|(&id, _)| id);
            if let Some(id) = target {
                self.wreck(id);
            }
        }
        self.rebuild();
    }
}
fn distance(a: Id, b: Id) -> Id {
    (a % SIDE).abs_diff(b % SIDE) + (a % PLANE / SIDE).abs_diff(b % PLANE / SIDE)
}

#[test]
fn disaster_flood_rebuild() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..4 * 720 {
        c.step();
    }
    use crises::Action::*;
    for action in [Next, Severity, Trigger] {
        c.crisis_action(action)?;
    }
    for _ in 0..720 {
        c.step();
    }
    let sites = c.world.crises.recovery.sites.clone();
    assert!(sites.keys().any(|&id| c.world.lots[&id].kind == Homes));
    assert!(sites
        .keys()
        .any(|&id| c.world.lots[&id].kind == Road && !c.cart_open(id)));
    assert!(c.world.society.awaiting());
    c.restore(&c.encode()?)?;
    for _ in 0..65 * 720 {
        c.step();
    }
    assert!(c.world.crises.recovery.sites.is_empty());
    assert_eq!(c.world.crises.recovery.finished, sites.len() as u64);
    assert!(sites.keys().all(|id| c.world.lots[id].built()));
    c.restore(&c.encode()?)?;
    Ok(())
}
