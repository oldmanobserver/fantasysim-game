//! A walk from cottages to estates and townhouses. Only the opening survey, savings
//! and handover date are curated. Afterwards this is a normal growing town.
use super::*;

impl City {
    // Start the comparison row a week apart using real daily reviews, salaries
    // and food consumption. Time advances together for the entire neighborhood.
    fn welcome_relatives(&mut self, home: Id, extra: u32) -> Result<(), String> {
        let (beds, mats) = self.sleeping_spaces(home);
        if mats < extra || !self.world.lots[&home].built() || self.root(home) != home {
            return Err(format!("Missing sleeping spaces at {home} ({beds}+{mats})"));
        }
        let size = beds + extra;
        let before = self.family(home).0;
        let roots = self.home_ancestry(home);
        for i in before..size {
            let age = if i == before && extra > 1 {
                2
            } else if i == before {
                10
            } else {
                32
            };
            let id = self.settle(home, age * 360);
            self.world.economy.residents.get_mut(&id).unwrap().ancestry = roots;
        }
        self.world
            .society
            .grown_family(home, size - self.world.society.arrival(home));
        let f = &mut self.world.finance;
        let a = f
            .households
            .get_mut(&home)
            .ok_or("Missing household budget")?;
        f.outside += std::mem::replace(&mut a.cash, 650) - 650;
        self.rebuild();
        Ok(())
    }
    pub fn house_walk(capacity: [u32; 5]) -> Result<Self, String> {
        let mut c = Self::new(46, capacity);
        c.welcome_all_peoples();
        let at = |x, z| tile(x, z).unwrap();
        for (kind, x, z, u, v) in [
            (Road, 32, 46, 65, 46),
            (Homes, 33, 45, 33, 45),
            (Homes, 33, 47, 51, 49),
            (Commerce, 52, 47, 55, 48),
            (Farms, 59, 42, 62, 45),
            (Industry, 56, 47, 57, 48),
        ] {
            if c.edit(at(x, z), at(u, v), kind) == 0 {
                return Err(format!("House Walk site unavailable at {x},{z}"));
            }
        }
        for x in [59, 61, 63] {
            c.edit_zone(
                at(x, 47),
                at(x + 1, 49),
                Homes,
                ZoneRule {
                    density: 3,
                    ..Default::default()
                },
            );
        }
        let family = at(34, 45);
        c.edit_zone(
            at(34, 43),
            at(35, 45),
            Homes,
            ZoneRule {
                density: 3,
                ..Default::default()
            },
        );
        let row = [48, 50, 52].map(|x| at(x, 45));
        for home in row {
            c.edit_zone(
                home - 2 * SIDE,
                home + 1,
                Homes,
                ZoneRule {
                    density: 3,
                    ..Default::default()
                },
            );
        }
        c.place_service(at(54, 44), services::Kind::Library)?;
        c.place_service(at(56, 43), services::Kind::Hospital)?;
        for _ in 0..720 {
            c.step();
        }
        c.start_residential_growth();
        // Opening capital comes from outside the town and is balanced in
        // the same ledger as an ordinary home purchase.
        let donors = [(36, 3, 650), (39, 4, 1450), (43, 5, 2850)];
        for home in donors
            .map(|(x, _, _)| at(x, 47))
            .into_iter()
            .chain([family])
            .chain(row)
        {
            let f = &mut c.world.finance;
            let a = f
                .households
                .get_mut(&home)
                .ok_or_else(|| format!("House Walk missing household {home}"))?;
            f.outside += std::mem::replace(&mut a.cash, 9500) - 9500;
        }
        c.housing_day();
        let day = c.day();
        let m = c.world.finance.housing.as_mut().unwrap();
        m.improvements.insert(family, 2);
        m.building_log.insert(family, vec![(day, 2)]);
        for home in row {
            m.improvements.insert(home, 2);
            m.building_log.insert(home, vec![(day, 2)]);
        }
        for (x, grade, cost) in donors {
            let source = at(x, 47);
            let market = c.world.finance.housing.as_mut().unwrap();
            market.improvements.insert(source, grade);
            if !market.owns(source) {
                return Err(format!("House Walk requires a debt-free owner at {x}"));
            }
            // Adjacent owners reserve the next free frontage. The actual
            // survey chooses each address and the builder transfers title,
            // savings, belongings, and named residents on handover.
            c.commission_site(source, grade, cost);
            let m = c.world.finance.housing.as_mut().unwrap();
            let order = m
                .orders
                .get_mut(&source)
                .ok_or_else(|| format!("No survey at {x}"))?;
            if order.1 != at(x, 45) || order.2.reverse {
                return Err(format!(
                    "Unexpected frontage for {x}: {} {:?}",
                    order.1, order.2
                ));
            }
            order.0 = day;
        }
        c.deliver_estates();
        c.commission_storehouse(at(39, 45))?;
        if c.world.finance.housing.as_ref().unwrap().relocations != 3 {
            return Err("Incomplete estate handover".into());
        }
        // Settle the opening work through the same project and inspection
        // paths as later townhouses. Do not wait years to reach review day.
        for (home, grade, cost) in [(row[1], 2, 280), (row[2], 2, 280), (row[2], 3, 650)] {
            c.expand_home(home, grade, cost);
            let m = c.world.finance.housing.as_mut().unwrap();
            *m.projects
                .get_mut(&home)
                .ok_or("Townhouse work unavailable")? = day;
            c.review_blocks();
        }
        let homes = [33, 34, 36, 39, 43, 48, 50, 52].map(|x| at(x, 45));
        for r in c.world.economy.residents.values_mut() {
            if let Some(index) = homes.iter().position(|&home| home == r.home) {
                r.ancestry = 1 << index;
            }
        }
        // Declared showroom inventory for this authored visit. Each installation
        // withdraws one frame, including the chronically crowded home.
        let workshop = at(56, 47);
        c.world.economy.production.deposit(
            workshop,
            crate::meadow::economy::production::Good::Bed,
            4,
            c.day(),
        );
        for night in 0..7 {
            match night {
                0 => c.welcome_relatives(at(63, 47), 1)?,
                1 => c.welcome_relatives(at(61, 47), 1)?,
                6 => c.welcome_relatives(at(59, 47), 2)?,
                _ => {}
            }
            for _ in 0..720 {
                c.step();
            }
        }
        // Two independent doors above Market Street. Leave a complete
        // construction cycle before opening the walk.
        c.add_suite(at(52, 47), Homes)?;
        c.add_suite(at(54, 47), Commerce)?;
        for _ in 0..15 {
            c.step();
        }
        c.undo.clear();
        c.redo.clear();
        Ok(c)
    }
}

#[test]
fn house_walk_families_occupy_five_connected_sizes_and_resume() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let row = [
        (33, 1, 1, 0),
        (34, 2, 3, 2),
        (36, 3, 3, 4),
        (39, 4, 4, 5),
        (43, 5, 5, 6),
    ];
    for (x, w, d, g) in row {
        let id = tile(x, 45).unwrap();
        let p = c.world.plots[&id];
        assert_eq!((p.width, p.depth), (w, d));
        assert_eq!(c.door(id), tile(x, 46));
        assert_eq!(c.world.finance.housing.as_ref().unwrap().grade(id), g);
        assert_eq!(c.property(id).len(), usize::from(w) * usize::from(d));
        let count = c
            .world
            .economy
            .residents
            .values()
            .filter(|r| r.home == id)
            .count();
        assert!(count > 0 && count as u32 == c.family(id).0);
    }
    assert!(c.home_storehouse(tile(39, 45).unwrap()));
    assert!(c.home_cellar(tile(43, 45).unwrap()));
    assert!(!c.home_cellar(tile(33, 45).unwrap()));
    assert!(c.family(tile(33, 45).unwrap()).0 <= 2);
    for x in [34, 36, 39, 43] {
        assert!(c.family(tile(x, 45).unwrap()).0 >= 3);
    }
    for (index, (x, levels)) in [
        (33, 1),
        (34, 2),
        (36, 2),
        (39, 3),
        (43, 4),
        (48, 2),
        (50, 3),
        (52, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let id = tile(x, 45).unwrap();
        assert_eq!(c.home_ancestry(id), 1 << index, "x={x}");
        assert_eq!(c.home_storeys(id), levels, "x={x}");
        for cell in c.property(id) {
            assert_eq!(c.home_storeys(cell), levels);
        }
    }
    for (x, z) in [(54, 44), (56, 43)] {
        let site = &c.world.services.sites[&tile(x, z).unwrap()];
        assert!(site.progress == 6 && site.staff > 0, "{site:?}");
    }
    for x in [52, 54, 56] {
        let id = tile(x, 47).unwrap();
        assert!(c.world.lots[&id].built());
        assert!(
            c.world
                .economy
                .residents
                .values()
                .any(|r| r.job == Some(id)),
            "unfilled at x={x}"
        );
    }
    for (x, nights, added) in [(59, 1, 0), (61, 6, 0), (63, 7, 1)] {
        let site = tile(x, 47).unwrap();
        assert_eq!(
            (c.crowding(site).0, c.extra_beds(site)),
            (nights, added),
            "x={x}"
        );
    }
    let fresh = tile(59, 47).unwrap();
    let crowded = tile(61, 47).unwrap();
    assert!(c.nursery_members(fresh).next().is_some());
    assert_eq!(c.crowding(fresh).1, 0);
    assert!(c.crowding(crowded).1 > 0);
    assert!(c
        .sleeping_order(crowded)
        .iter()
        .any(|&p| c.sleep_report(p).0 == "Mat"));
    assert!(!c.undo(false));
    let save = c.encode()?;
    let mut copy = City::new(46, c.capacity);
    copy.restore(&save)?;
    assert_eq!(copy.encode()?, save);
    for _ in 0..720 {
        c.step();
        copy.step();
    }
    assert_eq!(copy.encode()?, c.encode()?);
    assert_eq!(c.extra_beds(tile(61, 47).unwrap()), 1);
    let old = tile(63, 47).unwrap();
    assert_eq!(
        c.crowding(old).0,
        0,
        "family {:?}, layout {:?}, spaces {:?}, added {}, history {:?}",
        c.family(old),
        c.sleeping_layout(old),
        c.sleeping_spaces(old),
        c.extra_beds(old),
        c.crowding(old)
    );
    for (x, w, d, _) in row {
        let id = tile(x, 45).unwrap();
        assert_eq!(c.property(id).len(), usize::from(w) * usize::from(d));
        assert!(c.world.economy.residents.values().any(|r| r.home == id));
    }
    Ok(())
}
