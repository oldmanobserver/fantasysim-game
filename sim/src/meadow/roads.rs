//! Surface centerlines in centimetres. The street graph retains one junction
//! per crossed parcel, including the intermediate tile of a diagonal.
use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct RoadPlan {
    pub path: Vec<Id>,
    pub centers: BTreeMap<Id, [i8; 2]>,
    pub bill: i64,
    pub blocked: Option<Id>,
    changes: Vec<Id>,
}
impl City {
    pub(super) fn valid_bends(&self) -> bool {
        self.world.bends.iter().all(|(&id, d)| {
            id < PLANE
                && d.iter().all(|v| v.unsigned_abs() <= 65)
                && self.world.lots.get(&id).is_some_and(|l| l.kind.road())
        })
    }
    pub fn road_plan(&self, knots: &[[i32; 2]], kind: Use) -> RoadPlan {
        let mut plan = RoadPlan::default();
        if !kind.road()
            || knots.is_empty()
            || knots.len() > 4096
            || knots
                .iter()
                .flatten()
                .any(|&x| !(0..200 * i32::from(SIDE)).contains(&x))
        {
            plan.blocked = Some(0);
            return plan;
        }
        let mut offsets = BTreeMap::new();
        let mut add = |x: i32, z: i32, px: i32, pz: i32| {
            let id = tile(x, z).unwrap();
            if !offsets.contains_key(&id) {
                plan.path.push(id);
            }
            let dx = (px - 200 * x - 100).clamp(-65, 65);
            let dz = (pz - 200 * z - 100).clamp(-65, 65);
            let value = offsets.entry(id).or_insert((dx, dz));
            if dx * dx + dz * dz < value.0 * value.0 + value.1 * value.1 {
                *value = (dx, dz);
            }
        };
        let mut prev = knots[0];
        for &[ex, ez] in knots {
            let [sx, sz] = prev;
            let (dx, dz) = (ex - sx, ez - sz);
            let count = (dx.abs().max(dz.abs()) / 20 + 1).max(1);
            let (mut x, mut z) = (sx / 200, sz / 200);
            for i in 0..=count {
                let (px, pz) = (sx + dx * i / count, sz + dz * i / count);
                let (u, v) = (px / 200, pz / 200);
                if u != x && v != z {
                    // Consistent tie break in either direction.
                    if u > x {
                        add(u, z, px, pz);
                    } else {
                        add(x, v, px, pz);
                    }
                }
                add(u, v, px, pz);
                x = u;
                z = v;
            }
            prev = [ex, ez];
        }
        for &id in &plan.path {
            let lot = self.world.lots.get(&id);
            if self.root(id) != id
                || !self.can_zone(id, kind)
                || lot.is_some_and(|l| !l.kind.road() && l.progress != 0)
            {
                plan.blocked.get_or_insert(id);
            }
            if lot.is_none_or(|l| l.kind != kind) {
                plan.changes.push(id);
            }
            if lot.is_none_or(|l| !l.kind.road()) && !river_tile(id) {
                let (x, z) = offsets[&id];
                plan.centers.insert(id, [x as i8, z as i8]);
            }
        }
        plan.bill = plan.changes.len() as i64 * finance::cost(kind);
        plan
    }
    pub fn lay_road(&mut self, knots: &[[i32; 2]], kind: Use) -> Result<usize, String> {
        let plan = self.road_plan(knots, kind);
        if let Some(id) = plan.blocked {
            return Err(format!(
                "Road blocked at {}, {}. Draw around the property.",
                id % SIDE,
                id / SIDE
            ));
        }
        if plan.bill > self.world.finance.available() {
            return Err(format!("Road needs {} crowns.", plan.bill));
        }
        if plan.changes.is_empty() {
            return Ok(0);
        }
        self.checkpoint();
        self.finance_charge(plan.bill);
        for &id in &plan.changes {
            self.world.zoning.remove(id);
            self.world.lots.insert(id, Lot { kind, progress: 6 });
        }
        self.world.bends.extend(plan.centers);
        self.rebuild();
        Ok(plan.changes.len())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winding_street_is_one_paid_connected_edit() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let path = [[8900, 9300], [9530, 9740], [10000, 9600], [10200, 9000]];
        let plan = c.road_plan(&path, Road);
        let before = c.world.finance.cash;
        let n = c.lay_road(&path, Road)?;
        assert_eq!(n, plan.path.len());
        assert_eq!(before - c.world.finance.cash, plan.bill);
        assert!(c.world.bends.values().any(|v| v != &[0, 0]));
        let net = c.network[plan.path[0] as usize];
        assert!(plan.path.iter().all(|&i| c.network[i as usize] == net));
        assert!(c.undo(false));
        assert_eq!(before, c.world.finance.cash);
        assert!(c.world.bends.is_empty());
        assert!(c.undo(true));
        c.restore(&c.encode()?)?;
        assert_eq!(c.world.bends, plan.centers);
        assert_eq!(c.lay_road(&path, Stone)?, n);
        let a = plan.path[1];
        c.edit(a, a, Erase);
        assert!(!c.world.bends.contains_key(&a));
        Ok(())
    }
    #[test]
    fn blocked_or_unfunded_bend_is_atomic() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let path = [[8900, 9300], [9900, 9300]];
        c.world.finance.cash = 1;
        let orig = c.world.clone();
        assert!(c.lay_road(&path, Road).is_err() && orig == c.world);
        c.world.finance.cash = 1000;
        let id = tile(46, 46).unwrap();
        c.world.lots.insert(
            id,
            Lot {
                kind: Homes,
                progress: 6,
            },
        );
        let before = c.world.clone();
        assert_eq!(c.road_plan(&path, Road).blocked, Some(id));
        assert!(c.lay_road(&path, Road).is_err() && before == c.world);
    }
}
