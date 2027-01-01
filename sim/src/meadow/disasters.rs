//! Physical losses retain the footprint so rebuilding respects existing plans.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recovery {
    pub sites: BTreeMap<Id, u8>,
    pub finished: u64,
    pub spent: u64,
    // Donor, funded road, and the number of prepaid crew days still to work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_grant: Option<(u16, Id, u8)>,
    work: u64,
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
        r.road_grant.is_none_or(|(source, id, left)| {
            source < 6400
                && id < PLANE
                && left <= 7
                && (left == 0
                    || (r.sites.get(&id) == Some(&left)
                        && self.world.lots.get(&id).is_some_and(|l| l.kind.road())))
        }) && r.spent.is_multiple_of(4)
            && r.work <= self.day()
            && r.spent / 4 <= r.work
            && r.finished <= r.work / 7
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
    pub fn disaster_work(&self, id: Id) -> Option<u8> {
        if id >= SIZE {
            return None;
        }
        self.world
            .crises
            .recovery
            .sites
            .get(&self.root(id))
            .copied()
    }
    pub(super) fn repair_line(&self) -> String {
        let sites = &self.world.crises.recovery.sites;
        if sites.is_empty() {
            return "No damaged sites".into();
        }
        if let Some((town, _, n)) = self.world.crises.recovery.road_grant.filter(|x| x.2 > 0) {
            return format!("Road crew / {n} days paid by #{}", town + 1);
        }
        let days: u32 = sites.values().map(|&n| u32::from(n)).sum();
        let f = &self.world.finance;
        if f.unlimited {
            format!("{} sites / {} days", sites.len(), days)
        } else if f.cash < 4 || f.arrears > 0 {
            format!("Repairs stalled / {} crowns due", days * 4)
        } else {
            format!(
                "{} sites / {} days / {} crowns",
                sites.len(),
                days,
                days * 4
            )
        }
    }
    pub(super) fn repair_day(&mut self) {
        let w = &mut self.world;
        let r = &mut w.crises.recovery;
        let paid = r.road_grant.filter(|x| x.2 > 0).map(|x| x.1);
        let Some((&id, left)) = r
            .sites
            .iter_mut()
            .min_by_key(|(id, _)| (paid != Some(**id), duration(w.lots[id].kind)))
        else {
            return;
        };
        if paid == Some(id) {
            r.road_grant.as_mut().unwrap().2 -= 1;
            r.spent += 4;
        } else if !w.finance.unlimited {
            if w.finance.arrears > 0 || w.finance.cash < 4 {
                return;
            }
            w.finance.cash -= 4;
            w.finance.outside += 4;
            r.spent += 4;
        }
        r.work += 1;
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
    fn exposed_plot(&self, id: Id) -> bool {
        self.world.lots.get(&id).is_some_and(|l| {
            l.built() && self.can_erase(id) && matches!(l.kind, Homes | Farms | Commerce | Industry)
        })
    }
    pub(super) fn lightning(&mut self, origin: Id, previous: Option<Id>) -> Option<Id> {
        let source = previous.unwrap_or(origin);
        let net = self.district(origin)?;
        // Follow contiguous parcels only. Streets and empty lots break the chain.
        let id = if previous.is_some() {
            self.property(source)
                .into_iter()
                .flat_map(adjacent)
                .map(|i| self.root(i))
                .filter(|&id| self.exposed_plot(id))
                .min()?
        } else {
            self.world
                .plots
                .keys()
                .copied()
                .filter(|&id| id < PLANE && self.exposed_plot(id) && self.district(id) == Some(net))
                .min_by_key(|&id| distance(id, source))?
        };
        self.wreck(id);
        self.rebuild();
        Some(id)
    }
    pub(super) fn quake(&mut self, origin: Id, severe: bool, protected: bool) {
        // A surface epicentre can also collapse occupied mine-level plots.
        for layer in [1, 0] {
            let limit = if layer == 0 && protected {
                0
            } else if severe {
                2
            } else {
                1
            };
            let mut candidates: Vec<_> = self
                .world
                .plots
                .keys()
                .copied()
                .filter(|&id| {
                    floor(id) == layer && self.exposed_plot(id) && distance(id, origin) <= 18
                })
                .collect();
            candidates.sort_by_key(|&id| distance(id, origin));
            for id in candidates.into_iter().take(limit) {
                self.wreck(id);
            }
        }
        self.rebuild();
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
                        && self.can_erase(id)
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

#[test]
fn disaster_lightning_and_quake() -> Result<(), String> {
    use crises::Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..4 * 720 {
        c.step();
    }
    for action in [Next, Next, Next, Trigger] {
        c.crisis_action(action)?;
    }
    let mut contained = c.clone();
    contained.crisis_action(Dispatch)?;
    for _ in 0..720 {
        c.step();
        contained.step();
    }
    assert!(contained.world.crises.recovery.sites.is_empty());
    assert_eq!(c.world.crises.recovery.sites.len(), 1);
    c.restore(&c.encode()?)?;
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.crises.recovery.sites.len(), 2);
    c.crisis_action(Next)?;
    c.crisis_action(Trigger)?;
    for _ in 0..720 {
        c.step();
    }
    assert!(c.world.crises.recovery.sites.len() >= 3);
    c.restore(&c.encode()?)?;
    Ok(())
}

#[test]
fn disaster_mine_collapse() -> Result<(), String> {
    use strata::Build::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = 300;
    c.edit(a, a + 8, Road);
    c.edit(a + SIDE, a + SIDE * 2 + 8, Homes);
    let landing = a + PLANE;
    c.build_layer(landing, landing, Stairs)?;
    let mine = landing - SIDE;
    c.build_layer(mine, mine, Dig)?;
    assert_eq!(c.edit(mine, mine, Industry), 1);
    for _ in 0..720 * 4 {
        c.step();
    }
    assert!(c.world.lots[&mine].built());
    c.quake(a, false, true);
    assert_eq!(c.world.crises.recovery.sites.get(&mine), Some(&30));
    assert_eq!(c.world.crises.recovery.sites.len(), 1);
    c.restore(&c.encode()?)?;
    Ok(())
}
