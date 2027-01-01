use super::*;

pub(super) fn title(n: u8) -> &'static str {
    match n {
        31 => "Beyond the town",
        32 => "A trading partner",
        33 => "A journey by coach",
        34 => "Trust across borders",
        35 => "A second founding",
        36 => "A voice in council",
        37 => "One town, two districts",
        38 => "Ready for trouble",
        39 => "Passing on a home",
        40 => "Your founders' legacy",
        _ => unreachable!(),
    }
}

pub(super) fn lesson(g: &Meadow, n: u8, founder: Option<u64>) -> Lesson {
    let c = &g.city;
    let (text, hint, evidence, done, visit) = match n {
        31 => {
            let here = c.district_number();
            let (sites, people) = c.region_totals();
            let away = g
                .regional_selection
                .filter(|&k| k != here && c.district_terrain(k).is_some());
            (
                "Open Map and select another district. Compare its terrain and resources with your own. A patch of open land could become a new town.",
                if sites == 1 {
                    "Select a nearby square. To settle it first, skip ahead to A second founding and return here later."
                } else {
                    "Choose a settled district to inspect its stores and roads."
                },
                format!("{sites} districts settled / {people} people in the region"),
                away.is_some(),
                12,
            )
        }

        32 => {
            let wagons = c.wagons().len();
            let receipt = sites(c).find_map(|k| c.last_delivery(k));
            let done = receipt.is_some();
            (
                "Get grain delivered between two districts. Markets trade when one needs food and the other can spare it. The buyer needs funds for the trip.",
                if c.region_totals().0 < 2 {
                    "Open Map. Extend into adjacent land or see A second founding. Build a market on each side."
                } else if wagons > 0 {
                    "Follow the shipment. If it stalls, check the market roads at both ends."
                } else {
                    "Match roads at the border. Connect markets, grow a surplus and provide a driver, horse and wagon."
                },
                receipt.unwrap_or_else(|| format!("{wagons} loads in transit / no receipts yet")),
                done,
                12,
            )
        }
        33 => {
            let riders = c.regional_riders();
            let visitors = c.regional_visitors();
            (
                "Watch a resident travel between districts. A trip to a school or evening market is temporary. Settlers on an expedition move for good.",
                if c.region_totals().0 < 2 {
                    "Start a second district from Map or use A second founding. Match road ends along the shared border."
                } else {
                    "Keep a driver, horse and carriage available. Connect homes to a nearby market across the border and watch in late afternoon."
                },
                format!("{} riders / {} visitors at their destination", riders.len(), visitors.len()),
                !riders.is_empty() || !visitors.is_empty(),
                5,
            )
        }

        34 => {
            let mut best = 0;
            let mut overdue = 0;
            let mut partners = 0;
            for partner in sites(c).filter(|&k| k != c.district_number()) {
                partners += 1;
                let score = c.trade_standing(partner);
                best = best.max(score);
                overdue += usize::from(score < 0);
            }
            (
                "Build trust with a neighbour through repeat deliveries or helping repair a damaged road. Overdue debt blocks joint spending with that partner.",
                if partners == 0 {
                    "Choose land on Map and establish a neighbour. Link markets across the border to start trading."
                } else if overdue > 0 {
                    "Check the borrowing district's treasury. Leave money for repayments and resume time to settle the debt."
                } else {
                    "Aim for 2 standing. Supply another shipment or use Fund road crew on Map when a neighbour has damage and spare tools."
                },
                format!("Best standing {best} / {overdue} partners overdue"),
                best >= 2,
                12,
            )
        }

        35 => {
            use observer_sim::meadow::settlers::Scenario;
            let settled = sites(c)
                .filter(|&k| {
                    k != c.district_number()
                        && c.regional_city(k)
                            .and_then(|other| other.world.camp.as_ref())
                            .is_some_and(|camp| camp.scenario == Scenario::Sponsored)
                })
                .count();
            let side = c.region_size().map_or(0, |s| s.side());
            let traveling = (0..side * side).any(|k| c.expedition_outbound(k));
            (
                "Sponsor a new settlement. A family or volunteer carries real supplies from home. Check the grant and what will remain before you send anyone.",
                if settled > 0 {
                    "Open Map and enter the new settlement. Check the family's food, water and shelter."
                } else if traveling {
                    "Close Map and resume time. The family must arrive. You can recall an outbound expedition from Map."
                } else {
                    "Select open land on Map and compare expedition costs. If supplies are low, wait for harvest or choose a smaller grant."
                },
                format!("{settled} sponsored camps elsewhere / {} people here", c.settlement_population()),
                settled > 0,
                6,
            )
        }

        36 => {
            let elected = c.last_election_day();
            let homes = c.world.finance.households.len();
            (
                "Call an election. Households have different interests. Compare the Commons and Guild totals, then check which side holds the chair.",
                if homes == 0 {
                    "Settle families in road-linked homes first. Give them time to join the community."
                } else if elected.is_none() {
                    "Open Council and choose Call election. If no one votes yet, wait for the next week."
                } else {
                    "Open Council, Peoples, then Politics. Read the votes and pressure before changing taxes or the charter."
                },
                elected.map_or_else(|| format!("{homes} households / no result yet"), |d| format!("{homes} households / last election day {d}")),
                elected.is_some(),
                7,
            )
        }

        37 => {
            let (districts, people, _) = c.settlement_totals(c.district_number()).unwrap_or((
                1,
                c.settlement_population(),
                0,
            ));
            let (region, _) = c.region_totals();
            (
                "Extend this town into a neighbouring district. Both districts share a town name. A sponsored camp governs itself and can trade with you.",
                if districts > 1 {
                    "Use Map to visit each district. Match roads across the boundary and check the markets on both sides."
                } else {
                    "Open Map, choose vacant land beside this town and select Extend current town. Return to the original district for your guide."
                },
                format!("{districts} of {region} districts in this town / {people} people"),
                districts > 1,
                12,
            )
        }
        38 => {
            let relief = &c.world.economy.relief;
            let defense = &c.world.defense;
            (
                "Build a grain reserve for disasters. A drought can pause collection. A relief team protects families during a crisis while guards defend roads.",
                if !relief.saving {
                    "Choose Council, Peoples, Crises, then Store surplus. During a crisis review the forecast before sending a team."
                } else if relief.missed > 0 {
                    "Feed households first. Check farm access and market deliveries. Collection pauses when meals are missed."
                } else {
                    "Keep a farm above 72 grain after promised deliveries. Resume through the daily collection. A working granary increases storage."
                },
                format!("{} stored / {} issued / {} guards", relief.reserve, relief.issued, defense.guards),
                relief.reserve > 0 || relief.issued > 0,
                1,
            )
        }

        39 => {
            let family = &c.world.lineage;
            let inherited = family.titles.values().any(|history| {
                history.windows(2).any(|pair| {
                    family
                        .people
                        .get(&pair[0])
                        .is_some_and(|p| p.heir == Some(pair[1]))
                })
            });
            (
                "Trace a deed from one generation to the next. The history records an heir before the handover. Look for a transfer after 30 years of ownership.",
                if family.titles.is_empty() {
                    "House a family and resume time to start its record. Press H and open Households to inspect the deed."
                } else if inherited {
                    "Press H and choose Households. Compare the founder with the current owner and check the date of transfer."
                } else {
                    "Save before a time jump. Press H, choose Households and check the deed. Ledger mode advances records while street time stands still."
                },
                format!(
                    "{} deeds / {} people recorded / {}",
                    family.titles.len(),
                    family.people.len(),
                    if inherited { "inheritance recorded" } else { "no inherited deed yet" }
                ),
                inherited,
                7,
            )
        }
        40 => return legacy(g, founder),
        _ => unreachable!(),
    };

    Lesson {
        title: title(n),
        text: text.into(),
        hint: hint.into(),
        evidence,
        done,
        visit: Some(visit),
    }
}

fn sites(c: &City) -> impl Iterator<Item = u16> + '_ {
    let side = c.region_size().map_or(0, |size| size.side());
    (0..side * side).filter(move |&k| c.regional_city(k).is_some())
}

fn legacy(g: &Meadow, founder: Option<u64>) -> Lesson {
    let c = &g.city;
    let camp = c.world.camp.as_ref();
    let residents = &c.world.economy.residents;
    let id = founder.or_else(|| match camp {
        Some(k) => k
            .home
            .moved
            .keys()
            .next()
            .or_else(|| k.people.keys().next())
            .copied(),
        None => residents.keys().next().copied(),
    });
    let active = id.and_then(|i| residents.get(&i).map(|p| (i, p.home)));
    let record = id.and_then(|i| c.world.lineage.people.get(&i).map(|p| (i, p.home)));
    let (districts, people) = c.region_totals();
    let (text, hint, done) = if let Some((i, home)) = active {
        (
            format!(
                "Revisit {} at {}. Compare the household's work and meals today with its first days here.",
                c.resident_name(i),
                c.street_address(home)
            ),
            "Use Inspect and select this home. Read the household journal, then open the chapter list to revisit any unfinished lessons.",
            g.selected == Some(home),
        )
    } else if let Some((i, home)) = record {
        (
            format!(
                "{} left a record at {}. The archive keeps this address even when a resident moves on.",
                c.resident_name(i),
                c.street_address(home)
            ),
            "Press H and open Households. Look for this home's deed. Return to the chapter list to revisit skipped lessons.",
            true,
        )
    } else if let Some(p) = id.and_then(|i| camp?.people.get(&i)) {
        (
            format!("{} still lives at camp. Bring the family into town before revisiting their story.", p.name),
            "Go back to Moving day. Check road access and space for the entire family, then let time run.",
            false,
        )
    } else {
        (
            "Trace a settler from arrival to a home. No local record for that settler is available yet.".to_string(),
            "Check the camp or the destination of a sponsored expedition. You can still revisit earlier chapters.",
            false,
        )
    };
    Lesson {
        title: title(40),
        text,
        hint: hint.into(),
        done,
        evidence: format!(
            "Day {} / {people} people / {districts} districts / {} honours",
            c.day(),
            c.world.legacy.honors().count()
        ),
        visit: Some(7),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Meadow {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.found_region(observer_sim::meadow::province::Extent::Village);
        Meadow::from_city(city)
    }

    #[test]
    fn survey_needs_another_valid_site() {
        let mut g = town();
        for site in [None, Some(12), Some(u16::MAX)] {
            g.regional_selection = site;
            assert!(!lesson(&g, 31, None).done);
        }
        g.regional_selection = Some(13);
        assert!(lesson(&g, 31, None).done);
        assert_eq!(g.city.region_totals().0, 1);
        assert_eq!(g.city.district_number(), 12);
    }

    #[test]
    fn opening_a_district_creates_no_goods_or_passengers() {
        let mut g = town();
        g.city.extend_town(13).unwrap();
        for n in [32, 33] {
            let l = lesson(&g, n, None);
            assert!(!l.done);
            assert!(l.hint.contains("border"));
        }
    }

    #[test]
    fn land_alone_does_not_build_trust() {
        let mut g = town();
        assert!(lesson(&g, 34, None).hint.contains("establish"));
        g.city.extend_town(13).unwrap();
        let l = lesson(&g, 34, None);
        assert!(!l.done);
        assert!(l.hint.contains("Fund road crew"));
    }

    #[test]
    fn arrival_not_dispatch_counts_as_a_second_founding() -> Result<(), String> {
        use observer_sim::meadow::settlers::{Camp, Scenario};
        let mut g = town();
        let c = &mut g.city;
        c.world.camp = Some(Camp::new(
            Scenario::Wilderness,
            c,
            tile(38, 48).unwrap(),
            1,
        )?);
        for _ in 0..120 {
            c.step();
        }
        c.sponsor_colony(13)?;
        let l = lesson(&g, 35, None);
        assert!(!l.done && l.hint.contains("recall"));
        for _ in 0..8 {
            g.city.step();
        }
        assert!(lesson(&g, 35, None).done);
        assert_eq!(g.city.region_totals(), (2, 6));
        Ok(())
    }

    fn community() -> Meadow {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let site = |x, z| tile(x, z).unwrap();
        c.edit(site(10, 48), site(33, 48), Road);
        c.edit(site(10, 49), site(24, 51), Homes);
        c.edit(site(18, 46), site(21, 47), Commerce);
        c.edit(site(10, 44), site(15, 47), Farms);
        c.edit(site(26, 46), site(29, 47), Industry);
        while c.day() < 8 {
            c.step();
        }
        Meadow::from_city(c)
    }
    #[test]
    fn a_vote_requires_actual_households() -> Result<(), String> {
        let mut g = town();
        assert!(g.city.society_action(society::Action::Vote).is_err());
        assert!(!lesson(&g, 36, None).done);
        let mut g = community();
        g.city.society_action(society::Action::Vote)?;
        assert!(lesson(&g, 36, None).done);
        Ok(())
    }

    #[test]
    fn extending_this_town_is_different_from_a_charter() {
        let mut g = town();
        assert!(!lesson(&g, 37, None).done);
        g.city.extend_town(13).unwrap();
        assert!(lesson(&g, 37, None).done);
        assert!(!lesson(&g, 35, None).done);
    }

    #[test]
    fn switching_on_saving_is_not_grain() {
        let mut g = town();
        g.city.crisis_action(crises::Action::Reserve).unwrap();
        assert!(!lesson(&g, 38, None).done);
        g.city.world.economy.relief.reserve = 1;
        assert!(lesson(&g, 38, None).done);
    }

    #[test]
    fn a_named_heir_is_not_yet_a_transfer() {
        let mut g = community();
        let start = g.city.day();
        for day in start + 1..=start + 360 * 3 {
            let w = &mut g.city.world;
            w.lineage.day(day, &w.economy);
        }
        assert!(g
            .city
            .world
            .lineage
            .people
            .values()
            .any(|p| p.heir.is_some()));
        assert!(!lesson(&g, 39, None).done);
        for day in start + 360 * 3 + 1..=start + 360 * 30 {
            let w = &mut g.city.world;
            w.lineage.day(day, &w.economy);
        }
        assert!(lesson(&g, 39, None).done);
    }

    #[test]
    fn legacy_revisits_the_chosen_home() {
        let mut g = community();
        let (&id, resident) = g.city.world.economy.residents.iter().next().unwrap();
        let home = resident.home;
        g.selected = None;
        let before = lesson(&g, 40, Some(id));
        assert!(!before.done);
        assert!(before.text.contains(&g.city.resident_name(id)));
        g.selected = Some(home);
        assert!(lesson(&g, 40, Some(id)).done);
        assert!(!lesson(&g, 40, Some(u64::MAX)).done);
    }
    #[test]
    fn all_region_lessons_fit_and_leave_town_untouched() -> Result<(), String> {
        for g in [town(), community()] {
            let before = g.city.encode()?;
            for chapter in 31..=40 {
                let l = lesson(&g, chapter, None);
                assert!(
                    l.text.len() <= 170 && l.hint.len() <= 145 && l.evidence.len() <= 75,
                    "{chapter}"
                );
                assert!(l.visit.is_some_and(|index| index < 16));
            }
            assert_eq!(before, g.city.encode()?);
        }
        Ok(())
    }
}
