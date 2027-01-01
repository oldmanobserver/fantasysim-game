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
                away.is_some() || sites > 1,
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
                14,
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
        _ => unreachable!(),
    };
    let _ = founder;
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
}
