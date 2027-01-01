//! Current town only. Keep historical producers separate from available stock.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Metrics {
    pub(super) visitors: Option<u32>,
    pub(super) staff: Option<u32>,
    pub(super) capacity: Option<u32>,
    pub(super) utilization: Option<u32>,
    pub(super) status: String,
    pub(super) problems: bool,
    pub(super) production: String,
    pub(super) inventory: String,
    pub(super) owner_label: String,
    pub(super) owners: Vec<u64>,
    pub(super) employees: Vec<u64>,
    pub(super) suppliers: Vec<Id>,
}

impl Metrics {
    fn usage(&mut self, capacity: u32, used: u32) {
        self.capacity = Some(capacity);
        self.utilization = used.saturating_mul(100).checked_div(capacity);
    }
    fn flag(&mut self, label: &str) {
        self.problems = true;
        self.status = label.to_owned();
    }
    fn crew(&mut self, required: u32) -> u32 {
        let count = self.employees.len() as u32;
        self.staff = Some(count);
        if count == 0 && required > 0 {
            self.flag("Unstaffed");
        } else if count < required {
            self.flag("Understaffed");
        } else {
            self.status = "Staffed".into();
        }
        count
    }
    fn deed(&mut self, city: &City, home: Id) {
        let w = &city.world;
        self.owner_label = city.street_address(home);
        if let Some(who) = w.lineage.owner(home) {
            // Later generations may have an archival title without a live journal.
            if w.economy.residents.contains_key(&who) {
                self.owners.push(who);
                self.owner_label = city.resident_name(who);
            } else {
                self.owner_label = format!(
                    "Deed {} / {}",
                    lineage::Lineage::label(who),
                    self.owner_label
                );
            }
        }
    }
    fn property(&mut self, city: &City, id: Id, household: u32) {
        let w = &city.world;
        if let Some(s) = w.services.sites.get(&id) {
            if s.progress != 6 {
                self.status = "Under construction".into();
                return;
            }
            let goal = if s.staffing == 1 {
                1
            } else {
                s.kind.required()
            };
            self.crew(u32::from(goal));
            if s.kind.is_sport() {
                let guests = city.venue_attendance(id);
                self.visitors = Some(guests);
                self.usage(s.base_places(), guests);
            } else {
                self.usage(s.base_places(), s.served);
            }
            if let Some(reason) = city.service_blocker(id) {
                match reason {
                    "No local crew" if s.demand == 0 => {
                        self.status = "No local demand".into();
                        self.problems = false;
                    }
                    "Outside shift" | "No live fixture" | "Awaiting crew" => {
                        if !self.problems {
                            self.status = reason.into();
                        }
                    }
                    "No local crew" => self.flag("Unstaffed"),
                    _ => self.flag(reason),
                }
            }
            return;
        }
        if let Some(estate) = w.castle.estates.get(&id) {
            if !w.castle.parts.get(&id).is_some_and(|p| p.built) {
                self.status = "Under construction".into();
                return;
            }
            let posts = u32::from(estate.kind.size() / 2);
            let guards = self.crew(posts);
            self.usage(posts, guards);
            if city.estate_road(id).is_none() {
                self.flag("No road access");
            }
            return;
        }
        let Some(lot) = w.lots.get(&id) else { return };
        if matches!(lot.kind, Commerce | Farms | Industry) {
            match w.banking.firm_equity(id) {
                Some(Some(home)) => self.deed(city, home),
                Some(None) => self.owner_label = "Treasury".into(),
                None if w.finance.firms.contains_key(&id) => {
                    self.owner_label = "Private syndicate".into()
                }
                _ => {}
            }
        }
        if !lot.built() {
            self.status = "Under construction".into();
            if w.economy.production.waiting_for_materials(id) {
                self.flag("Under construction / needs materials");
            }
            return;
        }
        match lot.kind {
            Homes => {
                if w.lineage.owner(id).is_some() {
                    self.deed(city, id);
                }
                let beds = city.sleeping_spaces(id).0;
                self.usage(beds, household);
                self.status = if household == 0 { "Vacant" } else { "Occupied" }.into();
                if household > beds {
                    self.flag("Overcrowded");
                }
            }
            Clinic | School => {
                let assigned = self.crew(1);
                let capacity = city.civic_capacity(id);
                self.capacity = Some(capacity);
                if assigned > 0 && capacity == 0 {
                    self.flag("No service");
                }
            }
            Commerce | Farms | Industry => {
                let count = self.crew(city.job_limit(id) as u32);
                if lot.kind == Commerce {
                    let guests = city.venue_attendance(id);
                    self.visitors = Some(guests);
                    let places = city
                        .taproom(id)
                        .map_or_else(|| city.dining_seats(id).max(1), |t| t.capacity() as u32);
                    self.usage(places, guests);
                } else {
                    self.usage(city.work_posts(id) as u32, count);
                }
                if city.premises(id).closed || !w.society.open(id) {
                    self.flag("Closed");
                }
            }
            _ => {}
        }
        if city.door(id).is_none() {
            self.flag("No road access");
        }
    }
}

/// Build one index per list refresh. Count only assigned workers and real residents.
pub(super) fn all_metrics(city: &City) -> BTreeMap<Id, Metrics> {
    let economy = &city.world.economy;
    let p = &economy.production;
    let mut map: BTreeMap<_, _> = entries(city)
        .into_iter()
        .map(|e| (e.id, Metrics::default()))
        .collect();
    let mut households = BTreeMap::new();
    for (&who, r) in &economy.residents {
        *households.entry(r.home).or_insert(0) += 1;
        if let Some(job) = city.workplace_site(who).and_then(|site| map.get_mut(&site)) {
            job.employees.push(who);
        }
    }
    let mut output = BTreeMap::<Id, BTreeSet<String>>::new();
    let mut stock = BTreeMap::<Id, BTreeMap<String, u32>>::new();
    for lot in p.available_lots() {
        *stock
            .entry(lot.place)
            .or_default()
            .entry(format!("{:?}", lot.good))
            .or_default() += u32::from(lot.units);
    }
    for lot in p.lots.values() {
        output
            .entry(lot.origin)
            .or_default()
            .insert(format!("{:?}", lot.good));
    }
    for (&site, &count) in &economy.stock {
        if count > 0 {
            stock.entry(site).or_default().insert("Meals".into(), count);
        }
    }
    for (&site, herd) in &p.herds {
        for a in herd {
            *stock
                .entry(site)
                .or_default()
                .entry(format!("{:?}", a.species))
                .or_default() += 1;
        }
    }
    let ids: BTreeSet<_> = map.keys().copied().collect();
    for (&id, m) in &mut map {
        m.property(city, id, households.get(&id).copied().unwrap_or(0));
        if let Some(group) = stock.remove(&id) {
            m.inventory = group
                .into_iter()
                .map(|(name, n)| format!("{n} {name}"))
                .collect::<Vec<_>>()
                .join(", ");
        }
        let mut made = output.remove(&id).unwrap_or_default();
        for g in p
            .finished
            .get(&id)
            .copied()
            .into_iter()
            .chain(p.latest_output(id))
        {
            made.insert(format!("{g:?}"));
        }
        m.production = made.into_iter().collect::<Vec<_>>().join(", ");
        m.suppliers.extend(
            p.supplier_sites(id)
                .filter(|&other| other != id && ids.contains(&other)),
        );
    }
    for shipment in economy.deliveries.values() {
        if ids.contains(&shipment.farm) {
            if let Some(buyer) = map.get_mut(&shipment.market) {
                buyer.suppliers.push(shipment.farm);
            }
        }
        if shipment.blocked {
            for site in [shipment.farm, shipment.market] {
                if let Some(m) = map.get_mut(&site) {
                    m.flag("Blocked delivery");
                }
            }
        }
    }
    for m in map.values_mut() {
        m.suppliers.sort_unstable();
        m.suppliers.dedup();
    }
    map
}

#[cfg(test)]
pub(super) fn metrics(city: &City, id: Id) -> Metrics {
    all_metrics(city).remove(&id).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_supplier_staff_and_available_goods_are_town_local() {
        let mut city = neighborhood(46, [36, 12, 16, 30, 24]);
        city.run_to_cut();
        let shipment = city.world.economy.deliveries.values().next().unwrap();
        let (farm, shop) = (shipment.farm, shipment.market);
        let before = city.world.clone();
        let rows = all_metrics(&city);
        assert!(rows[&shop].suppliers.contains(&farm));
        assert_eq!(rows[&shop].visitors, Some(city.venue_attendance(shop)));
        assert_eq!(rows[&shop].staff, Some(rows[&shop].employees.len() as u32));
        for (&who, resident) in &city.world.economy.residents {
            if let Some(site) = city.workplace_site(who) {
                assert!(rows[&site].employees.contains(&who));
            }
            assert_eq!(rows[&resident.home].visitors, None);
        }
        assert_eq!(city.world, before);
        city.world
            .economy
            .deliveries
            .get_mut(&farm)
            .unwrap()
            .blocked = true;
        let blocked = metrics(&city, shop);
        assert!(blocked.problems);
        assert_eq!(blocked.status, "Blocked delivery");
        city.world.economy.stock.insert(shop, 93);
        assert!(metrics(&city, shop).inventory.contains("93 Meals"));
    }

    #[test]
    fn unavailable_capacity_is_not_zero_percent_use() {
        let mut m = Metrics::default();
        m.usage(0, 0);
        assert_eq!(m.utilization, None);
        m.usage(4, 1);
        assert_eq!(m.utilization, Some(25));
        m.usage(4, 5);
        assert_eq!(m.utilization, Some(125));
    }
}
