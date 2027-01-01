use super::*;
pub(super) fn title(n: u8) -> &'static str {
    match n {
        11 => "A street with a purpose",
        12 => "Land for a family",
        13 => "Moving day",
        14 => "Fields, shops and tools",
        15 => "From field to table",
        16 => "A resident's journal",
        17 => "Who lives here?",
        18 => "A working household",
        19 => "Room to grow",
        20 => "Roots and traditions",
        21 => "Upstairs and below",
        22 => "Care and learning",
        23 => "Who owns the shop?",
        24 => "An evening together",
        25 => "Keeping watch",
        26 => "From materials to tools",
        27 => "Supplies in reserve",
        28 => "Horse and harness",
        29 => "The public purse",
        30 => "When supplies run low",
        _ => unreachable!(),
    }
}
pub(super) fn lesson(g: &Meadow, n: u8, founder: Option<u64>) -> Lesson {
    let c = &g.city;
    let e = &c.world.economy;
    let make = |text: &str, hint: &str, evidence: String, done, visit| Lesson {
        title: title(n),
        text: text.into(),
        hint: hint.into(),
        evidence,
        done,
        visit,
    };
    match n {
        11 => {
            let roads = c.world.lots.values().filter(|l| l.kind.road()).count();
            let text = "Start a village street on flat ground. A family needs room beside the road for its home and a route to food.";
            let hint = if roads == 0 {
                "Choose Road, then Dirt. Drag a line of at least two tiles across clear ground."
            } else {
                "Extend a short stretch and leave open land alongside it for Homes."
            };
            let evidence = format!("{roads} road tiles");
            make(
                text,
                hint,
                evidence,
                c.world.lots.iter().any(|(&id, l)| {
                    l.kind.road()
                        && adjacent(id)
                            .any(|next| c.world.lots.get(&next).is_some_and(|lot| lot.kind.road()))
                }),
                None,
            )
        }
        12 => {
            let mut sites = 0;
            let mut linked = 0;
            let mut built = 0;
            for (&id, l) in &c.world.lots {
                if l.kind == Homes {
                    sites += 1;
                    if c.door(id).is_some() {
                        linked += 1;
                        if l.built() {
                            built += 1;
                        }
                    }
                }
            }
            let text = "Zone land for a household. Builders need time to finish a road-linked home before anyone can move in.";
            let hint = if sites == 0 {
                "Choose Zone and Homes. Drag beside the street, leaving space for a 2 by 3 plot."
            } else if linked == 0 {
                "Reconnect a road to the front of a home site."
            } else {
                "Resume and inspect a home site to check construction and access."
            };
            let evidence = format!("{sites} home sites / {linked} linked / {built} ready");
            make(text, hint, evidence, built > 0, Some(9))
        }
        13 => {
            let camp = c.world.camp.as_ref();
            let moved = camp.map_or(0, |k| {
                k.home
                    .moved
                    .keys()
                    .filter(|id| e.residents.contains_key(id))
                    .count()
            });
            let done = founder.map_or_else(
                || camp.map_or(!e.residents.is_empty(), |_| moved > 0),
                |id| e.residents.contains_key(&id),
            );
            let evidence = if let Some(id) = founder.filter(|_| done) {
                format!(
                    "{} / {}",
                    c.resident_name(id),
                    c.street_address(e.residents[&id].home)
                )
            } else if let Some(k) = camp {
                let next = k.people.values().next().map_or(0, |first| {
                    k.people
                        .values()
                        .filter(|p| p.family == first.family)
                        .count()
                });
                if next == 0 {
                    format!("{moved} settlers housed / camp empty")
                } else {
                    format!("{moved} settlers housed / next family needs {next} places")
                }
            } else {
                format!("{} residents", e.residents.len())
            };
            let hint = if done {
                "Inspect the new home. Look for familiar names on the household list."
            } else if camp.is_none() {
                "Zone Homes along a road. Allow arrivals in the district, then resume and watch for the first household."
            } else if camp.is_some_and(|k| k.village.loan.is_some()) {
                "Wait for the borrowed horse to return before a family can move."
            } else {
                "Zone Homes by a road. Make room for the whole family, allow their ancestry and unload all cargo before the last family leaves."
            };
            let text = if camp.is_none() {
                "Watch for arrivals. Inspect an occupied home and check the names on the household list."
            } else {
                "Follow the move from camp into town. Families move together, in order. Look for your first settler among the new residents."
            };
            make(text, hint, evidence, done, Some(13))
        }
        14 => {
            let [farms, shops, mills, ..] = c.total.staffed;
            let hint = if farms == 0 {
                "Zone Farms on good land along the road. Keep a route open to workers."
            } else if shops == 0 {
                "Zone Commerce on the same road network so shops can receive deliveries."
            } else if mills == 0 {
                "Zone Industry for a workshop. An empty workplace may need more working adults."
            } else {
                "Inspect each workplace to see who works there and when."
            };
            let text = "Build a local economy. Farmers raise food, shops supply families and workshops make tools. Staff all three.";
            let evidence = format!("Staffed farms {farms} / shops {shops} / workshops {mills}");
            make(
                text,
                hint,
                evidence,
                farms > 0 && shops > 0 && mills > 0,
                Some(4),
            )
        }
        15 => {
            let blocked = e.deliveries.values().filter(|d| d.blocked).count();
            let hint = if blocked > 0 {
                "Restore the road between farm and shop. A blocked delivery cannot reach the counter."
            } else if e.produced == 0 {
                "Check the farm has staff, then resume through a work shift."
            } else {
                "Connect the staffed farm and shop by road. Resume and watch for a delivery, then inspect a home's meals."
            };
            let text = "Trace the first food delivery. Farmers put food into stock. A carrier takes it to market, where shoppers can buy it for their families.";
            let evidence = format!(
                "Produced {} / received {} / blocked {blocked}",
                e.produced, e.received
            );
            make(
                text,
                hint,
                evidence,
                e.produced > 0 && e.receipts > 0 && e.received > 0,
                Some(2),
            )
        }
        16 => {
            let reader = (g.tray == 12)
                .then(|| c.journal_id(g.selected, g.resident_index))
                .flatten();
            let target = reader
                .or_else(|| founder.filter(|id| e.residents.contains_key(id)))
                .or_else(|| e.residents.keys().next().copied());
            let evidence = target.map_or_else(
                || "No settled residents yet".into(),
                |id| format!("{} / {}", c.resident_name(id), c.resident_stage(id)),
            );
            let text = "A resident's journal connects a name to a life. Open one and compare the day's events with what you see on the street.";
            let hint = "Inspect an occupied home, choose a name and open Read journal. Keep the journal open to check this step.";
            make(text, hint, evidence, reader.is_some(), Some(10))
        }
        17 | 19 | 20 => {
            let selected = g.selected.map(|s| c.root(s));
            let Some((&pid, person)) = e.residents.iter().find(|(_, r)| Some(r.home) == selected)
            else {
                let text = match n {
                    17 => "Find a household and compare stages of life.",
                    19 => "Check the sleeping space available to a family.",
                    _ => "Compare a household's ancestry with local rules.",
                };
                let hint = "Choose Inspect and select an occupied home.";
                let evidence = format!("{} occupied households", c.total.households);
                return make(
                    text,
                    hint,
                    evidence,
                    false,
                    Some(if n == 20 { 10 } else { 9 }),
                );
            };
            let home = person.home;
            let members = e.residents.iter().filter(|(_, r)| r.home == home);
            let count = members.clone().count();
            match n {
                17 => {
                    let children = members
                        .filter(|(id, _)| c.resident_stage(**id) == "Child")
                        .count();
                    let text = "Children grow up here. Adults look for work and elders share the household. Age and ancestry shape when each resident reaches a new stage.";
                    let hint = "Choose a name to read a journal. Compare family members or visit another home.";
                    let evidence = format!(
                        "{count} residents / {children} children / {} {}",
                        c.resident_name(pid),
                        c.resident_stage(pid)
                    );
                    make(text, hint, evidence, true, Some(9))
                }
                19 => {
                    let (beds, spare) = c.sleeping_spaces(home);
                    let hint = if count > beds as usize {
                        "Leave room for a family project or zone a larger home nearby. Check meals and wages while the family waits."
                    } else {
                        "Look for a larger plot to compare. House Walk also shows households under pressure."
                    };
                    let text = "Beds measure comfort. A family can use spare space briefly, but prolonged crowding weighs on morale. Families may expand or relocate.";
                    let evidence =
                        format!("{count} residents / {beds} beds / {spare} spare places");
                    make(text, hint, evidence, true, Some(9))
                }
                _ => {
                    let rule = match c.zone_rule(home).mode {
                        1 => "Preferred",
                        2 => "Restricted",
                        _ => "Open",
                    };
                    let text = "Ancestry travels with a resident. A community rule guides future arrivals. The building style can be chosen separately.";
                    let hint = "Compare a name in the household with the parcel's community rule. Living Street shows all eight peoples.";
                    let evidence =
                        format!("{} / {} / {rule}", c.resident_name(pid), person.heritage());
                    make(text, hint, evidence, true, Some(10))
                }
            }
        }
        18 => {
            let workers = e.residents.values().filter(|r| r.job.is_some()).count();
            let receipt = e.residents.keys().find_map(|&id| c.wage_receipt(id));
            let text = "Work keeps the household fed. A job creates a shift. Look for a wage payment that actually reached a household.";
            let hint = if workers == 0 {
                "Check road access from homes to workplaces and allow adults time to find jobs."
            } else {
                "Resume past the daily accounts. Inspect a staffed business to check whether it can pay."
            };
            let evidence = receipt
                .clone()
                .unwrap_or_else(|| format!("{workers} workers / waiting for wages"));
            make(text, hint, evidence, receipt.is_some(), Some(4))
        }

        21 => {
            let site = g.floor_site();
            let changed = site.is_some_and(|id| {
                matches!(
                    g.floor_mode(id),
                    floors::Mode::Only(_)
                        | floors::Mode::Through(_)
                        | floors::Mode::Spread
                        | floors::Mode::Cellar
                )
            });
            let text = "Look upstairs in a large property. People can use other floors even when those floors are hidden from view.";
            let hint = if site.is_some() {
                "Press Page Up or Page Down to change levels. Compare rooms and the stairs between them."
            } else {
                "Double-click a multi-storey property and zoom close enough to see inside."
            };
            let evidence = site.map_or_else(
                || "No multi-storey interior in view".into(),
                |id| g.building_register(id),
            );
            make(text, hint, evidence, changed, Some(11))
        }
        22 => {
            let [_, _, _, clinics, schools] = c.total.staffed;
            let hint = if clinics == 0 {
                "Place a Clinic under Civic near a road. Keep homes connected so workers can reach it."
            } else if schools == 0 {
                "Place a School under Civic beside a connected road. Allow time for staffing."
            } else {
                "Inspect a school and a clinic to compare their staff and service capacity."
            };
            let text = "Support families through childhood and illness. Schools and clinics need workers before they can serve the town.";
            let evidence = format!(
                "Staffed clinics {clinics} / schools {schools} / pupils {}",
                c.total.pupils
            );
            make(text, hint, evidence, clinics > 0 && schools > 0, Some(10))
        }
        23 => {
            let shop = g.selected.map(|id| c.root(id)).filter(|id| {
                c.world
                    .lots
                    .get(id)
                    .is_some_and(|l| l.kind == Commerce && l.built())
            });
            let owner = shop.and_then(|id| match c.world.banking.firm_equity(id) {
                Some(Some(home)) => Some(format!("Household at {}", c.street_address(home))),
                Some(None) => Some("Treasury".to_owned()),
                None => c
                    .world
                    .finance
                    .firms
                    .contains_key(&id)
                    .then(|| "Private syndicate".to_owned()),
            });
            let text = "Find who owns a shop. Its sales pay for stock and wages. Check the business accounts and compare them with the owner's finances.";
            let hint = if shop.is_none() {
                "Inspect a finished Commerce building and look for Credit and ownership."
            } else {
                "Check Credit and ownership and Leases by floor. Resume through the daily accounts if records are missing."
            };
            let evidence = owner
                .clone()
                .unwrap_or_else(|| "Waiting for a shop with ownership records".into());
            make(text, hint, evidence, owner.is_some(), Some(14))
        }
        24 => {
            let outings = e
                .residents
                .values()
                .map(|r| u64::from(r.leisure_visits))
                .sum::<u64>();
            let venues = c.venue_ids().len();
            let text = "Residents go out after work. A tavern or Skyball match gives families a place to meet. Look for a resident who has been out.";
            let hint = if venues == 0 {
                "Zone more Commerce on connected roads to attract a venue."
            } else {
                "Check staff, food and road access. Resume through the evening and follow a guest."
            };
            let evidence = format!("{venues} venues / {outings} resident visits");
            make(text, hint, evidence, outings > 0, Some(7))
        }
        25 => {
            let watch = c
                .world
                .castle
                .estates
                .keys()
                .find_map(|&id| c.watch_worker(id))
                .or_else(|| {
                    c.world
                        .services
                        .sites
                        .values()
                        .find(|s| s.kind == services::Kind::Watch && !s.crew().is_empty())
                        .map(|s| s.crew()[0])
                });
            let guard = watch.filter(|id| e.residents.contains_key(id));
            let text = "Who keeps the streets safe? A watch shift takes a worker away from other jobs. Check for a resident on the roster before an emergency.";
            let hint = if guard.is_some() {
                "Look for the guard in People. Follow a keep patrol after dark and watch the return home."
            } else {
                "Place a Watch house or Keep along a road near homes. Resume to allow recruitment."
            };
            let evidence = guard.map_or_else(
                || "No resident assigned to watch".into(),
                |id| format!("Watch duty / {}", c.resident_name(id)),
            );
            make(text, hint, evidence, guard.is_some(), Some(1))
        }
        26 => {
            let workshop = c
                .world
                .lots
                .iter()
                .filter(|(_, l)| l.kind == Industry && l.built())
                .find_map(|(&id, _)| e.production.latest_output(id));
            let evidence = workshop.map_or_else(
                || format!("Tool kits {} / repairs {}", e.tools, e.repairs),
                |good| format!("Recent batch / {good:?} / repairs {}", e.repairs),
            );
            let text = "Follow raw materials into a workshop. Check a finished batch or a farm repair to see what the workers accomplished.";
            let hint = if c.total.staffed[2] == 0 {
                "Zone Industry and connect it to homes by road. Check for a worker."
            } else {
                "Inspect Industry. Trace the latest batch to its suppliers and check which inputs are missing."
            };
            make(
                text,
                hint,
                evidence,
                workshop.is_some() || e.repairs > 0,
                Some(4),
            )
        }
        27 => {
            let stock = g.selected.map(|id| c.root(id)).filter(|id| {
                c.world
                    .lots
                    .get(id)
                    .is_some_and(|l| l.built() && matches!(l.kind, Commerce | Farms))
            });
            let meals = stock.and_then(|id| e.stock.get(&id).copied()).unwrap_or(0);
            let goods = stock.map_or(0, |id| {
                e.production
                    .available_lots()
                    .filter(|lot| lot.place == id)
                    .map(|l| u64::from(l.units))
                    .sum::<u64>()
            });
            let text = "Check the reserves at a farm or shop. What is stored here? Goods already loaded for transport can no longer fill another order.";
            let hint = if stock.is_none() {
                "Inspect a farm or shop to see its inventory."
            } else if meals == 0 && goods == 0 {
                "Stores are empty. Check the supplier, its staff and the delivery route."
            } else {
                "Compare the stored food with a household's next meal. Look for goods available to sell."
            };
            let evidence = format!("Food in stock {meals} / available goods {goods}");
            make(text, hint, evidence, meals > 0 || goods > 0, Some(2))
        }
        28 => {
            use economy::production::Species;
            let horses = e
                .production
                .herds
                .values()
                .flatten()
                .filter(|a| a.species == Species::Horse)
                .count();
            let drivers = c.local_drivers().into_iter().flatten().count();
            let text = "A horse needs feed and training. A wagon carries freight, a coach carries passengers and each needs a driver. Find a farm horse or a driven vehicle.";
            let hint = if horses == 0 && drivers == 0 {
                "Inspect a livestock farm for pasture and feed. The Coach Yard shows a staffed regional route."
            } else {
                "Compare the herd with a coach crew. Look for the driver before following a trip."
            };
            let evidence = format!("Farm horses {horses} / local vehicles with drivers {drivers}");
            make(text, hint, evidence, horses > 0 || drivers > 0, Some(5))
        }
        29 => {
            let f = &c.world.finance;
            let text = "Open the Treasury. Compare taxes with daily costs and check outstanding debt before borrowing for another public building.";
            let hint = if f.debt > 0 {
                "Press B. Check debt payments before raising funding."
            } else {
                "Press B. Inspect the daily balance before changing a tax rate."
            };
            let evidence = format!("Cash {} / net {:+} / debt {}", f.cash, f.net, f.debt);
            make(text, hint, evidence, g.tray == 6, Some(15))
        }
        30 => {
            let blocked = e.deliveries.values().filter(|d| d.blocked).count();
            let short = c.short_homes();
            let hint = if blocked > 0 {
                "Repair the road between the farm and the shop. Watch for the delivery to arrive."
            } else if let Some(&id) = short.first() {
                let text = "Start with a household that is short of food. Check its shopper, then the market and the farm. Resume until every home can serve the next meal.";
                let hint = &c.food_status(id);
                let evidence = format!("{} / {} short", c.street_address(id), short.len());
                return make(text, hint, evidence, false, Some(2));
            } else if e.received == 0 {
                "Connect a staffed farm and shop to occupied homes. Wait for a food delivery."
            } else {
                "Check household stores again after the next meal. Keep a reserve before adding more homes."
            };
            let text = "Check that food reaches the market and every home has enough for its next meal. Repair broken routes before expanding production.";
            let evidence = format!(
                "{} homes short / {blocked} blocked loads / {} received",
                short.len(),
                e.received
            );
            make(
                text,
                hint,
                evidence,
                !e.residents.is_empty() && short.is_empty() && blocked == 0 && e.received > 0,
                Some(2),
            )
        }

        _ => unreachable!(),
    }
}

#[cfg(test)]
fn village() -> Meadow {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let t = tile(44, 46).unwrap();
    c.author(creator::Action::Village, t, t).unwrap();
    for _ in 0..180 {
        c.step();
    }
    Meadow::from_city(c)
}
#[test]
fn roads_alone_do_not_house_people() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(tile(42, 46).unwrap(), tile(46, 46).unwrap(), Road);
    let g = Meadow::from_city(c);
    assert!(lesson(&g, 11, None).done);
    assert!(!lesson(&g, 12, None).done);
    assert!(lesson(&village(), 12, None).done);
}

#[test]
fn moving_tracks_the_settler_by_id() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Wilderness, &mut c, 6000, 1).unwrap());
    let mut g = Meadow::from_city(c);
    assert!(!lesson(&g, 13, Some(1)).done);
    g.city
        .edit(tile(8, 48).unwrap(), tile(87, 48).unwrap(), Road);
    g.city
        .edit(tile(25, 49).unwrap(), tile(39, 51).unwrap(), Homes);
    for _ in 0..600 {
        g.city.step();
        if lesson(&g, 13, Some(1)).done {
            break;
        }
    }
    assert!(lesson(&g, 13, Some(1)).done);
    assert!(!lesson(&g, 13, Some(99999)).done);
}
#[test]
fn village_progress_requires_real_supply_and_wages() {
    let mut g = village();
    for _ in 0..2880 {
        if lesson(&g, 15, None).done && lesson(&g, 18, None).done {
            break;
        }
        g.city.step();
    }
    assert!(lesson(&g, 15, None).done);
    assert!(lesson(&g, 18, None).done);
    assert_eq!(
        lesson(&g, 14, None).done,
        g.city.total.staffed[..3].iter().all(|n| *n > 0)
    );
}
#[test]
fn journal_and_household_use_current_selection() {
    let mut g = village();
    let id = *g.city.world.economy.residents.keys().next().unwrap();
    for n in [16, 17, 19, 20] {
        assert!(!lesson(&g, n, Some(id)).done);
    }
    g.act(Button::Journal(id));
    for n in [16, 17, 19, 20] {
        assert!(lesson(&g, n, Some(id)).done);
    }
    assert!(lesson(&g, 20, None)
        .evidence
        .contains(g.city.world.economy.residents[&id].heritage()));
}

#[test]
fn town_lessons_read_real_sites_and_people() -> Result<(), String> {
    let g = village();
    for (trip, n) in [(1, 25), (2, 22), (2, 23), (4, 26), (5, 28), (7, 24)] {
        let (city, site, _) = g.field_trip(trip)?;
        let mut visit = Meadow::from_city(city);
        visit.selected = Some(site);
        let l = lesson(&visit, n, None);
        assert!(l.done, "Chapter {n} {}", l.evidence);
    }
    Ok(())
}
#[test]
fn pantry_and_accounts_are_location_specific() -> Result<(), String> {
    let (city, _, _) = village().field_trip(2)?;
    let mut g = Meadow::from_city(city);
    assert!(!lesson(&g, 27, None).done);
    g.selected = g
        .city
        .world
        .lots
        .iter()
        .find(|(id, l)| {
            matches!(l.kind, Farms | Commerce)
                && g.city
                    .world
                    .economy
                    .stock
                    .get(id)
                    .copied()
                    .unwrap_or_default()
                    > 0
        })
        .map(|(&id, _)| id);
    assert!(lesson(&g, 27, None).done);
    assert!(!lesson(&g, 29, None).done);
    g.act(Button::Tray(6));
    assert!(lesson(&g, 29, None).done);
    Ok(())
}
#[test]
fn chapters_fit_the_guide_and_never_advance_an_empty_town() {
    let empty = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let g = village();
    for n in 11..=30 {
        let l = lesson(&empty, n, None);
        assert!(!l.done);
        for step in [l, lesson(&g, n, None)] {
            assert!(
                !step.text.is_empty() && step.text.len() <= 170,
                "{n} {}",
                step.text
            );
            assert!(
                !step.hint.is_empty() && step.hint.len() <= 145,
                "{n} {}",
                step.hint
            );
            assert!(
                !step.evidence.is_empty() && step.evidence.len() <= 75,
                "{n} {}",
                step.evidence
            );
        }
    }
}
#[test]
fn inspecting_a_real_upper_storey_counts() -> Result<(), String> {
    let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
    g.size = (1280, 720);
    g.paused = true;
    g.walk_stop = Some(0);
    g.frame_house_walk();
    for _ in 1..15 {
        g.act(Button::WalkStop(1));
        g.camera.target = g.flight.destination.take().unwrap();
        g.camera.radius = g.zoom;
        g.sync_floors();
        if g.floor_site().is_some() {
            g.set_floor(floors::Mode::Only(1));
            assert!(lesson(&g, 21, None).done);
            return Ok(());
        }
    }
    Err("No multi-storey property in House Walk".into())
}

#[test]
fn a_delivery_alone_is_insufficient_when_a_house_is_short() -> Result<(), String> {
    let (city, _, _) = village().field_trip(2)?;
    let mut g = Meadow::from_city(city);
    let home = g.city.world.economy.residents.values().next().unwrap().home;
    assert!(g.city.world.economy.received > 0);
    g.city.world.economy.stock.insert(home, 0);
    assert!(!lesson(&g, 30, None).done);
    assert!(lesson(&g, 30, None)
        .evidence
        .contains(&g.city.street_address(home)));
    Ok(())
}
