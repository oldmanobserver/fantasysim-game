//! Optional sports lessons follow the free-play town. No tutorial clock,
//! reserved plots, simulation edits, or extra copies of existing facilities.
use super::*;
use observer_sim::meadow::sports::Sport;
use Sport::*;

const COURSE: [Sport; 5] = [Skyball, Moonbow, Rune, Drake, Craft];

fn lesson(sport: Sport) -> (&'static str, &'static str) {
    match sport {
        Skyball => (
            "Skyball",
            "Compare the two teams' goals and count the crowd.",
        ),
        Moonbow => (
            "Moonbow Archery",
            "Compare the archers' scores as they shoot.",
        ),
        Rune => ("Rune Capture", "Watch each team try to bring runes home."),
        Drake => (
            "Drake Racing",
            "Follow the leader and check the finishing order.",
        ),
        Craft => (
            "Craft Trials",
            "Compare the judges' scores for the competing artisans.",
        ),
    }
}

pub(super) fn choices(c: &mut Canvas<Button>, g: &Meadow) {
    c.text(287., 144., 2, "Sports lessons", GOLD);
    c.fitted(
        287.,
        186.,
        706.,
        1,
        "Use your own town. Existing venues count. You pay normal building costs.",
        WHITE,
    );
    c.fitted(
        287.,
        214.,
        706.,
        1,
        "Time and budgets work as usual. Leave at any point and keep your buildings.",
        SOFT,
    );
    for (index, sport) in COURSE.into_iter().enumerate() {
        let y = 263. + index as f32 * 62.;
        let (name, description) = lesson(sport);
        c.button(
            [287., y, 215., 47.],
            name,
            Access(Train(sport)),
            g.access.practice == Some(sport),
        );
        c.text(521., y + 3., 1, sport.kind().label(), GOLD);
        c.fitted(521., y + 27., 468., 0, description, WHITE);
    }
    c.button(
        [287., 590., 345., 46.],
        "Back to guide",
        Access(Sports),
        false,
    );
    c.button(
        [648., 590., 345., 46.],
        "Free play",
        Access(EndPractice),
        false,
    );
}

// Prefer a working venue if the first one is unfinished or has lost its road.
// A venue opened from the directory always takes priority when operational.
fn site(g: &Meadow, sport: Sport) -> Option<Id> {
    let city = &g.city;
    let sites = &city.world.services.sites;
    sites
        .iter()
        .filter(|(_, s)| s.kind == sport.kind())
        .max_by_key(|&(&id, s)| {
            (
                city.sport_open(id),
                g.selected == Some(id),
                city.service_road(id).is_some(),
                s.progress,
            )
        })
        .map(|(&id, _)| id)
}

fn prompt(g: &Meadow, sport: Sport) -> (String, Option<(&'static str, Button)>) {
    let city = &g.city;
    let kind = sport.kind();
    let Some(id) = site(g, sport) else {
        if g.facility == Some(kind) {
            let n = kind.size();
            return (
                format!(
                    "Place the {n} x {n} site beside a road for {} crowns.",
                    city.service_price(kind)
                ),
                None,
            );
        }
        return if g.tray == 3 {
            (
                format!("Choose {} in Civic.", kind.label()),
                Some(("Choose building", Button::Facility(kind))),
            )
        } else {
            (
                format!("Open Civic to build a {}.", kind.label()),
                Some(("Open Civic", Button::Tray(3))),
            )
        };
    };
    if city.service_road(id).is_none() {
        return (
            "Connect a road to the entrance so workers can reach it.".into(),
            None,
        );
    }
    if !city.sport_open(id) {
        let hint = if city.sport_at(id).is_none() {
            "Run time to watch workers finish construction."
        } else {
            "Check staffing. Workers need homes on this road network."
        };
        return (hint.into(), g.paused.then_some(("Resume", Button::Play)));
    }
    if g.selected != Some(id) || g.venue_focus != Some(id) || g.tray != 0 {
        return match g.tray {
            44 => (
                format!("Find {} and check its schedule.", city.venue_name(id)),
                Some(("Find venue", Button::GoVenue(id))),
            ),
            9 => (
                "Choose Neighborhood life for the event calendar.".into(),
                Some(("Neighborhood life", Button::VenuePage(0))),
            ),
            _ => (
                "Open Council to find your venue and its schedule.".into(),
                Some(("Open Council", Button::Tray(9))),
            ),
        };
    }
    let live = city.fixture_live(id);
    if city.last_sport_day(id).is_none() {
        let (_, start, _) = sport.schedule();
        let day = sport.next_day(city.day(), city.minute())
            + 7 * u64::from(sport.live(city.day(), city.minute()));
        return (
            format!(
                "Run time to watch on day {day} at {:02}:{:02}.",
                start / 60,
                start % 60
            ),
            g.paused.then_some(("Resume", Button::Play)),
        );
    }
    let next = COURSE
        .windows(2)
        .find(|pair| pair[0] == sport)
        .map(|pair| pair[1]);
    let button = next.map_or(("Finish", Access(EndPractice)), |s| {
        (lesson(s).0, Access(Train(s)))
    });
    let hint = if live {
        lesson(sport).1
    } else {
        "Review the last result and check the next event."
    };
    (hint.into(), Some(button))
}

pub(super) fn coach(c: &mut Canvas<Button>, g: &Meadow, sport: Sport) {
    if !matches!(g.tray, 0 | 3 | 9 | 44) {
        return;
    }
    let (hint, action) = prompt(g, sport);
    let name = lesson(sport).0;
    // Council occupies the whole map. Its normal hint strip is available.
    if matches!(g.tray, 9 | 44) {
        ribbon::frame(c, [14., 603., 1252., 37.]);
        c.text(28., 613., 0, name, GOLD);
        c.fitted(200., 613., 650., 0, &hint, WHITE);
        if let Some((label, button)) = action {
            c.button([870., 607., 184., 29.], label, button, false);
        }
        c.button([1062., 607., 100., 29.], "Lessons", Access(Sports), false);
        c.button([1170., 607., 86., 29.], "Exit", Access(EndPractice), false);
    } else {
        ribbon::frame(c, [330., 96., 550., 78.]);
        c.text(342., 108., 1, name, GOLD);
        c.fitted(342., 146., 522., 0, &hint, WHITE);
        if let Some((label, button)) = action {
            c.button([521., 103., 159., 32.], label, button, false);
        }
        c.button([687., 103., 100., 32.], "Lessons", Access(Sports), false);
        c.button([794., 103., 76., 32.], "Exit", Access(EndPractice), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town() -> Meadow {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        for (k, x, z, x2, z2) in [
            (Road, 32, 46, 65, 46),
            (Homes, 36, 47, 48, 49),
            (Farms, 44, 42, 47, 45),
            (Commerce, 55, 47, 56, 48),
            (Industry, 60, 47, 61, 48),
        ] {
            assert!(g.city.edit(tile(x, z).unwrap(), tile(x2, z2).unwrap(), k) > 0);
        }
        g
    }

    fn click(g: &mut Meadow, b: Button) {
        panel::draw(g);
        assert!(g.buttons.iter().any(|(_, button)| *button == b));
        g.act(b);
    }

    #[test]
    fn sports_menu_switches_and_exits_without_changing_town() {
        let mut g = town();
        let before = g.city.world.clone();
        assert!(g.access_key(KeyCode::F1));
        click(&mut g, Access(Sports));
        assert!(g.access_key(KeyCode::Escape));
        assert!(g.access.help && !g.access.sports_open);
        for sport in COURSE {
            click(&mut g, Access(Sports));
            click(&mut g, Access(Train(sport)));
            assert!(!g.access.help && g.access.practice == Some(sport));
            click(&mut g, Access(EndPractice));
            assert!(g.access.practice.is_none());
            assert!(g.access_key(KeyCode::F1));
        }
        assert_eq!(before, g.city.world);
    }

    #[test]
    fn sports_lesson_reuses_a_disconnected_project_and_recovers() {
        let mut g = town();
        let root = tile(51, 41).unwrap();
        g.city.place_service(root, Skyball.kind()).unwrap();
        g.access_action(Train(Skyball));
        assert!(prompt(&g, Skyball).0.contains("Connect"));
        g.city
            .edit(tile(51, 44).unwrap(), tile(51, 45).unwrap(), Road);
        assert!(prompt(&g, Skyball).0.contains("construction"));
        click(&mut g, Access(EndPractice));
        assert!(g.city.world.services.sites.contains_key(&root));
    }

    #[test]
    fn sports_lessons_use_real_sites_events_and_named_continuations() {
        for (index, sport) in COURSE.into_iter().enumerate() {
            let mut g = town();
            let kind = sport.kind();
            g.access_action(Train(sport));
            click(&mut g, Button::Tray(3));
            click(&mut g, Button::Facility(kind));
            assert!(prompt(&g, sport).0.contains("Place"));
            let site = tile(51, 46 - i32::from(kind.size())).unwrap();
            g.city.place_service(site, kind).unwrap();
            assert!(prompt(&g, sport).0.contains("construction"));
            for _ in 0..2500 {
                if g.city.sport_open(site) {
                    break;
                }
                g.city.step();
            }
            assert!(g.city.sport_open(site), "{}", kind.label());
            click(&mut g, Button::Tray(9));
            click(&mut g, Button::VenuePage(0));
            click(&mut g, Button::GoVenue(site));
            for _ in 0..12000 {
                if g.city.last_sport_day(site).is_some()
                    && sport.live(g.city.day(), g.city.minute())
                {
                    break;
                }
                g.city.step();
            }
            assert!(g.city.last_sport_day(site).is_some());
            let next = COURSE.get(index + 1).copied();
            let (label, button) = prompt(&g, sport).1.unwrap();
            assert_eq!(label, next.map_or("Finish", |s| lesson(s).0));
            click(&mut g, button);
            assert!(g.access.practice == next);
            assert!(g.city.sport_open(site));
            assert_eq!(g.city.world.services.sites.len(), 1);
        }
    }
}
