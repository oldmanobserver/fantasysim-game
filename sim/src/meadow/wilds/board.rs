//! Repeatable trail work has its own ledger. A completed relic is never reopened.
use super::*;
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub enabled: bool,
    #[serde(default)]
    pub insure: bool,
    #[serde(default)]
    pub joint: bool,
    #[serde(default)]
    pub den: Option<(Id, u8)>,
    pub active: Option<Bounty>,
    pub hunts: u64,
    pub surveys: u64,
    pub safe_until: u64,
    pub wages: [u64; 9],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounty {
    pub site: Id,
    pub route: Vec<Id>,
    pub position: usize,
    pub returning: bool,
    pub pack: u8,
    pub hunted: bool,
    pub pair: [u8; 2],
    pub artisan: bool,
}
impl Board {
    pub fn danger(&self) -> u8 {
        self.active
            .as_ref()
            .map_or_else(|| self.den.map_or(0, |d| d.1), |b| b.pack)
    }
    pub(super) fn valid(&self, w: &Wilds, now: u64, paid: u64) -> bool {
        let done = u128::from(self.hunts) + u128::from(self.surveys);
        if self.den.is_some_and(|(at, n)| {
            self.active.is_some()
                || !(1..=4).contains(&n)
                || !w
                    .ruins
                    .iter()
                    .any(|r| r.at == at && r.returned.is_some() && r.former.is_none())
        }) {
            return false;
        }
        if done + u128::from(self.active.is_some()) != u128::from(paid)
            || done > u128::from(now / 8)
            || self.safe_until > now.saturating_add(7 * 720)
            || self
                .wages
                .iter()
                .any(|v| v % 2 != 0 || u128::from(*v) > done * 2)
            || self.wages.iter().map(|v| u128::from(*v)).sum::<u128>() != done * 4
        {
            return false;
        }
        self.active.as_ref().is_none_or(|b| {
            b.pair[0] != b.pair[1]
                && b.pair.iter().all(|&i| i < 9)
                && b.pack <= 4
                && (!b.returning || b.pack == 0)
                && (!b.hunted || b.returning)
                && (2..=17).contains(&b.route.len())
                && b.position < b.route.len()
                && b.route.last() == Some(&b.site)
                && b.route.iter().all(|&i| i < PLANE)
                && b.route
                    .windows(2)
                    .all(|v| adjacent(v[0]).any(|i| i == v[1]))
                && w.ruins
                    .iter()
                    .any(|r| r.at == b.site && r.returned.is_some())
                && !w
                    .ruins
                    .iter()
                    .any(|r| r.contract && r.company.is_some() && r.returned.is_none())
        })
    }
    pub(super) fn travel(&mut self, c: &City, heroes: &[Adventurer; 9]) {
        if !c.threats_enabled() {
            self.den = None;
        }
        let Some(b) = &mut self.active else {
            return;
        };
        if !c.threats_enabled() {
            b.pack = 0;
        }
        if !c.passable_trail(&b.route) {
            if c.world.ticks.is_multiple_of(80) {
                if let Some(route) = c.trail(b.site) {
                    b.position = if b.returning { route.len() - 1 } else { 0 };
                    b.route = route;
                }
            }
            return;
        }
        if b.returning {
            if b.position > 0 {
                b.position -= 1;
                return;
            }
            for id in b.pair {
                self.wages[id as usize] += 2;
            }
            if b.hunted {
                self.hunts += 1;
            } else {
                self.surveys += 1;
            }
            self.safe_until = c.world.ticks.saturating_add(7 * 720);
            self.active = None;
        } else if b.position + 1 < b.route.len() {
            b.position += 1;
        } else {
            let skill = b
                .pair
                .iter()
                .any(|&i| i % 3 == 2 && heroes[i as usize].equipped());
            let had_pack = b.pack > 0;
            b.pack = b.pack.saturating_sub(1 + u8::from(skill));
            if b.pack == 0 {
                b.returning = true;
                b.hunted = had_pack;
            }
        }
    }
}
impl City {
    pub fn toggle_joint(&mut self) {
        self.checkpoint();
        self.world.wilds.board.joint ^= true;
    }
    pub fn toggle_insurance(&mut self) {
        self.checkpoint();
        self.world.wilds.board.insure ^= true;
    }
    pub fn toggle_bounties(&mut self) {
        self.checkpoint();
        self.world.wilds.board.enabled ^= true;
    }
    pub(super) fn den_review(&mut self) {
        if !self.threats_enabled() {
            return;
        }
        let w = &self.world.wilds;
        let round = w.board.hunts + w.board.surveys;
        let next = if let Some((at, n)) = w.board.den.filter(|(at, _)| self.ruins_clear(*at)) {
            Some((at, (n + 1).min(4)))
        } else {
            w.ruins
                .iter()
                .cycle()
                .skip(round as usize % w.ruins.len().max(1))
                .take(w.ruins.len())
                .find(|r| {
                    r.returned.is_some()
                        && r.former.is_none()
                        && self.ruins_clear(r.at)
                        && self.trail(r.at).is_some()
                })
                .map(|r| (r.at, 2))
        };
        self.world.wilds.board.den = next;
    }
    pub(super) fn post_bounty(&mut self) {
        let w = &self.world.wilds;
        if !w.board.enabled
            || w.board.active.is_some()
            || self.world.finance.unlimited
            || w.ruins
                .iter()
                .any(|r| r.contract && r.returned.is_none() && r.mission.withdrawn.is_none())
        {
            return;
        }
        let Some(i) = self.world.associations.bid(4) else {
            return;
        };
        let round = w.board.hunts + w.board.surveys;
        let Some((site, route)) = w
            .ruins
            .iter()
            .cycle()
            .skip(round as usize % w.ruins.len().max(1))
            .take(w.ruins.len())
            .filter(|r| {
                r.returned.is_some()
                    && r.former.is_none()
                    && w.board.den.is_none_or(|d| d.0 == r.at)
            })
            .find_map(|r| self.trail(r.at).map(|route| (r.at, route)))
        else {
            return;
        };
        let mut ready: Vec<_> = (0..9u8)
            .filter(|&n| w.heroes[n as usize].ready <= self.world.ticks)
            .collect();
        ready.sort_by_key(|&n| (w.board.wages[n as usize], n % 3 != 2));
        if ready.len() < 2 {
            return;
        }
        let pack = self.world.wilds.board.den.take().map_or(0, |d| d.1);
        self.world.associations.fund_hunt(i);
        self.world.wilds.board.active = Some(Bounty {
            site,
            route,
            pack,
            position: 0,
            returning: false,
            hunted: false,
            pair: [ready[0], ready[1]],
            artisan: i == 1,
        });
    }
}
