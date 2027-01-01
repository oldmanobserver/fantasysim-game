//! One source for simulation and Inspector. Rates are percentage points.
use super::*;
use services::Kind;
use CastleKind::*;
#[derive(Clone, Copy)]
enum Site {
    Basic(Use),
    Service(Kind),
    Castle(CastleKind),
}
impl Site {
    fn effect(self, style: u8) -> (&'static str, u32) {
        use Kind::*;
        if let Self::Service(k) = self {
            if k.signature().is_some() {
                return (k.benefit(), 20);
            }
        }
        if style == 4 {
            return match self {
                Self::Basic(Clinic) => ("Care capacity", 10),
                Self::Basic(School) => ("Integration", 20),
                Self::Service(TownHall) => ("Civic cooperation", 20),
                Self::Castle(Keep) => ("Joint defense", 15),
                Self::Castle(Refuge) => ("Shelter places", 15),
                Self::Castle(Citadel) => ("Crate production", 15),
                _ => ("Cooperation", 15),
            };
        }
        let a = match self {
            Self::Basic(Clinic) => [
                ("Care capacity", 20),
                ("Injury recovery", 25),
                ("Healing", 20),
            ],
            Self::Basic(_) => [
                ("Student seats", 20),
                ("Technical learning", 20),
                ("Arcane learning", 20),
            ],
            Self::Castle(Keep) => [
                ("Patrol speed", 20),
                ("Defense", 20),
                ("Early detection", 20),
            ],
            Self::Castle(Refuge) => [
                ("Shelter places", 25),
                ("Disaster protection", 20),
                ("Recovery", 20),
            ],
            Self::Castle(Citadel) => [
                ("Crate production", 20),
                ("Supply storage", 20),
                ("Magic wards", 20),
            ],
            Self::Service(k) => match k {
                TownHall => [
                    ("Administration", 15),
                    ("Upkeep savings", 15),
                    ("Civic trust", 15),
                ],
                Bank => [
                    ("Interest savings", 20),
                    ("Wealth protection", 25),
                    ("Export margins", 15),
                ],
                Granary => [
                    ("Distribution", 20),
                    ("Storage", 30),
                    ("Spoilage avoided", 30),
                ],
                Hospital => [
                    ("Beds", 20),
                    ("Emergency care", 30),
                    ("Disease resistance", 25),
                ],
                University => [
                    ("Research", 20),
                    ("Engineering", 25),
                    ("Magic research", 25),
                ],
                Guild => [
                    ("Business growth", 20),
                    ("Repair kits", 25),
                    ("Artisan value", 20),
                ],
                Temple => [
                    ("Participation", 20),
                    ("Crisis resilience", 20),
                    ("Happiness", 25),
                ],
                Library => [("Education", 20), ("Preservation", 20), ("Culture", 25)],
                Academy => [("Research", 15), ("Enchantment", 25), ("Mana research", 30)],
                Watch => [
                    ("Patrol coverage", 20),
                    ("Crime suppression", 25),
                    ("Threat detection", 25),
                ],
                Fire => [
                    ("Response", 20),
                    ("Fire resistance", 30),
                    ("Fire prevention", 25),
                ],
                Kitchen => [
                    ("Meal delivery", 25),
                    ("Emergency stores", 20),
                    ("Nutrition", 20),
                ],
                Shelter => [("Occupancy", 25), ("Disaster safety", 30), ("Recovery", 20)],
                Forge => [("Craft service", 15); 3],
                Grove => [("Healing service", 15); 3],
                Arena | Stadium | RaceTrack | RuneField | Archery | Pavilion => [("Sports", 0); 3],
                _ => unreachable!(),
            },
        };
        a[style.saturating_sub(1).min(2) as usize]
    }
}
#[derive(Default)]
struct Factors {
    base: u32,
    staff: u32,
    place: u32,
}
impl Factors {
    fn total(&self) -> u32 {
        (self.base + self.staff + self.place).min(35)
    }
}
impl City {
    /// The same wild canopy predicate used by the terrain mesh, after excluding
    /// planted lots, public land and riparian shrubs.
    pub fn wild_tree(&self, id: Id) -> bool {
        if id >= PLANE {
            return false;
        }
        let noise = |i: u32| {
            let n = i.wrapping_mul(0x9e3779b9);
            (n ^ (n >> 16)).wrapping_mul(0x85ebca6b) as f32 / u32::MAX as f32
        };
        let i = u32::from(id) + self.world.seed % 100_000;
        if noise(i) <= 0.73 {
            return false;
        }
        let x = 2. * f32::from(id % SIDE) + 0.5 - f32::from(SIDE) + noise(i + 33);
        let z = 2. * f32::from(id / SIDE) + 0.5 - f32::from(SIDE) + noise(i + 21);
        let (center, r) = river_reach(z);
        let d = (x - center).abs() - r;
        let forest = (x * 0.212).sin() * (z * 0.16).cos() + (z * 0.24 + x * 0.132).sin() * 0.52;
        (x.abs() > 14. || z.abs() > 9.)
            && d > 1.4
            && forest > 0.41
            && !((1.42..4.1).contains(&d) && noise(i + 187) > 0.60)
    }
    fn local_affinity(&self, id: Id, style: u8) -> bool {
        let base = id % PLANE;
        let within = |i: Id| {
            (i % SIDE).abs_diff(base % SIDE) <= 5 && (i % PLANE / SIDE).abs_diff(base / SIDE) <= 5
        };
        let s = &self.world.strata;
        match style {
            2 => floor(id) == 1 || s.terrain.range(PLANE..2 * PLANE).any(|&i| within(i)),
            3 => {
                floor(id) == 2
                    || s.trees.iter().any(|&i| within(i))
                    || s.terrain.range(2 * PLANE..3 * PLANE).any(|&i| {
                        within(i) && self.world.lots.get(&i).is_some_and(|l| l.kind == Homes)
                    })
                    || (-5..=5).any(|x| {
                        (-5..=5).any(|z| {
                            tile((base % SIDE) as i32 + x, (base / SIDE) as i32 + z).is_some_and(
                                |i| {
                                    river_tile(i)
                                        || (self.wild_tree(i)
                                            && !self.world.lots.contains_key(&i)
                                            && self.service_at(i).is_none()
                                            && !self.castle_reserved(i)
                                            && self.surface_owner(i).is_none())
                                },
                            )
                        })
                    })
            }
            4 => {
                let mut mask = 0u8;
                for r in self.world.economy.residents.values() {
                    if within(r.home) {
                        mask |= r.ancestry;
                        if mask.count_ones() >= 2 {
                            return true;
                        }
                    }
                }
                false
            }
            _ => self.world.plots.keys().any(|&i| {
                within(i)
                    && self
                        .world
                        .lots
                        .get(&i)
                        .is_some_and(|l| l.built() && l.kind == Commerce)
            }),
        }
    }
    fn factors(&self, id: Id, site: Site, workers: &[u64]) -> Factors {
        let style = self.world.civics.get(id).style.max(1);
        let mut roots = 0u8;
        let mut matching = 0;
        for worker in workers {
            if let Some(r) = self.world.economy.residents.get(worker) {
                roots |= r.ancestry;
                // Style four means a mixed crew, not ancestry bit three.
                matching += usize::from(style < 4 && r.ancestry & (1 << (style - 1)) != 0)
            }
        }
        let majority = if style == 4 {
            roots.count_ones() >= 2
        } else {
            matching * 2 > workers.len()
        };
        Factors {
            base: site.effect(style).1,
            staff: 5 * u32::from(majority),
            place: 10 * u32::from(self.local_affinity(id, style)),
        }
    }
    pub(super) fn service_bonus(&self, id: Id, workers: &[u64]) -> u32 {
        let k = self.world.services.sites[&id].kind;
        if workers.len() < usize::from(k.required()) {
            return 0;
        }
        self.factors(id, Site::Service(k), workers).total()
    }
    pub(super) fn castle_bonus(&self, id: Id) -> u32 {
        let Some(e) = self.world.castle.estates.get(&id) else {
            return 0;
        };
        if e.staff < e.kind.required() || self.estate_road(id).is_none() {
            return 0;
        }
        self.factors(id, Site::Castle(e.kind), &e.workers).total()
    }
    pub(super) fn basic_staff(&self, id: Id, k: Use) -> Vec<u64> {
        if !self.world.lots.get(&id).is_some_and(|l| l.built())
            || self.district(id).is_none()
            || self.effective_capacity(k.service().unwrap()) == 0
            || (k == Clinic && !self.utility_clinic(id))
        {
            return vec![];
        }
        self.world
            .economy
            .residents
            .iter()
            .filter_map(|(&i, r)| (r.job == Some(id) && !r.blocked).then_some(i))
            .collect()
    }
    pub(super) fn basic_rate(&self, id: Id, k: Use, staff: &[u64]) -> u32 {
        if staff.is_empty() {
            0
        } else {
            self.factors(id, Site::Basic(k), staff).total()
        }
    }
    /// A staffed property with room for a larger affinity or staff contribution.
    pub fn bonus_opportunity(&self) -> Option<Id> {
        for (&id, s) in &self.world.services.sites {
            let base = Site::Service(s.kind).effect(self.civic_style(id)).1;
            if s.bonus > 0 && s.bonus < (base + 15).min(35) {
                return Some(id);
            }
        }
        self.world.lots.iter().find_map(|(&id, l)| {
            if !l.built() || !matches!(l.kind, Clinic | School) {
                return None;
            }
            let base = Site::Basic(l.kind).effect(self.civic_style(id)).1;
            let actual = self.basic_rate(id, l.kind, &self.basic_staff(id, l.kind));
            (actual > 0 && actual < (base + 15).min(35)).then_some(id)
        })
    }
    pub fn bonus_preview(
        &self,
        style: u8,
        k: Use,
        service: Option<Kind>,
        castle: Option<CastleKind>,
    ) -> String {
        let style = service.and_then(Kind::signature).unwrap_or(style);
        if style == 0 {
            return "Auto follows neighbors".into();
        }
        let site = service
            .map(Site::Service)
            .or_else(|| castle.map(Site::Castle))
            .unwrap_or(Site::Basic(k));
        let (name, n) = site.effect(style);
        format!("{name} +{n}%")
    }
    pub(super) fn clinic_speed(style: u8, rate: u32, wing: Option<services::Wing>) -> u32 {
        let bonus = if matches!(style, 2 | 3) { rate } else { 0 };
        bonus + 20 * u32::from(wing == Some(services::Wing::Trauma))
    }

    pub fn care_report(
        &self,
        id: Option<Id>,
        preview: Option<CivicPlan>,
    ) -> Option<services::CareReport> {
        let loc = id.filter(|&v| v < SIZE);
        let (plan, workers, wing, terrain, staff) = if let Some(plan) = preview {
            let plan = loc.map_or(plan, |i| self.civic_design(i, plan));
            if !plan.valid() || plan.style == 0 {
                return None;
            }
            (
                plan,
                1,
                None,
                10 * u32::from(loc.is_some_and(|i| self.local_affinity(i, plan.style))),
                0,
            )
        } else {
            let root = self.root(loc?);
            if self.world.lots.get(&root)?.kind != Clinic {
                return None;
            }
            let plan = self.civic_plan(root)?;
            let staff = self.basic_staff(root, Clinic);
            let facts = self.factors(root, Site::Basic(Clinic), &staff);
            (
                plan,
                staff.len() as u32,
                self.clinic_wing(root),
                facts.place,
                facts.staff,
            )
        };
        let recovery_design = matches!(plan.style, 2 | 3);
        let design = Site::Basic(Clinic).effect(plan.style).1;
        let rate = (design + terrain + staff).min(35);
        let limit = (design + 15).min(35);
        let base_places = self.effective_capacity(3);
        let places = Self::care_places(base_places, plan.style, rate, wing) * workers;
        let speed = Self::clinic_speed(plan.style, rate, wing);
        Some(services::CareReport {
            plan,
            workers,
            active: workers > 0,
            recovery_design,
            design,
            terrain,
            staff,
            limit,
            rate,
            base_places,
            places,
            speed,
            wing,
        })
    }
    fn care_places(base: u32, style: u8, rate: u32, wing: Option<services::Wing>) -> u32 {
        let extra = if matches!(style, 1 | 4) { rate } else { 0 };
        let ward = 50 * u32::from(wing == Some(services::Wing::Ward));
        base * (100 + extra + ward) / 100
    }
    pub fn clinic_preview(&self, plan: CivicPlan, id: Option<Id>) -> Vec<String> {
        let id = id.filter(|&v| v < SIZE);
        if plan.style == 0 && id.is_none() {
            return vec![
                "Auto follows nearby families".into(),
                "Hover over land to see its effect".into(),
                "Human or mixed   More places".into(),
                "Dwarf or Elf   Faster recovery".into(),
                "Choose access separately".into(),
            ];
        }
        let plan = id.map_or(plan, |i| self.civic_design(i, plan));
        let style = plan.style;
        let (_, base) = Site::Basic(Clinic).effect(style);
        let place = 10 * u32::from(id.is_some_and(|i| self.local_affinity(i, style)));
        let estimate = (base + place).min(35);
        let max = (base + 15).min(35);
        let seats = self.effective_capacity(3);
        let mut out = vec![
            format!("{} design   +{base}%", plan.architecture()),
            if id.is_some() {
                format!("Site   +{place}%   /   Crew up to +5%")
            } else {
                "Site up to +10%   /   Crew up to +5%".into()
            },
        ];
        if matches!(style, 2 | 3) {
            out.push(format!("Recovery +{estimate}%   /   max +{max}%"));
            out.push(format!("100 to {} units per day", 100 + estimate));
            out.push(format!("{seats} care places per worker"));
        } else {
            out.push(format!("Capacity +{estimate}%   /   max +{max}%"));
            out.push(format!(
                "{seats} to {} places per worker",
                seats * (100 + estimate) / 100
            ));
            out.push("No recovery speed increase".into());
        }
        out.push("Staffed estimate   /   Base 5 crowns per day".into());
        out
    }

    pub fn civic_capacity(&self, id: Id) -> u32 {
        if id >= SIZE {
            return 0;
        }
        let id = self.root(id);
        let Some(lot) = self.world.lots.get(&id).filter(|l| l.kind.special()) else {
            return 0;
        };
        let staff = self.basic_staff(id, lot.kind);
        self.basic_capacity(id, lot.kind, self.basic_rate(id, lot.kind, &staff))
            * staff.len() as u32
    }
    pub fn bonus_lines(&self, id: Id) -> Vec<String> {
        if id >= SIZE {
            return vec![];
        }
        let Some(p) = self.civic_plan(id) else {
            return vec![];
        };
        let (root, site, workers, rate, required) = if let Some(r) = self.service_at(id) {
            let s = &self.world.services.sites[&r];
            (
                r,
                Site::Service(s.kind),
                s.workers.clone(),
                s.bonus,
                s.kind.required(),
            )
        } else if let Some(r) = self.estate_at(id) {
            let e = &self.world.castle.estates[&r];
            (
                r,
                Site::Castle(e.kind),
                e.workers.clone(),
                self.castle_bonus(r),
                e.kind.required(),
            )
        } else {
            let r = self.root(id);
            let k = self.world.lots[&r].kind;
            let staff = self.basic_staff(r, k);
            let rate = self.basic_rate(r, k, &staff);
            (r, Site::Basic(k), staff, rate, 1)
        };
        let (name, base) = site.effect(p.style);
        let f = self.factors(root, site, &workers);
        let where_label = [
            "Nearby market",
            "Mine or tunnel",
            "Trees, canopy or river",
            "Mixed neighborhood",
        ][(p.style - 1) as usize];
        let crew = [
            "Human majority",
            "Dwarf majority",
            "Elf majority",
            "Mixed crew",
        ][(p.style - 1) as usize];
        let mut out = vec![
            format!("{name}  +{rate}%"),
            format!("{} design  +{base}%", p.architecture()),
            format!("{crew}  +{}% / 5%", f.staff),
            format!("{where_label}  +{}% / 10%", f.place),
        ];
        if matches!(site, Site::Basic(Clinic)) && rate > 0 {
            let limit = (base + 15).min(35);
            if matches!(p.style, 2 | 3) {
                out.insert(1, format!("100 to {} units per day", 100 + rate));
                out.push(format!("Best possible   {} per day", 100 + limit));
                out.push("Fastest connected care applies".into());
            } else {
                let seats = self.effective_capacity(3);
                out.insert(
                    1,
                    format!(
                        "{seats} to {} places per worker",
                        self.basic_capacity(root, Clinic, rate)
                    ),
                );
                out.push(format!(
                    "Best possible   {} places",
                    seats * (100 + limit) / 100
                ));
            }
        }
        out.push(if rate == 0 {
            format!("Inactive   staff {}/{required}", workers.len())
        } else {
            format!(
                "Workers {}/{required}    Limit +{}%",
                workers.len(),
                (base + 15).min(35)
            )
        });
        if rate == 0 {
            let reason = match site {
                Site::Service(_) if self.service_road(root).is_none() => {
                    "Reconnect the entrance road"
                }
                Site::Service(_) if self.world.services.sites[&root].progress < 6 => {
                    "Under construction"
                }
                Site::Service(_) if self.world.services.sites[&root].demand == 0 => {
                    "No unmet eligible demand"
                }
                Site::Basic(_) if self.district(root).is_none() => "Reconnect the entrance road",
                Site::Basic(_) if !self.world.lots[&root].built() => "Under construction",
                Site::Basic(Clinic) if !self.utility_clinic(root) => "Restore clinic utilities",
                Site::Castle(_) if self.estate_road(root).is_none() => "Reconnect the gate",
                _ if workers.len() < usize::from(required) => "Needs a full local crew",
                _ => "Check funding and access",
            };
            out.push(reason.into())
        } else if let Site::Basic(k) = site {
            let qty = self.basic_capacity(root, k, rate);
            if k != Clinic || matches!(p.style, 2 | 3) {
                out.push(format!("Places per worker   {qty}"));
            }
            out.push(if p.style == 4 {
                "All families   +5 joy".into()
            } else {
                format!("{} families   +5 joy", p.architecture())
            })
        } else if let Site::Service(k) = site {
            if k.signature().is_some() {
                out.push(format!(
                    "Daily output   {} units",
                    self.signature_units(root)
                ));
                let winner = self
                    .world
                    .services
                    .sites
                    .iter()
                    .filter(|(_, s)| s.kind == k)
                    .max_by_key(|(id, _)| (self.signature_units(**id), std::cmp::Reverse(**id)))
                    .map(|(&i, _)| i);
                out.push(
                    if winner == Some(root) {
                        "Leading site of this kind"
                    } else {
                        "Outranked by another site"
                    }
                    .into(),
                )
            } else {
                let s = &self.world.services.sites[&root];
                out.push(format!("Served   {} of {}", s.served, s.demand));
                out.push(if p.style == 4 {
                    "All families   +5 joy".into()
                } else {
                    format!("{} families   +5 joy", p.architecture())
                })
            }
        }
        out
    }
    pub(super) fn basic_capacity(&self, id: Id, k: Use, rate: u32) -> u32 {
        let style = self.world.civics.get(id).style.max(1);
        let base =
            self.effective_capacity(k.service().unwrap()) * (1 + u32::from(self.classrooms(id)));
        if k == Clinic {
            Self::care_places(base, style, rate, self.clinic_wing(id))
        } else if style == 1 {
            base * (100 + rate) / 100
        } else {
            base
        }
    }
}
