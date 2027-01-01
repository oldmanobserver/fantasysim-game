//! Regional movement is measured in 640 metre reaches. Settled borders need
//! working road links. The last approach into uncharted country uses a trail.
use super::*;
use std::collections::{BTreeSet, VecDeque};
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trail {
    sites: Vec<u16>,
    progress: u64,
    paused: bool,
    repair: u8,
}
impl Column {
    fn pace(&self) -> u64 {
        if self.vehicle.is_some() || self.party.cargo.wagons > 0 {
            5
        } else {
            8
        }
    }
    pub(super) fn start_trail(&mut self, sites: Vec<u16>) {
        self.due = self.start + self.pace() * (sites.len() - 1) as u64;
        self.trail = Some(Trail {
            sites,
            progress: 0,
            paused: false,
            repair: 0,
        });
    }
    pub(super) fn route_valid(&self, size: Extent, to: u16, now: u64) -> bool {
        let Some(t) = &self.trail else {
            return self.due - self.start <= u64::from(size.side()) * 16;
        };
        let side = size.side();
        let reach = (t.sites.len().saturating_sub(1) as u64) * self.pace();
        t.sites.len() >= 2
            && t.sites.len() <= 2 * usize::from(side)
            && t.sites[0] == self.from
            && t.sites.last() == Some(&to)
            && t.sites.iter().all(|&s| s < side * side)
            && t.sites.windows(2).all(|w| {
                (w[0] % side).abs_diff(w[1] % side) + (w[0] / side).abs_diff(w[1] / side) == 1
            })
            && t.repair <= 6
            && t.progress < reach
            && self.due - now
                == if self.returning {
                    t.progress.max(1)
                } else {
                    reach - t.progress
                }
    }
    pub(super) fn travelled(&self, now: u64) -> u64 {
        self.trail
            .as_ref()
            .map_or(now.saturating_sub(self.start), |t| t.progress)
            .max(1)
    }
    pub(super) fn place(&self) -> (u16, bool) {
        let Some(t) = &self.trail else {
            return (self.from, false);
        };
        (t.sites[(t.progress / self.pace()) as usize], t.paused)
    }
}
impl City {
    fn crossings(&self) -> BTreeSet<(u16, u16)> {
        self.regional_links()
            .into_iter()
            .filter(|&(a, x, b, y)| {
                self.regional_city(a).is_some_and(|c| c.cart_open(x))
                    && self.regional_city(b).is_some_and(|c| c.cart_open(y))
            })
            .flat_map(|(a, _, b, _)| [(a, b), (b, a)])
            .collect()
    }
    pub(super) fn trail_to(&self, to: u16) -> Result<Vec<u16>, String> {
        let side = self.region_size().ok_or("Select a region")?.side();
        let home = self.district_number();
        let links = self.crossings();
        let mut q = VecDeque::from([home]);
        let mut prev = BTreeMap::from([(home, home)]);
        while let Some(i) = q.pop_front() {
            if i == to {
                let mut sites = vec![to];
                let mut j = to;
                while j != home {
                    j = prev[&j];
                    sites.push(j);
                }
                sites.reverse();
                if sites.len() <= 2 * usize::from(side) {
                    return Ok(sites);
                }
                break;
            }
            for next in [i + 1, i + side, i.wrapping_sub(1), i.wrapping_sub(side)] {
                if next >= side * side
                    || prev.contains_key(&next)
                    || (i % side).abs_diff(next % side) + (i / side).abs_diff(next / side) != 1
                {
                    continue;
                }
                if self.regional_city(i).is_some()
                    && self.regional_city(next).is_some()
                    && !links.contains(&(i, next))
                {
                    continue;
                }
                prev.insert(next, i);
                q.push_back(next);
            }
        }
        Err("No safe trail within supply range".into())
    }
    pub(super) fn advance_trails(&mut self) {
        if self
            .province
            .as_ref()
            .is_none_or(|p| p.state.columns.is_empty())
        {
            return;
        }
        let crossings = self.crossings();
        let now = self.region_tick();
        let mut columns = std::mem::take(&mut self.province.as_mut().unwrap().state.columns);
        for x in columns.values_mut() {
            let pace = x.pace();
            let Some(t) = &mut x.trail else {
                continue;
            };
            // A recall before the first crossing is already at the sponsor.
            if x.returning && t.progress == 0 {
                continue;
            }
            let leg = (if x.returning {
                t.progress.saturating_sub(1)
            } else {
                t.progress
            } / pace) as usize;
            let (a, b) = (t.sites[leg], t.sites[leg + 1]);
            let source = self.regional_city(a);
            let blocked =
                source.is_some() && self.regional_city(b).is_some() && !crossings.contains(&(a, b));
            let storm = source
                .is_some_and(|c| matches!(c.weather(), "Storm" | "Hard frost" | "Heavy rain"));
            let rest = now.is_multiple_of(180) || storm && now.is_multiple_of(3);
            // The original route's meals were packed at departure. Long delays
            // after the first day consume the party's own unreserved provisions.
            if now > x.start && (now - x.start).is_multiple_of(720) {
                let people = x.party.people.len() as u32;
                let stores = &mut x.party.cargo;
                stores.food = stores.food.saturating_sub(people);
                stores.water = stores.water.saturating_sub(people);
                stores.fodder = stores.fodder.saturating_sub(stores.horses);
                if stores.food < people && !x.returning {
                    x.returning = true;
                    x.start = now;
                    x.due = now + t.progress.max(1);
                    t.paused = true;
                    continue;
                }
            }
            // With no through road, turn back from the near bank before consuming return rations.
            if blocked && !x.returning {
                t.progress = t.progress / pace * pace;
                x.returning = true;
                x.start = now;
                x.due = now + t.progress.max(1);
                t.paused = true;
                continue;
            }
            if t.repair > 0 {
                t.repair -= 1;
                t.paused = true;
                x.due += 1;
                continue;
            }
            if blocked || rest {
                x.due += 1;
                t.paused = true;
                continue;
            }

            if let Some(v) = &mut x.vehicle {
                let wear = u32::from(SIDE).div_ceil(pace as u32);
                if v.remaining < wear {
                    if x.party.cargo.tools > 0 {
                        x.party.cargo.tools -= 1;
                        v.remaining = 4096;
                        t.repair = 5;
                    } else if !x.returning {
                        x.returning = true;
                        x.start = now;
                        x.due = now + t.progress.max(1);
                        t.paused = true;
                        continue;
                    } else {
                        // A disabled wagon is hauled home slowly by the party.
                        if now.is_multiple_of(2) {
                            x.due += 1;
                            t.paused = true;
                            continue;
                        }
                    }
                    if t.repair > 0 {
                        t.paused = true;
                        x.due += 1;
                        continue;
                    }
                }
                v.remaining = v.remaining.saturating_sub(wear);
            }
            t.paused = false;
            if x.returning {
                t.progress = t.progress.saturating_sub(1);
            } else {
                t.progress += 1;
            }
        }
        self.province.as_mut().unwrap().state.columns = columns;
    }
}
#[test]
fn caravan_tracks_its_real_district_and_reverses() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    for _ in 0..120 {
        c.step();
    }
    let from = c.district_number();
    let to = from + 2;
    c.sponsor_colony(to)?;
    for _ in 0..9 {
        c.step();
    }
    assert_eq!(
        c.province.as_ref().unwrap().state.columns[&to].place().0,
        from + 1
    );
    c.restore(&c.encode()?)?;
    c.recall_expedition(to)?;
    c.restore(&c.encode()?)?;
    for _ in 0..9 {
        c.step();
    }
    assert_eq!(c.region_totals(), (1, 6));
    Ok(())
}
