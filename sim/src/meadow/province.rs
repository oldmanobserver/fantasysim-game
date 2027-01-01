//! Sparse regions. Local tile addresses stay short and globally unique when
//! paired with a district. Only founded districts allocate a street simulation.
use super::*;
mod festival;
mod freight;
pub(in crate::meadow) use freight::Conveyance;
mod frontier;
mod schedule;
pub use freight::{Charter, Wagon, LOAD};

pub const DISTRICT_METRES: u32 = 640;
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Extent {
    Village,
    County,
    #[default]
    Kingdom,
    Empire,
    Legendary,
}
impl Extent {
    pub const ALL: [Self; 5] = [
        Self::Village,
        Self::County,
        Self::Kingdom,
        Self::Empire,
        Self::Legendary,
    ];
    pub fn side(self) -> u16 {
        5 << self as u16
    }
    pub fn label(self) -> &'static str {
        ["Village", "County", "Kingdom", "Empire", "Legendary"][self as usize]
    }
    pub fn metres(self) -> u32 {
        u32::from(self.side()) * DISTRICT_METRES
    }
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % 5]
    }
    pub fn address(self, x: u32, z: u32, level: u16) -> Option<(u16, Id)> {
        let side = u32::from(self.side());
        let chunk = u32::from(SIDE);
        if x >= chunk * side || z >= chunk * side || level >= 4 {
            return None;
        }
        Some((
            (x / chunk + z / chunk * side) as u16,
            (x % chunk + z % chunk * chunk) as Id + level * PLANE,
        ))
    }
    pub fn global(self, site: u16, local: Id) -> Option<(u32, u32, u16)> {
        let n = self.side();
        if site >= n * n || local >= SIZE {
            return None;
        }
        Some((
            u32::from(site % n) * u32::from(SIDE) + u32::from(local % SIDE),
            u32::from(site / n) * u32::from(SIDE) + u32::from(local % PLANE / SIDE),
            floor(local),
        ))
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    size: Extent,
    active: u16,
    capital: u16,
    epochs: BTreeMap<u16, u64>,
    #[serde(default)]
    wagons: Vec<Wagon>,
    #[serde(default)]
    traffic: freight::Traffic,
    #[serde(default)]
    columns: BTreeMap<u16, freight::Column>,
    #[serde(default)]
    wards: BTreeMap<u16, u16>,
    #[serde(default)]
    names: BTreeMap<u16, String>,
    #[serde(default)]
    chronicle: festival::Chronicle,
}
#[derive(Clone)]
pub struct Province {
    state: State,
    pub(super) others: BTreeMap<u16, City>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive<T, A = State> {
    atlas: A,
    town: T,
    others: BTreeMap<u16, T>,
}

impl City {
    pub fn open_province(&mut self, size: Extent) {
        if self.province.is_some() {
            return;
        }
        let active = (size.side() / 2) * (size.side() + 1);
        self.province = Some(Box::new(Province {
            state: State {
                size,
                active,
                capital: active,
                epochs: BTreeMap::from([(active, 0)]),
                wagons: Vec::new(),
                traffic: Default::default(),
                columns: Default::default(),
                wards: BTreeMap::new(),
                names: BTreeMap::new(),
                chronicle: Default::default(),
            },
            others: BTreeMap::new(),
        }));
    }
    pub fn region_tick(&self) -> u64 {
        self.world.ticks
            + self
                .province
                .as_ref()
                .map_or(0, |p| p.state.epochs[&p.state.active])
    }
    pub fn region_size(&self) -> Option<Extent> {
        self.province.as_ref().map(|p| p.state.size)
    }
    pub fn district_number(&self) -> u16 {
        self.province
            .as_ref()
            .map_or(self.inactive_context.0, |p| p.state.active)
    }
    pub fn capital_number(&self) -> u16 {
        self.province
            .as_ref()
            .map_or(self.inactive_context.1, |p| p.state.capital)
    }
    pub fn regional_city(&self, site: u16) -> Option<&City> {
        if site == self.district_number() {
            Some(self)
        } else {
            self.province.as_ref()?.others.get(&site)
        }
    }
    pub fn region_totals(&self) -> (usize, u64) {
        let mut totals = (1, self.settlement_population());
        if let Some(p) = &self.province {
            for c in p.others.values() {
                totals.0 += 1;
                totals.1 += c.settlement_population();
            }
            totals.1 += p
                .state
                .columns
                .values()
                .map(freight::Column::headcount)
                .sum::<u64>();
        }
        totals
    }
    pub fn enter_district(&mut self, site: u16) -> Result<(), String> {
        let size = self.region_size().ok_or("No region")?;
        if site >= size.side() * size.side() {
            return Err("Outside the region".into());
        }
        if site == self.district_number() {
            return Ok(());
        }
        if self.founding_arrival(site).is_some() {
            return Err("An expedition is on its way".into());
        }
        let terrain = self.survey(site).unwrap().terrain;
        let now = self.region_tick();
        let mut p = self.province.take().unwrap();
        let city = p.others.remove(&site).unwrap_or_else(|| {
            let mut c = City::new_game(self.world.seed, self.capacity);
            c.civic = self.civic;
            c.inactive_context = (site, p.state.capital);
            c.world.landform = terrain;
            c.world.independent = self.world.independent;
            c.world.family_plots = self.world.family_plots;
            c.world.economy.all_peoples = self.world.economy.all_peoples;
            c.start_residential_growth();
            // Start a new local ledger this morning. Never invent economic
            // history for empty land or charge a late town for prior years.
            p.state.epochs.insert(site, now - now % 720);
            for _ in 0..now % 720 {
                c.step();
            }
            c
        });
        let mut prev = std::mem::replace(self, city);
        prev.inactive_context = (p.state.active, p.state.capital);
        self.inactive_context = (0, 0);
        prev.undo.clear();
        prev.redo.clear();
        p.others.insert(p.state.active, prev);
        p.state.active = site;
        self.province = Some(p);
        Ok(())
    }
    pub(super) fn write_province(&self, out: &mut Vec<u8>) -> Result<(), serde_json::Error> {
        if let Some(p) = &self.province {
            serde_json::to_writer(
                out,
                &Archive {
                    atlas: &p.state,
                    town: &self.world,
                    others: p.others.iter().map(|(&k, v)| (k, &v.world)).collect(),
                },
            )
        } else {
            serde_json::to_writer(out, &self.world)
        }
    }
    pub(super) fn restore_province(&mut self, bytes: &[u8]) -> Result<(), String> {
        if !bytes.starts_with(b"{\"atlas\":") {
            return self
                .restore_world(serde_json::from_slice(bytes).map_err(|_| "Unreadable map")?);
        }
        let Archive {
            atlas,
            town,
            others,
        }: Archive<World> = serde_json::from_slice(bytes).map_err(|_| "Unreadable region")?;
        let count = atlas.size.side().pow(2);
        let now = atlas
            .epochs
            .get(&atlas.active)
            .and_then(|e| e.checked_add(town.ticks))
            .ok_or("Missing district epoch")?;
        if now > u64::MAX / 2
            || !atlas.valid_loads(now)
            || !atlas.valid_wards()
            || atlas.names.iter().any(|(k, name)| {
                !atlas.epochs.contains_key(k)
                    || atlas.wards.contains_key(k)
                    || !frontier::valid_name(name)
            })
            || !atlas.chronicle.valid()
            || others.values().any(|w| w.independent != town.independent)
            || atlas.epochs.len() != others.len() + 1
            || atlas.epochs.values().any(|n| n % 720 != 0)
            || atlas.active >= count
            || others.contains_key(&atlas.active)
            || (atlas.capital != atlas.active && !others.contains_key(&atlas.capital))
            || others.iter().any(|(&k, w)| {
                k >= count || atlas.epochs.get(&k).and_then(|e| e.checked_add(w.ticks)) != Some(now)
            })
        {
            return Err("Invalid district registry".into());
        }
        let decode = |w| -> Result<City, String> {
            let mut c = City::new(self.world.seed, self.capacity);
            c.civic = self.civic;
            c.restore_world(w)?;
            Ok(c)
        };
        let mut next = decode(town)?;
        let mut districts = BTreeMap::new();
        for (k, w) in others {
            let mut city = decode(w).map_err(|e| format!("District {k}: {e}"))?;
            city.inactive_context = (k, atlas.capital);
            districts.insert(k, city);
        }
        next.province = Some(Box::new(Province {
            state: atlas,
            others: districts,
        }));
        if !next.columns_valid() {
            return Err("Invalid founding party".into());
        }
        if !next.crew_matches() {
            return Err("Regional vehicle manifest does not match residents".into());
        }
        *self = next;
        Ok(())
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Survey {
    pub terrain: Landform,
    pub name: String,
}
/// Position in metres from the regional origin to the centre of a tile.
pub fn centre_m(size: Extent, site: u16, id: Id) -> Option<[f64; 2]> {
    let (x, z, _) = size.global(site, id)?;
    Some([x, z].map(|i| (f64::from(i) + 0.5) * f64::from(DISTRICT_METRES) / f64::from(SIDE)))
}
impl City {
    pub fn district_terrain(&self, site: u16) -> Option<Landform> {
        let size = self.region_size()?;
        let n = size.side();
        if site >= n * n {
            return None;
        }
        let x = f32::from(site % n);
        let z = f32::from(site / n);
        let seed = if self.region_independent() {
            (self.world.seed % 65521) as f32 * 0.013
        } else {
            self.world.seed as f32
        };
        let ridge = (x * 0.42 + seed).sin() + (z * 0.55).cos() + 0.38 * (x * 1.5 + z).cos();
        let water = (x - f32::from(n) * 0.43 - 2.2 * (z * 0.38 + seed).sin()).abs();
        let terrain = self
            .regional_city(site)
            .map(|c| c.world.landform)
            .unwrap_or(if water < 1.1 || ridge < -1.38 {
                Landform::Lowlands
            } else if ridge > 0.83 {
                Landform::Ridges
            } else {
                Landform::Vale
            });
        Some(terrain)
    }
    pub fn survey(&self, site: u16) -> Option<Survey> {
        let terrain = self.district_terrain(site)?;
        let first = [
            "North", "Hazel", "White", "Elder", "Grey", "Raven", "Gold", "Ash", "Red", "Stone",
            "Fox", "Iron", "Pine", "Green", "West", "Sun",
        ];
        let end = match terrain {
            Landform::Lowlands => ["port", "ford", "water", "mere"],
            Landform::Ridges => ["peak", "hold", "stone", "crest"],
            Landform::Vale => ["field", "wood", "brook", "vale"],
        };
        let hash = u32::from(site).wrapping_mul(0x9e3779b9) ^ self.world.seed;
        let state = &self.province.as_ref()?.state;
        let name = if let Some(name) = state.names.get(&state.root(site)) {
            name.clone()
        } else if site == self.capital_number() {
            "Alder Vale".into()
        } else {
            format!(
                "{}{}   {}",
                first[(hash % 16) as usize],
                end[(hash >> 24) as usize % 4],
                site + 1
            )
        };
        Some(Survey { terrain, name })
    }
}
#[test]
fn regional_metres_and_district_terrain() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.open_province(Extent::Kingdom);
    let left = centre_m(Extent::Kingdom, 0, 123).unwrap();
    let right = centre_m(Extent::Kingdom, 1, 0).unwrap();
    assert!((right[0] - left[0] - 640. / 124.).abs() < 1e-9);
    for terrain in [Landform::Vale, Landform::Ridges, Landform::Lowlands] {
        let i = (0..400)
            .find(|&i| c.survey(i).unwrap().terrain == terrain)
            .unwrap();
        c.enter_district(i).unwrap();
        assert_eq!(c.world.landform, terrain);
    }
    assert!(c.survey(400).is_none());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_and_seams() {
        for size in Extent::ALL {
            let width = u32::from(size.side()) * u32::from(SIDE);
            for l in 0..4 {
                for x in [0, 123, 124, width - 1] {
                    for y in [0, 123, 124, width - 1] {
                        let (s, p) = size.address(x, y, l).unwrap();
                        assert_eq!(size.global(s, p), Some((x, y, l)));
                    }
                }
            }
            assert!(size.address(width, 0, 0).is_none());
        }
    }
    #[test]
    fn live_districts_share_time_and_roundtrip() -> Result<(), String> {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.open_province(Extent::Kingdom);
        let capital = city.capital_number();
        let a = tile(44, 46).unwrap();
        city.author(creator::Action::Village, a, a)?;
        for _ in 0..850 {
            city.step();
        }
        city.enter_district(399)?;
        assert!(city.world.lots.is_empty());
        city.author(creator::Action::Village, a, a)?;
        for _ in 0..120 {
            city.step();
        }
        assert_eq!(city.regional_city(capital).unwrap().world.ticks, 970);
        assert!(city.region_totals().1 > u64::from(city.total.people));
        let data = city.encode()?;
        let mut copy = City::new_game(46, city.capacity);
        copy.restore(&data)?;
        assert!(copy.encode()? == data);
        copy.enter_district(capital)?;
        copy.enter_district(399)?;
        assert!(copy.encode()? == data);
        assert!(copy.enter_district(400).is_err());
        assert!(connected::Realm::create(1).add(copy, None).is_err());
        Ok(())
    }
}

/// Measure the extra wall time for the neighbours and border work, keeping the
/// observed settlement and its schedule fixed. Timings are evidence, not gates.
#[test]
fn profile_linked_districts() -> Result<(), String> {
    let seed = City::neighborhood_match([36, 12, 16, 30, 24])?;
    for neighbours in [0u16, 1, 6] {
        let mut c = seed.clone();
        c.open_province(Extent::Kingdom);
        let p = c.province.as_mut().unwrap();
        for i in 0..neighbours {
            p.state.epochs.insert(i, 0);
            p.others.insert(i, seed.clone());
        }
        let mut samples = Vec::new();
        for _ in 0..60 {
            let start = std::time::Instant::now();
            c.step();
            samples.push(start.elapsed().as_nanos());
        }
        samples.sort_unstable();
        for i in 0..neighbours {
            let town = c.regional_city(i).unwrap();
            assert_eq!(town.world.ticks, c.world.ticks);
            assert!(town.world.economy.conserved());
        }
        assert!(c.world.economy.conserved());
        eprintln!(
            "neighbours={neighbours} population={} tick_ns median={} p95={}",
            c.region_totals().1,
            samples[29],
            samples[56]
        );
    }
    Ok(())
}
