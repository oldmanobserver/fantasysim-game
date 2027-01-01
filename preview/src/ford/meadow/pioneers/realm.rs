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
            ("Open Map and select another district. Compare its terrain and resources with your own. A patch of open land could become a new town.",
if sites==1 {"Select a nearby square. To settle it first, skip ahead to A second founding and return here later."}else{"Choose a settled district to inspect its stores and roads."},
format!("{sites} districts settled / {people} people in the region"),away.is_some()||sites>1,12)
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
}
