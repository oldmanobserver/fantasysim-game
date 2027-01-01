//! Read-only operating facts. Keep the account, inventory and crew scoped
//! to the selected premise, even on a plot with other leased units.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn rows(g: &Meadow, id: Id) -> Vec<Row> {
    let c = &g.city;
    let w = &c.world;
    let mut out = Vec::new();
    if w.services.sites.contains_key(&id) {
        out.extend(c.service_lines(id).into_iter().map(Row::text));
        if c.sport_at(id).is_some() {
            out.extend(c.venue_lines(id).into_iter().map(Row::text));
        }
    } else if w.castle.estates.contains_key(&id) {
        out.extend(c.estate_info(id).into_iter().map(Row::text));
    } else if let Some(lot) = w.lots.get(&id) {
        if c.door(id).is_none() {
            out.push(Row::text("Reconnect a road at the entrance"));
        }
        if !lot.built() {
            out.push(Row::text(format!("Construction   {} / 6", lot.progress)));
            if w.economy.production.waiting_for_materials(id) {
                out.push(Row::text("Builder needs boards, clay or stone"));
            }
            out.extend(c.investment_report(id).into_iter().map(Row::text));
        } else {
            match lot.kind {
                Homes => {
                    out.push(Row::text(c.sleeping_plan(id)));
                    if c.family(id).0 > 0 {
                        out.push(Row::text(c.food_status(id)));
                    }
                    let meals = w.economy.stock.get(&id).copied().unwrap_or_default();
                    out.push(Row::text(format!("Meals in storage   {meals}")));
                }
                Commerce | Farms | Industry => firm(c, id, lot.kind, &mut out),
                School | Clinic => {
                    if !c.staffed(id) {
                        out.push(Row::text("No worker assigned"));
                    }
                    out.push(Row::text(format!(
                        "Service capacity   {}",
                        c.civic_capacity(id)
                    )));
                    out.extend(
                        c.building_places(id)
                            .into_iter()
                            .map(|(label, n)| Row::text(format!("{label}   {n}"))),
                    );
                }
                _ => {}
            }
        }
    }
    for (other, detail) in routes(c, id) {
        if root(c, other).is_some() {
            out.push(Row::site(
                format!("{detail} {}", c.street_address(other)),
                other,
            ));
        } else {
            out.push(Row::text(format!("{detail} former site #{other}")));
        }
    }
    let statement = c.unit_statement(id);
    if !statement.is_empty() {
        out.push(Row::heading("Accounts"));
        out.extend(statement.into_iter().map(Row::text));
        out.push(Row::link("Credit and ownership", Button::Tray(10)));
        out.push(Row::link("Leases by floor", Button::Tray(39)));
    }
    supplies(c, id, &mut out);
    if w.lots
        .get(&id)
        .is_some_and(|lot| lot.kind == Commerce && lot.built())
    {
        out.push(Row::heading("Venue totals and seating"));
        out.extend(c.venue_lines(id).into_iter().skip(5).map(Row::text));
    }
    if out.is_empty() {
        out.push(Row::text("No operating records for this site"));
    }
    out
}

fn firm(c: &City, id: Id, kind: Use, out: &mut Vec<Row>) {
    let w = &c.world;
    let e = &w.economy;
    let site = c.premises(id);
    if !w.society.open(id) {
        out.push(Row::text("Strike in progress"));
    } else if site.closed {
        out.push(Row::text("Closed   Check the enterprise report"));
    }
    let crew = e.residents.values().filter(|r| r.job == Some(id)).count();
    let funded = c.job_limit(id);
    if crew == 0 {
        out.push(Row::text("No worker assigned"));
    } else if crew < funded && !site.closed {
        out.push(Row::text(format!("Unfilled posts   {}", funded - crew)));
    }
    out.push(Row::text(format!(
        "Assigned {crew}   Funded {funded}   Posts {}",
        c.work_posts(id)
    )));
    if !w.enterprises.hiring && c.work_posts(id) > 1 {
        out.push(Row::text("Town hiring limits each firm to one worker"));
    }
    if let Some(home) = w.banking.firm_equity(id) {
        match home {
            Some(h) => out.push(Row::site(format!("Owner   {}", c.street_address(h)), h)),
            None => out.push(Row::text("Owned by the Treasury")),
        }
    } else if w.finance.firms.contains_key(&id) {
        out.push(Row::text("Owned by a private syndicate"));
    }
    if site.cooperative {
        out.push(Row::text("Local cooperative"));
    }
    out.push(Row::link("Enterprise report and hiring", Button::Tray(24)));
    if kind == Commerce {
        let stock = e.stock.get(&id).copied().unwrap_or_default();
        if stock == 0 {
            out.push(Row::text("No grocery portions left"));
        } else {
            out.push(Row::text(format!("Groceries   {stock} portions")));
        }
    }
    out.push(Row::text(c.output_line(id)));
    if let Some(farm) = e.production.farms.get(&id) {
        out.push(Row::text(format!(
            "Fields {}   Pasture {}   Barn {}",
            farm.fields, farm.pasture, farm.barn
        )));
        let herd = e.production.herds.get(&id).map_or(0, Vec::len);
        if herd > 0 {
            out.push(Row::text(format!(
                "Animals {herd}   Draft horses ready {}",
                e.production.spare_horses(id)
            )));
            if let Some(days) = e.production.feed_days(id) {
                out.push(Row::text(format!("Feed remaining   {days} days")));
            }
        }
    }
}

fn routes(c: &City, id: Id) -> Vec<(Id, String)> {
    c.world
        .economy
        .deliveries
        .values()
        .filter_map(|d| {
            let (other, direction) = if d.market == id {
                (d.farm, "from")
            } else if d.farm == id {
                (d.market, "to")
            } else {
                return None;
            };
            let state = if d.blocked {
                "Blocked"
            } else if d.picked {
                "In transit"
            } else {
                "Awaiting pickup"
            };
            Some((other, format!("{state}   {} meals {direction}", d.cargo)))
        })
        .collect()
}

fn supplies(c: &City, id: Id, out: &mut Vec<Row>) {
    let detail = c.production_summary(id);
    if !detail.is_empty() {
        out.push(Row::heading("Production update"));
        out.push(Row::text(detail));
    }
    let p = &c.world.economy.production;
    let mut goods = BTreeMap::new();
    for lot in p.available_lots().filter(|l| l.place == id) {
        *goods.entry(lot.good).or_insert(0u64) += u64::from(lot.units);
    }
    if !goods.is_empty() {
        out.push(Row::heading("Unreserved stock on site"));
        for (good, n) in goods {
            out.push(Row::text(format!("{good:?}   {n}")));
        }
    }
    if let Some(line) = p.latest_batch(id) {
        out.push(Row::heading("Last batch and inputs"));
        out.push(Row::text(line));
    }
    let suppliers: BTreeSet<_> = p
        .supplier_sites(id)
        .filter(|&other| other != id && c.world.plots.contains_key(&other))
        .collect();
    if !suppliers.is_empty() {
        out.push(Row::heading("Recent suppliers"));
        for supplier in suppliers {
            let name = buildings::business(c, supplier)
                .unwrap_or_else(|| c.site_label(supplier).to_owned());
            out.push(Row::site(
                format!("{name}   {}", c.street_address(supplier)),
                supplier,
            ));
        }
    }
    let history = c.supplier_history(id);
    if !history.is_empty() {
        out.push(Row::heading("Supplier payments"));
        out.extend(history.into_iter().map(Row::text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspector_traces_blocked_food_both_ways_without_mutating_the_town() {
        let mut c = neighborhood(46, [36, 12, 16, 30, 24]);
        c.run_to_cut();
        let d = c.world.economy.deliveries.values_mut().next().unwrap();
        d.blocked = true;
        let (farm, shop) = (d.farm, d.market);
        let g = Meadow::from_city(c);
        let before = g.city.world.clone();
        for (site, other, direction) in [(farm, shop, "to"), (shop, farm, "from")] {
            assert!(routes(&g.city, site)
                .iter()
                .any(|(target, text)| *target == other
                    && text.starts_with("Blocked")
                    && text.ends_with(direction)));
            let report = rows(&g, site);
            assert!(report.iter().any(|row| row.label.starts_with("Blocked")
                && row.action == Some(Button::InspectSite(Action::Site(other)))));
        }
        assert_eq!(g.city.world, before);
    }
}
