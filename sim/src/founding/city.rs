use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Home,
    Farm,
    Market,
    Pave,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Cottage",
            Self::Farm => "Farm",
            Self::Market => "Market",
            Self::Pave => "Road upgrade",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub kind: Kind,
    pub door: u8,
    pub phase: u8,
    pub held: u32,
    pub stone: bool,
    pub family: Option<u8>,
    pub worker: Option<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Household {
    pub home: Option<u8>,
    pub favorite: bool,
    pub meals: u32,
    pub members: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub tile: u8,
    pub units: u32,
    pub local: bool,
    pub loaded: bool,
    pub blocked: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct City {
    pub zones: BTreeMap<u8, Kind>,
    pub due: BTreeMap<u8, u64>,
    pub private_paid: u32,
    pub families: Vec<Household>,
    pub sites: BTreeMap<u8, Site>,
    pub spent: u32,
    pub income: u32,
    pub timber_used: u32,
    pub stone: u32,
    pub farm: u32,
    pub supplier: u32,
    pub stock: u32,
    pub shipment: Option<Delivery>,
    pub imports: u32,
    pub loads: u32,
    pub missed: u32,
    pub harvest: u32,
}
impl City {
    pub(super) fn new(pop: u8) -> Self {
        Self {
            families: (0..pop)
                .step_by(3)
                .map(|i| Household {
                    home: None,
                    favorite: false,
                    meals: 0,
                    members: (pop - i).min(3),
                })
                .collect(),
            supplier: 240,
            ..Default::default()
        }
    }
    pub fn held(&self) -> u32 {
        self.sites
            .iter()
            .filter(|(id, _)| !self.zones.contains_key(id))
            .map(|(_, s)| s.held)
            .sum()
    }
    pub fn site(&self, k: Kind) -> Option<&Site> {
        self.sites.values().find(|s| s.kind == k && s.phase == 2)
    }
    pub fn entrance(&self, f: u8) -> u8 {
        self.families[f as usize]
            .home
            .map_or(CAMP, |h| self.sites[&h].door)
    }
}
impl Town {
    pub fn available(&self) -> u32 {
        self.charter.crowns - self.charter.hold + self.city.income
            - self.city.spent
            - self.city.held()
    }
    pub fn staffed(&self, s: &Site) -> bool {
        s.worker
            .is_some_and(|i| self.path(self.city.entrance(i / 3), s.door).is_some())
    }
    fn distance(&self, a: u8, b: u8) -> Option<u32> {
        Some(
            self.path(a, b)?
                .iter()
                .skip(1)
                .map(|p| {
                    if self.roads[p].material == Surface::Dirt {
                        2
                    } else {
                        1
                    }
                })
                .sum(),
        )
    }
    fn applicant(&self, k: Kind, door: u8) -> Option<u8> {
        let mut bids = Vec::new();
        for (n, h) in self.city.families.iter().enumerate() {
            let f = n as u8;
            let Some(trip) = self.distance(self.city.entrance(f), door) else {
                continue;
            };
            if k == Kind::Home {
                if h.home.is_some() || self.city.sites.values().any(|s| s.family == Some(f)) {
                    continue;
                }
                let mut commute = 0;
                let mut income = 6 + f % 4;
                let mut feasible = true;
                for job in self
                    .city
                    .sites
                    .values()
                    .filter(|s| s.worker.is_some_and(|w| w / 3 == f))
                {
                    if let Some(cost) = self.distance(door, job.door) {
                        commute += cost;
                        income += 3
                    } else {
                        feasible = false
                    }
                }
                let rent = self.charter.works[0].div_ceil(6);
                if !feasible || u32::from(income) < rent {
                    continue;
                }
                let service = self
                    .city
                    .site(Kind::Market)
                    .and_then(|m| self.distance(door, m.door))
                    .unwrap_or(40);
                bids.push((trip + commute + service + rent * 10 / u32::from(income), f))
            } else {
                for i in 0..h.members.min(2) {
                    let w = f * 3 + i;
                    if w != 0 && !self.city.sites.values().any(|s| s.worker == Some(w)) {
                        bids.push((trip, w))
                    }
                }
            }
        }
        bids.into_iter().min().map(|(_, id)| id)
    }
    pub(super) fn city_order(&mut self, o: Order) -> Result<(), String> {
        use Order::*;
        match o {
            Paint(a, b, k) => self.paint(a, b, k)?,
            Automate => {
                for (&id, s) in &self.city.sites {
                    if s.phase < 2 {
                        self.city
                            .due
                            .entry(id)
                            .or_insert(self.tick + self.charter.phase_ticks);
                    }
                }
            }
            Trial100
                if self.history.is_empty()
                    && self.pending.is_empty()
                    && self.city.families.len() == 8 =>
            {
                self.city = City::new(100);
            }
            Favorite(i) => {
                let h = self
                    .city
                    .families
                    .get_mut(i as usize)
                    .ok_or("Unknown family")?;
                h.favorite = !h.favorite
            }
            Zone(id, k) => {
                if !allowed(id)
                    || matches!(id, CAMP | STORE | WELL)
                    || self.city.sites.contains_key(&id)
                {
                    return Err("Choose an unreserved meadow tile".into());
                }
                if matches!(k, Kind::Farm | Kind::Market)
                    && self.city.sites.values().any(|s| s.kind == k)
                {
                    return Err("Only one of each service in East Ford".into());
                }
                let door = if k == Kind::Pave {
                    if !self
                        .roads
                        .get(&id)
                        .is_some_and(|r| r.material == Surface::Dirt)
                        || self.path(CAMP, id).is_none()
                    {
                        return Err("Choose connected dirt road".into());
                    }
                    id
                } else {
                    if self.roads.contains_key(&id) {
                        return Err("Choose a vacant lot beside the road".into());
                    }
                    neighbors(id)
                        .filter(|&p| p != WELL)
                        .filter_map(|p| self.distance(CAMP, p).map(|d| (d, p)))
                        .min()
                        .ok_or("Build beside an open route to camp")?
                        .1
                };
                let held = self.charter.works[k as usize];
                if !self.city.zones.contains_key(&id) && held > self.available() {
                    return Err("Insufficient free crowns".into());
                }
                if self.city.timber_used
                    + self.city.sites.values().filter(|s| s.phase == 0).count() as u32
                    >= 24
                {
                    return Err("No spare timber".into());
                }
                let family = if k == Kind::Home {
                    Some(self.applicant(k, door).ok_or("No eligible household")?)
                } else {
                    None
                };
                self.city.sites.insert(
                    id,
                    Site {
                        kind: k,
                        door,
                        phase: 0,
                        held,
                        stone: false,
                        family,
                        worker: None,
                    },
                );
            }
            Approve(id) => {
                let s = self
                    .city
                    .sites
                    .get(&id)
                    .ok_or("Select a work order")?
                    .clone();
                if s.phase >= 2 {
                    return Err("Already open".into());
                }
                if self.path(CAMP, s.door).is_none() {
                    return Err("Restore road access before approval".into());
                }
                let site = self.city.sites.get_mut(&id).unwrap();
                if s.phase == 0 {
                    let cost = s.held / 2;
                    if self.city.zones.contains_key(&id) {
                        self.city.private_paid += cost
                    } else {
                        self.city.spent += cost
                    }
                    site.held -= cost;
                    site.phase = 1;
                    site.stone = true;
                    self.city.timber_used += 1;
                } else {
                    self.city.due.remove(&id);
                    if self.city.zones.contains_key(&id) {
                        self.city.private_paid += s.held
                    } else {
                        self.city.spent += s.held
                    }
                    site.held = 0;
                    site.phase = 2;
                    if site.stone {
                        self.city.stone += 1;
                        site.stone = false
                    }
                    if let Some(f) = s.family {
                        self.city.families[f as usize].home = Some(id)
                    }
                    if s.kind == Kind::Pave {
                        self.roads.get_mut(&id).unwrap().material = Surface::Cobble;
                        self.city.sites.remove(&id);
                    }
                }
            }
            Sell(id) => {
                let site = self.city.sites.get_mut(&id).ok_or("No site")?;
                if !site.stone || self.city.zones.contains_key(&id) {
                    return Err("No stone to sell".into());
                }
                site.stone = false;
                self.city.income += 4;
            }
            Cancel(id) => {
                let s = self.city.sites.get(&id).ok_or("No works here")?;
                if s.phase == 2 {
                    return Err("Building already open".into());
                }
                self.city.stone += u32::from(s.stone);
                self.city.sites.remove(&id);
                self.city.due.remove(&id);
                self.city.zones.remove(&id);
            }
            _ => return Err("Invalid city command".into()),
        }
        Ok(())
    }
    pub(super) fn city_tick(&mut self) {
        for k in [Kind::Farm, Kind::Market] {
            if let Some(s) = self.city.site(k) {
                if s.worker.is_none() {
                    let w = self.applicant(k, s.door);
                    self.city
                        .sites
                        .values_mut()
                        .find(|s| s.kind == k)
                        .unwrap()
                        .worker = w;
                }
            }
        }
        if self.tick % DAY == 40 && self.city.site(Kind::Farm).is_some_and(|s| self.staffed(s)) {
            self.city.farm += 30;
            self.city.harvest += 30
        }
        let market = self
            .city
            .site(Kind::Market)
            .filter(|s| self.staffed(s))
            .map(|s| s.door);
        if let Some(door) = market {
            if self.city.shipment.is_none() && self.city.stock < 24 {
                let local = self.city.farm > 0;
                let src = if local {
                    self.city.site(Kind::Farm).unwrap().door
                } else {
                    STORE
                };
                let units = if local {
                    self.city.farm
                } else {
                    self.city.supplier
                }
                .min(30);
                if units > 0 && self.path(src, door).is_some() {
                    self.city.shipment = Some(Delivery {
                        tile: src,
                        units,
                        local,
                        loaded: false,
                        blocked: false,
                    });
                }
            } else if let Some(mut d) = self.city.shipment.take() {
                d.blocked = false;
                if !d.loaded {
                    if d.local {
                        self.city.farm -= d.units
                    } else {
                        self.city.supplier -= d.units
                    }
                    d.loaded = true;
                } else if let Some(path) = self.path(d.tile, door) {
                    d.tile = *path.get(1).unwrap_or(&door)
                } else {
                    d.blocked = true
                }
                if d.tile == door {
                    self.city.stock += d.units;
                    self.city.loads += 1;
                    if !d.local {
                        self.city.imports += d.units
                    }
                } else {
                    self.city.shipment = Some(d)
                }
            }
        } else if let Some(d) = self.city.shipment.as_mut() {
            d.blocked = true
        }
        if self.tick.is_multiple_of(DAY) {
            self.city.missed = 0;
            for i in 0..self.city.families.len() {
                let n = u32::from(self.city.families[i].members);
                let home = self.city.entrance(i as u8);
                if self.city.stock >= n && market.is_some_and(|m| self.path(home, m).is_some()) {
                    self.city.stock -= n;
                    self.city.families[i].meals += n;
                } else if home == CAMP || self.path(home, CAMP).is_some() {
                    self.city.missed += n.saturating_sub(self.food);
                    self.food = self.food.saturating_sub(n);
                } else {
                    self.city.missed += n
                }
            }
        }
    }
}
