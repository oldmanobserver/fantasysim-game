//! One regional warden per member. A load reserves the rider until delivery.
use super::*;
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warden {
    pub busy: bool,
    pub guest: Option<u64>,
    pub until: u64,
    pub trips: u64,
}
impl Member {
    pub fn rider(&self) -> &'static str {
        ["Aster", "Flint", "Lark", "Briar", "Reed", "Vale"]
            [(self.id.saturating_sub(1) % 6) as usize]
    }
    pub fn station(&self, tick: u64) -> Option<u64> {
        if self.warden.busy {
            return None;
        }
        if let Some(id) = self.warden.guest {
            if tick < self.warden.until {
                return Some(id);
            }
            if tick < self.warden.until.saturating_add(DAY) {
                return None;
            }
        }
        Some(self.id)
    }
}
impl Book {
    pub(super) fn valid_wardens(&self) -> bool {
        let mut riders = std::collections::BTreeSet::new();
        for load in self.lines.iter().filter_map(|l| l.load.as_ref()) {
            if load.delay > 180 || (load.delay > 0 && load.elapsed != 0) {
                return false;
            }
            if let Some(id) = load.rider {
                if !riders.insert(id)
                    || !self.members.iter().any(|m| m.id == id)
                    || load.delay != 0
                    || load.roads[0].is_empty()
                {
                    return false;
                }
            }
        }
        self.members.iter().all(|m| {
            let w = &m.warden;
            w.busy == riders.contains(&m.id)
                && w.trips <= u64::MAX / 3
                && match w.guest {
                    Some(id) => {
                        !w.busy
                            && id != m.id
                            && self.members.iter().any(|n| n.id == id)
                            && w.until > 0
                            && w.until <= self.tick.saturating_add(DAY)
                    }
                    None => w.until == 0,
                }
        })
    }
}
pub(super) fn dispatch(members: &mut [Member], l: &mut Line, a: &mut City, tick: u64) {
    let Some(x) = l.load.as_mut() else {
        return;
    };
    let w = &a.world.wilds;
    if !w.board.enabled
        || x.roads[0].is_empty()
        || !a.threats_enabled()
        || w.board.safe_until > a.world.ticks
    {
        return;
    }
    let rider = members
        .iter_mut()
        .filter(|m| m.station(tick) == Some(l.key.from))
        .min_by_key(|m| (m.id == l.key.from, m.warden.trips, m.id));
    if let Some(m) = rider {
        if a.world.associations.hire_guard() {
            m.warden.busy = true;
            m.warden.guest = None;
            m.warden.until = 0;
            x.rider = Some(m.id);
            return;
        }
    }
    // Unprotected carriers wait for a clear departure. Never destroy paid cargo.
    x.delay = 90 + 30 * w.board.active.as_ref().map_or(0, |b| b.pack.min(3));
    l.status = "Waiting for safe passage".into();
}
pub(super) fn arrive(members: &mut [Member], id: u64, to: u64, tick: u64) -> String {
    let m = members
        .iter_mut()
        .find(|m| m.id == id)
        .expect("validated warden");
    let w = &mut m.warden;
    w.busy = false;
    w.trips = w.trips.saturating_add(1).min(u64::MAX / 3);
    if to != id {
        w.guest = Some(to);
        w.until = tick + DAY;
    }
    format!("{} reached town {to}, earned 3 cr", m.rider())
}
