use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Council {
    pub anchor: Id,
    #[serde(default)]
    pub extra: Vec<Id>,
    pub tax: u32,
    pub cash: i64,
    pub revenue: i64,
    pub governor: Option<u64>,
    pub delegated: bool,
    pub independent: Option<u64>,
    pub aid: i64,
}
impl Council {
    pub(super) fn new(anchor: Id, tax: u32) -> Self {
        Self {
            anchor,
            extra: vec![],
            tax,
            cash: 0,
            revenue: 0,
            governor: None,
            delegated: false,
            independent: None,
            aid: 0,
        }
    }
    pub(in crate::meadow) fn valid(&self) -> bool {
        self.anchor < PLANE
            && Site::contiguous(self.anchor, &self.extra)
            && self.anchor % SIDE <= SIDE - 15
            && self.anchor / SIDE <= SIDE - 5
            && self.tax <= 30
            && self.tax.is_multiple_of(5)
            && [self.cash, self.revenue, self.aid]
                .iter()
                .all(|x| (0..=1_000_000_000_000_000).contains(x))
            && (self.independent.is_none() || self.delegated)
    }
    pub(in crate::meadow) fn contains(&self, i: Id) -> bool {
        i < PLANE
            && std::iter::once(&self.anchor).chain(&self.extra).any(|&a| {
                (a % SIDE..a % SIDE + 15).contains(&(i % SIDE))
                    && (a / SIDE..a / SIDE + 5).contains(&(i / SIDE))
            })
    }
    pub(in crate::meadow) fn collect(&mut self, n: i64) -> i64 {
        let keep = if self.independent.is_some() { n } else { n / 2 };
        self.cash += keep;
        self.revenue += keep;
        keep
    }
}
impl City {
    pub fn consolidate_village(&mut self) {
        let f = &mut self.world.finance;
        for v in f.councils.drain(..) {
            f.cash += v.cash;
        }
    }
    fn eligible(&self, site: &Site) -> Option<u64> {
        self.world
            .economy
            .residents
            .iter()
            .find_map(|(&id, r)| (site.contains(r.home) && self.working_age(id)).then_some(id))
    }
    pub(super) fn govern(&mut self, site: &Site, t: u64, policy: Policy) -> Result<(), String> {
        let candidate = self.eligible(site);
        let f = &mut self.world.finance;
        let v = f
            .councils
            .iter_mut()
            .find(|v| v.anchor == site.anchor)
            .ok_or("Wait for the first residents")?;
        if v.independent.is_some() {
            return Err("This village governs itself".into());
        }
        match policy {
            Policy::Delegate => {
                if v.delegated {
                    v.governor = None;
                    v.delegated = false;
                } else {
                    v.governor = Some(candidate.ok_or("An adult must live here")?);
                    v.delegated = true;
                }
            }
            Policy::Tax if !v.delegated => {
                v.tax = (v.tax + 5) % 35;
            }
            Policy::Grant => {
                if f.unlimited || f.cash - f.arrears < 50 {
                    return Err("Need 50 uncommitted crowns".into());
                }
                f.cash -= 50;
                v.cash += 50;
            }
            Policy::Freedom => {
                if !v.delegated || candidate.is_none() || v.cash < 14 {
                    return Err("Appoint a governor and reserve 14 crowns first".into());
                }
                v.independent = Some(t);
            }
            _ => return Err("Recall the governor to set taxes".into()),
        }
        Ok(())
    }
    pub(super) fn council_day(&mut self, site: &Site) -> bool {
        let access = site.access(self);
        let candidate = self.eligible(site);
        let f = &mut self.world.finance;
        let Some(v) = f.councils.iter_mut().find(|v| v.anchor == site.anchor) else {
            return false;
        };
        if v.delegated {
            v.governor = candidate;
        }
        let supplied = if access && v.cash >= 2 {
            v.cash -= 2;
            f.outside += 2;
            true
        } else if access && v.independent.is_none() && f.cash - f.arrears >= 2 {
            f.cash -= 2;
            f.outside += 2;
            true
        } else {
            false
        };
        v.aid = 0;
        if v.governor.is_some() {
            // Protect a week's upkeep. Governors aid poor households and adjust local rates.
            for (&id, home) in &mut f.households {
                if v.contains(id) && home.cash < 20 {
                    let n = (20 - home.cash).min((v.cash - 14).max(0));
                    v.cash -= n;
                    home.cash += n;
                    v.aid += n;
                }
            }
            v.tax = if v.cash < 14 {
                15
            } else if v.cash > 100 {
                5
            } else {
                10
            };
        }
        supplied
    }
}
