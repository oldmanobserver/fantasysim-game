//! Design and public access are independent. Resolve the design once at placement.
use super::*;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CivicPlan {
    /// Automatic, Human, Dwarven, Elven or Multicultural.
    pub style: u8,
    /// Everyone, Human, Dwarf or Elf.
    pub access: u8,
}

impl CivicPlan {
    pub(super) fn valid(self) -> bool {
        self.style <= 4 && self.access <= 3
    }
    pub fn permits(self, ancestry: u8) -> bool {
        self.access == 0 || ancestry & (1 << (self.access - 1)) != 0
    }
    pub fn architecture(self) -> &'static str {
        ["Auto", "Human", "Dwarven", "Elven", "Multicultural"][self.style as usize]
    }
    pub fn public(self) -> &'static str {
        ["Everyone", "Humans", "Dwarves", "Elves"][self.access as usize]
    }
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivicSites(BTreeMap<Id, CivicPlan>);
impl CivicSites {
    pub(super) fn relocate(&mut self, old: Id, root: Id) {
        if let Some(plan) = self.0.remove(&old) {
            self.0.insert(root, plan);
        }
    }
    pub(super) fn remove(&mut self, i: Id) {
        self.0.remove(&i);
    }
    pub(super) fn get(&self, i: Id) -> CivicPlan {
        self.0.get(&i).copied().unwrap_or_default()
    }
    pub(super) fn insert(&mut self, id: Id, p: CivicPlan) {
        self.0.insert(id, p);
    }
}

// Separate queues protect places reserved for a community. Prefer a matching
// queue before using an unrestricted seat or bed.
#[derive(Default)]
pub(super) struct Allocation([u32; 4]);
impl Allocation {
    pub(super) fn add(&mut self, plan: CivicPlan, n: u32) {
        self.0[plan.access as usize] += n
    }
    pub(super) fn take(&mut self, roots: u8, need: u32) -> u32 {
        let mut remaining = need;
        for i in [1, 2, 3, 0] {
            if i == 0 || roots & (1 << (i - 1)) != 0 {
                let n = remaining.min(self.0[i]);
                self.0[i] -= n;
                remaining -= n;
            }
        }
        need - remaining
    }
    pub(super) fn accepts(&self, roots: u8) -> bool {
        self.0[0] > 0 || (1..4).any(|i| roots & (1 << (i - 1)) != 0 && self.0[i] > 0)
    }
}
impl City {
    pub fn civic_plan(&self, id: Id) -> Option<CivicPlan> {
        if id >= SIZE {
            return None;
        }
        let root = self
            .service_at(id)
            .or_else(|| self.estate_at(id))
            .or_else(|| {
                let root = self.root(id);
                self.world
                    .lots
                    .get(&root)
                    .filter(|l| l.kind.special())
                    .map(|_| root)
            })?;
        Some(
            self.world
                .civics
                .0
                .get(&root)
                .copied()
                .unwrap_or(CivicPlan {
                    style: 1,
                    access: 0,
                }),
        )
    }
    pub fn civic_style(&self, id: Id) -> u8 {
        self.civic_plan(id).map_or(0, |p| p.style.saturating_sub(1))
    }
    pub(super) fn civic_design(&self, id: Id, mut p: CivicPlan) -> CivicPlan {
        if p.style == 0 {
            let mut votes = [0u32; 3];
            for resident in self.world.economy.residents.values() {
                let a = id % PLANE;
                let b = resident.home % PLANE;
                if (a % SIDE).abs_diff(b % SIDE) + (a / SIDE).abs_diff(b / SIDE) > 12 {
                    continue;
                }
                for (index, total) in votes.iter_mut().enumerate() {
                    if resident.ancestry & (1 << index) != 0 {
                        *total += 1
                    }
                }
            }
            let total = votes.iter().sum::<u32>();
            p.style = if total == 0 {
                match floor(id) {
                    1 => 2,
                    2 => 3,
                    _ => 1,
                }
            } else {
                votes
                    .iter()
                    .position(|&n| n * 2 > total)
                    .map_or(4, |i| i as u8 + 1)
            };
        }
        p
    }
    pub fn place_civic(&mut self, id: Id, k: Use, p: CivicPlan) -> usize {
        if id >= SIZE || !k.special() || !p.valid() {
            return 0;
        }
        let p = self.civic_design(id, p);
        let cells = self.edit(id, id, k);
        if cells > 0 {
            self.world.civics.insert(self.root(id), p);
        }
        cells
    }
    pub(super) fn valid_civics(&self) -> bool {
        self.world.civics.0.iter().all(|(&i, p)| {
            i < SIZE
                && p.valid()
                && p.style > 0
                && (self.world.services.sites.contains_key(&i)
                    || self.world.castle.estates.contains_key(&i)
                    || (self.world.plots.contains_key(&i)
                        && self.world.lots.get(&i).is_some_and(|l| l.kind.special())))
        })
    }
    pub(super) fn roots_by_home(&self) -> BTreeMap<Id, u8> {
        let mut homes = BTreeMap::new();
        for r in self.world.economy.residents.values() {
            *homes.entry(r.home).or_default() |= r.ancestry;
        }
        homes
    }
    pub(super) fn public_places(&self, k: Use) -> BTreeMap<Id, Allocation> {
        let mut seats = BTreeMap::<Id, Allocation>::new();
        for (&job, p) in &self.world.plots {
            if self.world.lots[&job].kind != k {
                continue;
            }
            let staff = self.basic_staff(job, k);
            if staff.is_empty() {
                continue;
            }
            let capacity = self.basic_capacity(job, k, self.basic_rate(job, k, &staff));
            seats
                .entry(self.network[p.front as usize])
                .or_default()
                .add(self.world.civics.get(job), capacity * staff.len() as u32);
        }
        seats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn community_places_do_not_consume_public_capacity() {
        let mut seats = Allocation::default();
        seats.add(CivicPlan::default(), 2);
        seats.add(
            CivicPlan {
                style: 3,
                access: 2,
            },
            4,
        );
        assert_eq!(seats.take(6, 3), 3);
        assert_eq!(seats.take(1, 3), 2);
        assert!(!seats.accepts(4));
        assert_eq!(seats.take(2, 3), 1);
    }

    #[test]
    fn architecture_access_and_undo_follow_the_whole_property() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let road = tile(44, 48).unwrap();
        c.edit(road - 2, road + 18, Road);
        let clinic = road + SIDE;
        let elf = CivicPlan {
            style: 3,
            access: 0,
        };
        assert_eq!(c.place_civic(clinic, Clinic, elf), 4);
        for i in c.property(clinic) {
            assert_eq!(c.civic_plan(i), Some(elf));
        }
        let castle = road - 2 * SIDE;
        c.place_estate_with(
            castle,
            CastleKind::Keep,
            CivicPlan {
                style: 4,
                access: 1,
            },
        )?;
        assert_eq!(c.civic_style(castle + 1), 3);
        let site = road + SIDE + 8;
        let dwarf = CivicPlan {
            style: 2,
            access: 2,
        };
        c.place_service_with(site, services::Kind::Library, dwarf)?;
        assert_eq!(c.civic_plan(site + 1), Some(dwarf));
        let data = c.encode()?;
        c.restore(&data)?;
        assert_eq!(c.civic_style(site + 1), 1);
        assert_eq!(c.edit(site + 1, site + 1, Erase), 1);
        assert!(c.civic_plan(site).is_none() && c.valid_civics());
        assert!(c.undo(false));
        assert_eq!(c.civic_plan(site), Some(dwarf));
        c.erase_estate(castle)?;
        c.edit(clinic, clinic, Erase);
        assert!(c.civic_plan(clinic).is_none() && c.valid_civics());
        c.restore(&c.encode()?)?;
        Ok(())
    }
}
