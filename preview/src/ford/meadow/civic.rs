//! Choose a design separately from the residents a service can reach.
use super::super::ui::{Canvas, GOLD, SOFT};
use super::*;
use Button::Civic;
mod care;
mod portrait;
pub(super) use portrait::{miniature, service_card, Portraits};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Rotate,
    Zoom,
    CareDetails,
    Style(u8),
    Stand(Id),
    Staff(Id),
    Classrooms(Id),
    Wing(Id, services::Wing),
    Access,
    Site,
    Catalogue(bool),
}

impl Meadow {
    pub(super) fn civic_action(&mut self, a: Action) {
        self.message.clear();
        self.mark = true;
        self.hud = true;
        match a {
            Action::Rotate => self.portraits.angle = (self.portraits.angle + 1) % 8,
            Action::Zoom => self.portraits.zoom = (self.portraits.zoom + 1) % 3,
            Action::CareDetails => self.portraits.details = !self.portraits.details,
            Action::Stand(id) => {
                self.message = self.city.fit_grandstand(id).map_or_else(
                    |e| e,
                    |_| "Grandstand added. Half as many seats again. Upkeep +2.".into(),
                );
                self.world = true;
            }
            Action::Staff(id) => {
                self.message = self
                    .city
                    .cycle_staffing(id)
                    .unwrap_or("Select a service.")
                    .into();
                self.world = true;
            }
            Action::Classrooms(id) => {
                self.message = self.city.expand_school(id).map_or_else(
                    |e| e,
                    |_| "Classrooms added. School capacity doubled.".into(),
                );
                self.world = true;
            }
            Action::Wing(id, wing) => {
                self.message = match self.city.fit_clinic_wing(id, wing) {
                    Ok(()) => format!(
                        "{} wing added. Undo restores the previous clinic.",
                        wing.label()
                    ),
                    Err(err) => err,
                };
                self.world = true;
            }
            Action::Catalogue(signatures) => {
                if self.signatures != signatures {
                    self.facility = None;
                    self.signatures = signatures;
                }
            }
            Action::Style(n) => self.civic.style = n,
            Action::Access => self.civic.access = (self.civic.access + 1) % 4,
            Action::Site => {
                if self.estate.is_some() {
                    self.message = "Castles need a surface site and an upper floor.".into();
                    return;
                }
                let layer = if self.layer >= 2 { 0 } else { self.layer + 1 };
                let tool = self.tool;
                let facility = self.facility;
                let tray = self.tray;
                self.act(Button::Level(layer));
                self.tool = tool;
                self.facility = facility;
                self.tray = tray;
                self.selected = None;
                self.message = match layer {
                    1 => "Place on excavated ground near a tunnel road.",
                    2 => "Place on a prepared deck beside a canopy road.",
                    _ => "Choose a surface site beside a street.",
                }
                .into();
            }
        }
    }
}

pub(super) fn catalogue(signatures: bool) -> [services::Kind; 15] {
    use services::Kind::*;
    if signatures {
        services::SIGNATURES
    } else {
        [
            TownHall, Bank, Granary, Guild, Forge, University, Library, Academy, Temple, Grove,
            Hospital, Kitchen, Shelter, Watch, Fire,
        ]
    }
}

pub(super) fn hovered(c: &Canvas<Button>, g: &Meadow) -> Option<services::Kind> {
    let (x, y) = g.cursor;
    c.buttons.iter().find_map(|([a, b, w, h], action)| {
        if let Button::Facility(kind) = action {
            if x >= *a && x < a + w && y >= *b && y < b + h {
                return Some(*kind);
            }
        }
        None
    })
}

pub(super) fn care_site(c: &mut Canvas<Button>, g: &Meadow, id: Id) {
    care::card(c, g, Some(id));
}
pub(super) fn options(c: &mut Canvas<Button>, g: &Meadow) {
    let (x, y) = (15., 420.);
    portrait::main_card(c, g);
    let signature = g.facility.and_then(|k| k.signature());
    let style = signature.unwrap_or(g.civic.style);
    ribbon::frame(c, [x, y, 267., 199.]);
    c.text(x + 10., y + 5., 1, "Architecture", GOLD);
    if let Some(s) = signature {
        c.text(
            x + 10.,
            y + 43.,
            2,
            ["Human", "Dwarven", "Elven"][usize::from(s - 1)],
            GOLD,
        );
        c.text(x + 10., y + 77., 0, "Signature building", SOFT);
        c.text(x + 10., y + 101., 0, "Design is fixed for this site.", SOFT);
    } else {
        for (i, label) in ["Auto", "Human", "Dwarven", "Elven", "Multicultural"]
            .iter()
            .enumerate()
        {
            let w = if i == 4 { 247. } else { 121. };
            c.button(
                [
                    x + 10. + (i % 2) as f32 * 126.,
                    y + 26. + (i / 2) as f32 * 26.,
                    w,
                    24.,
                ],
                label,
                Civic(Action::Style(i as u8)),
                g.civic.style == i as u8,
            );
        }
    }
    c.button(
        [x + 10., y + 104., 247., 24.],
        &format!(
            "Site   {}",
            ["Surface", "Mine", "Canopy", "Loft"][g.layer as usize]
        ),
        Civic(Action::Site),
        false,
    );
    let (topic, who) = if g.estate.is_some() {
        ("Crew", g.civic.public())
    } else {
        ("Serves", g.civic.public())
    };
    c.button(
        [x + 10., y + 130., 247., 24.],
        &format!("{topic}   {who}"),
        Civic(Action::Access),
        g.civic.access > 0,
    );
    let hint = if g.facility == Some(services::Kind::Hospital) {
        "Care requires road access."
    } else if g.estate.is_some() {
        "Castles use the surface."
    } else if style == 0 {
        "Auto follows neighbors."
    } else {
        "Style and access differ."
    };
    c.text(x + 10., y + 158., 0, hint, SOFT);
    let preview = if g.facility.is_none() && g.estate.is_none() && !g.tool.special() {
        "Choose a building.".into()
    } else if style == 0 {
        "Choose a design for details.".into()
    } else {
        g.city.bonus_preview(style, g.tool, g.facility, g.estate)
    };
    c.text(x + 10., y + 177., 0, &preview, GOLD);
}

#[test]
fn civic_sport_buttons_select_each_ground_without_covering_architecture() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.act(Button::Tray(3));
    for k in services::SPORTS
        .into_iter()
        .chain([services::Kind::Stadium])
    {
        panel::draw(&mut g);
        let ([x, y, w, h], _) = g
            .buttons
            .iter()
            .find(|(_, b)| *b == Button::Facility(k))
            .unwrap();
        assert!(*y + *h < 420.);
        assert!(super::super::ui::width(0, k.label()) <= 170., "{k:?}");
        g.cursor = (*x + *w / 2., *y + *h / 2.);
        assert!(g.button() == Some(Button::Facility(k)));
        g.act(Button::Facility(k));
        assert_eq!(g.facility, Some(k));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| *b == Civic(Action::Rotate)));
    }
}

#[test]
fn civic_options_preserve_active_placement() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.act(Button::Tool(Clinic));
    for a in [Action::Style(3), Action::Access, Action::Site] {
        panel::draw(&mut g);
        let ([x, y, w, h], _) = g.buttons.iter().find(|(_, v)| *v == Civic(a)).unwrap();
        g.cursor = (*x + *w / 2., *y + *h / 2.);
        assert!(g.button() == Some(Civic(a)));
        g.act(Civic(a));
    }
    assert_eq!(
        g.civic,
        CivicPlan {
            style: 3,
            access: 1
        }
    );
    assert_eq!(g.layer, 1);
    assert_eq!(g.tool, Clinic);
    g.act(Button::Tray(7));
    g.act(Button::Facility(services::Kind::Library));
    g.act(Civic(Action::Style(2)));
    assert_eq!(g.facility, Some(services::Kind::Library));
    assert_eq!(g.civic.style, 2);
    g.act(Civic(Action::Site));
    assert_eq!(g.layer, 2);
    assert_eq!(g.facility, Some(services::Kind::Library));
}

#[test]
fn signature_catalogue_exposes_every_design_and_preserves_access() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.act(Button::Tray(7));
    g.act(Civic(Action::Catalogue(true)));
    g.act(Civic(Action::Access));
    panel::draw(&mut g);
    for k in services::SIGNATURES {
        let ([x, y, w, h], _) = g
            .buttons
            .iter()
            .find(|(_, action)| *action == Button::Facility(k))
            .unwrap();
        assert!(*y + *h <= 620.);
        assert!(super::super::ui::width(0, &format!("{}   Locked", k.label())) <= *w - 6.);
        g.cursor = (*x + *w / 2., *y + *h / 2.);
        assert!(g.button() == Some(Button::Facility(k)));
        g.act(Button::Facility(k));
        panel::draw(&mut g);
        assert!(!g
            .buttons
            .iter()
            .any(|(_, b)| matches!(b, Civic(Action::Style(_)))));
        assert_eq!(g.civic.access, 1);
        let lock = g.city.signature_lock(k).unwrap();
        assert!(super::super::ui::width(0, &lock) <= 328.);
        assert!(
            super::super::ui::width(0, &g.city.bonus_preview(0, Inspect, Some(k), None)) <= 247.
        );
    }
    g.act(Civic(Action::Catalogue(false)));
    assert!(g.facility.is_none());
    panel::draw(&mut g);
    assert!(g
        .buttons
        .iter()
        .any(|(_, b)| *b == Button::Facility(services::Kind::Library)));
}

#[test]
fn catalogues_cover_every_service() {
    for (page, mut expected) in [(false, services::ALL), (true, services::SIGNATURES)] {
        let mut actual = catalogue(page);
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
    }
}
