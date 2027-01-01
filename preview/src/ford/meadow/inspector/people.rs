//! Local IDs alone are safe for the journal, map and camera. Visiting residents
//! retain their own town's ID and must never resolve to a local namesake.
use super::*;
use std::collections::BTreeSet;

#[derive(Default)]
struct Guests {
    here: Vec<u64>,
    incoming: Vec<u64>,
    delayed: Vec<u64>,
    couriers: Vec<u64>,
    players: Vec<u64>,
}

pub(super) fn present(city: &City, id: Id) -> usize {
    guests(city, id).here.len()
}
fn guests(city: &City, id: Id) -> Guests {
    let mut roster = Guests::default();
    let gate = city.service_road(id).or_else(|| city.door(id));
    let lot = city.world.lots.get(&id).map(|l| l.kind);
    let players = city.active_players();
    let present: BTreeSet<_> = city.venue_guests(id).collect();
    for (&who, r) in &city.world.economy.residents {
        if let Some(&(field, _)) = players.get(&who) {
            if field == id {
                roster.players.push(who);
            }
            continue;
        }
        if r.target != Some(id) || city.riding(who) {
            continue;
        }
        // A homeward shopping trip is not a customer or delivery at home.
        if r.basket > 0 || r.home == id && r.shopping {
            continue;
        }
        if !r.shopping && !r.leisure && city.carrying_line(who).is_some() {
            roster.couriers.push(who);
            continue;
        }
        let visiting = r.shopping
            || r.leisure
            || city.civic_guest(who, id)
            || (lot == Some(Homes) && r.home != id)
            || (lot == Some(School) && r.job.is_none());
        if !visiting {
            continue;
        }
        if r.blocked {
            roster.delayed.push(who);
        } else if present.contains(&who) || (!r.leisure && gate == Some(r.at) && r.at == r.next) {
            roster.here.push(who);
        } else {
            roster.incoming.push(who);
        }
    }
    roster
}

fn owner_home(city: &City, id: Id) -> Option<Id> {
    if city.world.lots.get(&id).is_some_and(|l| l.kind == Homes) {
        city.world.lineage.owner(id).map(|_| id)
    } else {
        city.world.banking.firm_equity(id).flatten()
    }
}

fn staff(city: &City, id: Id) -> Vec<u64> {
    let world = &city.world;
    if let Some(service) = world.services.sites.get(&id) {
        return service
            .crew()
            .iter()
            .copied()
            .filter(|who| world.economy.residents.contains_key(who))
            .collect();
    }
    let estate = world.castle.estates.contains_key(&id);
    world
        .economy
        .residents
        .iter()
        .filter_map(|(&who, r)| {
            (r.job == Some(id) || (estate && city.workplace_site(who) == Some(id))).then_some(who)
        })
        .collect()
}

pub(super) fn related(g: &Meadow, id: Id) -> Vec<(u64, &'static str)> {
    let city = &g.city;
    let residents = &city.world.economy.residents;
    let visitors = guests(city, id);
    let mut seen = BTreeSet::new();
    let mut list = Vec::new();
    let mut add = |who, role| {
        if residents.contains_key(&who) && seen.insert(who) {
            list.push((who, role));
        }
    };
    if let Some(who) = owner_home(city, id).and_then(|home| city.world.lineage.owner(home)) {
        add(who, "Owner");
    }
    for (ids, role) in [
        (visitors.delayed, "Blocked"),
        (visitors.couriers, "Delivery"),
        (visitors.players, "Player"),
        (visitors.here, "Guest"),
        (visitors.incoming, "Incoming"),
        (staff(city, id), "Staff"),
    ] {
        for who in ids {
            add(
                who,
                if residents[&who].blocked {
                    "Blocked"
                } else {
                    role
                },
            );
        }
    }
    for (&who, r) in residents {
        if r.home == id {
            add(who, "Resident");
        }
    }
    list
}

fn person(city: &City, who: u64) -> Row {
    Row::person(
        format!("{}  /  {}", city.resident_name(who), city.daily_action(who)),
        who,
    )
}

fn people(city: &City, id: Id, out: &mut Vec<Row>) {
    let w = &city.world;
    let locals = &w.economy.residents;
    if let Some(home) = owner_home(city, id) {
        if home != id {
            out.push(Row::site(
                format!("Owner household  /  {}", city.street_address(home)),
                home,
            ));
        }
        if let Some(who) = w.lineage.owner(home) {
            let role = if home == id {
                "Title holder"
            } else {
                "Household deed"
            };
            if locals.contains_key(&who) {
                out.push(Row::person(
                    format!("{role}  /  {}", city.resident_name(who)),
                    who,
                ));
            } else {
                out.push(Row::text(format!(
                    "{role}  /  {}",
                    lineage::Lineage::label(who)
                )));
            }
        }
    } else if w.banking.firm_equity(id) == Some(None) {
        out.push(Row::text("Owner  /  Treasury"));
    } else if w.finance.firms.contains_key(&id) {
        out.push(Row::text("Owner  /  Private syndicate"));
    }
    if w.lots.get(&id).is_some_and(|l| l.kind == Homes) {
        let family: Vec<_> = locals.iter().filter(|(_, r)| r.home == id).collect();
        out.push(Row::heading(format!("Residents  /  {}", family.len())));
        for (&who, _) in family {
            out.push(person(city, who));
            if let Some(job) = city.workplace_site(who) {
                out.push(Row::site(
                    format!("Work  /  {}", city.workplace_label(who)),
                    job,
                ));
            }
        }
        return;
    }
    let assigned = staff(city, id);
    let gate = city
        .service_road(id)
        .or_else(|| city.estate_road(id))
        .or_else(|| city.door(id));
    let on_site = assigned
        .iter()
        .filter(|&&who| {
            let r = &locals[&who];
            r.target == Some(id)
                && gate == Some(r.at)
                && r.next == r.at
                && !r.shopping
                && !r.leisure
                && !r.blocked
                && !city.riding(who)
        })
        .count();
    out.push(Row::heading(format!(
        "Staff  /  {} assigned   {on_site} on site",
        assigned.len()
    )));
    if w.lots
        .get(&id)
        .is_some_and(|l| l.built() && matches!(l.kind, Farms | Industry | Commerce))
    {
        let funded = city.job_limit(id);
        out.push(Row::text(format!(
            "Funded positions   {funded}     Vacancies   {}",
            funded.saturating_sub(assigned.len())
        )));
        if !w.enterprises.hiring {
            out.push(Row::text("Single hiring  /  One post per business"));
        }
    }
    for who in assigned {
        out.push(person(city, who));
        let address = city.street_address(locals[&who].home);
        let label = city.working_hours(who).map_or_else(
            || format!("Home  /  {address}"),
            |h| {
                format!(
                    "{:02}:{:02}-{:02}:{:02}   /   {address}",
                    h.start / 60,
                    h.start % 60,
                    h.end / 60,
                    h.end % 60
                )
            },
        );
        out.push(Row::site(label, locals[&who].home));
        if let Some(receipt) = city.wage_receipt(who) {
            out.push(Row::text(receipt));
        }
    }
}

fn visitors(city: &City, id: Id, out: &mut Vec<Row>) {
    let roster = guests(city, id);
    out.push(Row::heading(format!(
        "Local visitors here  /  {}",
        roster.here.len()
    )));
    out.extend(roster.here.into_iter().map(|who| person(city, who)));
    for (label, ids) in [
        ("On the way", roster.incoming),
        ("Blocked", roster.delayed),
        ("Competing", roster.players),
    ] {
        if ids.is_empty() {
            continue;
        }
        out.push(Row::heading(format!("{label}  /  {}", ids.len())));
        out.extend(ids.into_iter().map(|who| person(city, who)));
    }
    if !roster.couriers.is_empty() {
        out.push(Row::heading(format!(
            "Carriers  /  {}",
            roster.couriers.len()
        )));
        for who in roster.couriers {
            out.push(Row::person(city.resident_name(who), who));
            out.extend(city.carrying_line(who).map(Row::text));
        }
    }
    let host = city.district_number();
    let away = city
        .visiting_lineup(host, id)
        .into_iter()
        .map(|(town, who)| (town, who, "Competing"));
    let regional =
        city.regional_visitors()
            .into_iter()
            .filter_map(|(town, who, at, venue, purpose)| {
                (at == host && venue == id).then_some((town, who, purpose))
            });
    let mut heading = false;
    for (town, who, purpose) in regional.chain(away) {
        let Some(source) = city.regional_city(town) else {
            continue;
        };
        if !source.world.economy.residents.contains_key(&who) {
            continue;
        }
        if !heading {
            out.push(Row::heading("From other towns"));
            heading = true;
        }
        let name = source.resident_name(who);
        let place = city
            .town_name(town)
            .unwrap_or_else(|| format!("Map {}", town + 1));
        out.push(Row::text(format!("{name}  /  {place}  /  {purpose}")));
    }
    for (&farm, d) in &city.world.economy.deliveries {
        if farm != id && d.market != id {
            continue;
        }
        let state = if d.blocked {
            "Blocked"
        } else if d.picked {
            "En route"
        } else {
            "Awaiting pickup"
        };
        out.push(Row::link(
            format!("Follow delivery  /  {} portions  /  {state}", d.cargo),
            Button::Follow(Focus::Freight(farm)),
        ));
        let other = if id == farm { d.market } else { farm };
        out.push(Row::site(city.street_address(other), other));
    }
}

pub(super) fn rows(g: &Meadow, id: Id, show_visitors: bool) -> Vec<Row> {
    let mut out = Vec::new();
    if show_visitors {
        visitors(&g.city, id, &mut out);
    } else {
        people(&g.city, id, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guests_match_headcount_and_have_unique_local_links() -> Result<(), String> {
        let city = City::festival([36, 12, 16, 30, 24])?;
        let site = city
            .venue_ids()
            .into_iter()
            .max_by_key(|&id| city.venue_attendance(id))
            .unwrap();
        let expected: BTreeSet<_> = city.venue_guests(site).collect();
        assert!(expected.len() >= 10);
        let g = Meadow::from_city(city);
        let snapshot = g.city.encode()?;
        let ids: BTreeSet<_> = guests(&g.city, site).here.into_iter().collect();
        assert!(expected.is_subset(&ids));
        let links = related(&g, site);
        let unique: BTreeSet<_> = links.iter().map(|p| p.0).collect();
        assert_eq!(links.len(), unique.len());
        assert!(ids.is_subset(&unique));
        assert!(rows(&g, site, true).len() > expected.len());
        assert_eq!(snapshot, g.city.encode()?);
        Ok(())
    }

    #[test]
    fn roster_separates_jobs_incoming_and_returning_shoppers() -> Result<(), String> {
        let mut city = City::house_walk([36, 12, 16, 30, 24])?;
        let site = city.venue_ids()[0];
        let door = city.door(site).unwrap();
        let ids: Vec<_> = city
            .world
            .economy
            .residents
            .keys()
            .copied()
            .take(4)
            .collect();
        for &who in &ids {
            let r = city.world.economy.residents.get_mut(&who).unwrap();
            r.job = Some(site);
            r.shopping = false;
            r.leisure = false;
            r.blocked = false;
            r.basket = 0;
            r.target = Some(site);
            r.at = door;
            r.next = door;
        }
        let mut g = Meadow::from_city(city);
        let assigned = staff(&g.city, site);
        assert!(ids.iter().all(|id| assigned.contains(id)));
        assert!(rows(&g, site, false).len() > assigned.len());
        let who = ids[0];
        let r = g.city.world.economy.residents.get_mut(&who).unwrap();
        let home = r.home;
        r.shopping = true;
        r.next = home;
        assert!(guests(&g.city, site).incoming.contains(&who));
        let r = g.city.world.economy.residents.get_mut(&who).unwrap();
        r.blocked = true;
        assert!(guests(&g.city, site).delayed.contains(&who));
        let r = g.city.world.economy.residents.get_mut(&who).unwrap();
        r.blocked = false;
        r.basket = 1;
        r.target = Some(home);
        assert!(!guests(&g.city, site).incoming.contains(&who));
        assert!(!guests(&g.city, home).incoming.contains(&who));
        Ok(())
    }
}
