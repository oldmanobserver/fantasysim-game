use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;
#[derive(Default)]
pub(super) struct Guide {
    open: bool,
    region: bool,
    freight: bool,
    pub(super) rider: Option<(u16, u64, bool)>,
    index: usize,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Toggle,
    Ride,
    Freight,
    Region,
    Prev,
    Next,
    Visit,
}
fn sites(city: &City) -> Vec<Id> {
    let w = &city.world;
    w.lots
        .iter()
        .filter(|(id, l)| !l.kind.road() && l.built() && city.root(**id) == **id)
        .map(|(&i, _)| i)
        .chain(w.services.sites.keys().copied())
        .chain(w.castle.estates.keys().copied())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}
fn audit(city: &City, id: Id) -> Vec<String> {
    let w = &city.world;
    let (name, x, z) = if let Some(s) = w.services.sites.get(&id) {
        (s.kind.label(), s.kind.size(), s.kind.size())
    } else if let Some(e) = w.castle.estates.get(&id) {
        ("Castle", e.kind.size(), e.kind.size())
    } else {
        let (x, z) = w
            .plots
            .get(&id)
            .map_or((1, 1), |p| (u16::from(p.width), u16::from(p.depth)));
        (w.lots[&id].kind.label(), x, z)
    };
    let m = province::DISTRICT_METRES as f32 / SIDE as f32;
    let mut rows = vec![
        format!("{}   /   {}", name, journals::address(id)),
        format!(
            "Site   {x} x {z} cells     {:.1} x {:.1} m",
            x as f32 * m,
            z as f32 * m
        ),
    ];
    if w.lots.get(&id).is_some_and(|l| l.kind == Homes) {
        let h = view::interior::home::footprint(x as f32, z as f32).half;
        let (beds, extra) = city.sleeping_spaces(id);
        rows.push(format!(
            "House   {:.1} x {:.1} m     {} floors",
            h.x * m,
            h.z * m,
            city.home_storeys(id)
        ));
        rows.push(format!(
            "{} residents     {beds} beds     {extra} spare spaces",
            city.family(id).0
        ));
    }
    for (label, n) in city.building_places(id) {
        rows.push(format!("{label}   {n}"));
    }
    rows
}
impl Meadow {
    fn atlas_rows(&self) -> Vec<String> {
        let city = &self.city;
        if !self.atlas.freight {
            return city.region_report();
        }
        let site = city.district_number();
        let mut rows = vec![format!("Map {} / local transport", site + 1)];
        rows.extend(city.fleet_summary(site));
        if let Some(crew) = city.crew_report(site) {
            rows.extend(crew);
        }
        rows.extend(city.traffic_lines());
        rows.extend(city.service_book(site));
        rows.extend(city.freight_journal(site));
        for (home, id, at, cell) in city.regional_drivers() {
            if at != site && home != site {
                continue;
            }
            if let Some(source) = city.regional_city(home) {
                rows.push(format!(
                    "{} / map {} / {}",
                    source.resident_name(id),
                    at + 1,
                    journals::address(cell)
                ));
                rows.extend(source.resident_history(id).into_iter().take(2));
            }
        }
        rows
    }
    pub(super) fn atlas_action(&mut self, op: Op) {
        let ids = sites(&self.city);
        let n = if self.atlas.region {
            self.atlas_rows().len().div_ceil(9).max(1)
        } else {
            ids.len().max(1)
        };
        match op {
            Op::Ride => {
                if let Some(&(h, id, _, _)) = self.city.regional_riders().first() {
                    self.atlas.open = false;
                    self.atlas.rider = Some((h, id, true));
                    self.ride_camera();
                }
            }
            Op::Freight => {
                self.atlas.freight = !self.atlas.freight;
                self.atlas.index = 0;
            }
            Op::Region => {
                self.atlas.freight = false;
                self.atlas.region = !self.atlas.region;
                self.atlas.index = 0;
            }
            Op::Toggle => {
                self.atlas.freight = false;
                self.atlas.region = false;
                self.atlas.open = !self.atlas.open;
                if let Some(i) = ids.iter().position(|&id| Some(id) == self.selected) {
                    self.atlas.index = i
                }
            }
            Op::Prev => self.atlas.index = (self.atlas.index + n - 1) % n,
            Op::Next => self.atlas.index = (self.atlas.index + 1) % n,
            Op::Visit => {
                if let Some(&id) = ids.get(self.atlas.index % n) {
                    self.atlas.open = false;
                    self.selected = Some(id);
                    self.tool = Inspect;
                    self.focus_property(id, false);
                    self.refresh();
                }
            }
        }
        self.hud = true;
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if let Some((h, id, _)) = g.atlas.rider {
        let name = g
            .city
            .regional_city(h)
            .map(|c| c.resident_name(id))
            .unwrap_or_default();
        c.panel([396., 74., 488., 36.], BG);
        c.fitted(
            410.,
            83.,
            456.,
            0,
            &format!(
                "{name}    Visiting #{}    Esc to leave",
                g.city.district_number() + 1
            ),
            GOLD,
        );
    }
    if !g.atlas.open || g.observing() || g.in_district {
        return;
    }
    let ids = sites(&g.city);
    let region = g.atlas.region;
    let report = if region { g.atlas_rows() } else { vec![] };
    let count = if region {
        report.len().div_ceil(9)
    } else {
        ids.len()
    };
    let i = g.atlas.index % count.max(1);
    c.buttons.clear();
    c.panel([375., 82., 530., 380.], BG);
    c.text(
        396.,
        102.,
        1,
        if region {
            if g.atlas.freight {
                "Drivers and loads"
            } else {
                "Regional history"
            }
        } else {
            "Visit Architecture"
        },
        GOLD,
    );
    c.button(
        [650., 96., 185., 30.],
        if region { "Buildings" } else { "Region" },
        Button::Atlas(Op::Region),
        region,
    );
    c.button([842., 96., 42., 30.], "X", Button::Atlas(Op::Toggle), false);
    let rows = if region {
        report.into_iter().skip(9 * i).take(9).collect()
    } else {
        ids.get(i).map_or_else(
            || vec!["Build a property to inspect it".to_string()],
            |&id| audit(&g.city, id),
        )
    };
    for (j, line) in rows.iter().take(9).enumerate() {
        c.fitted(396., 148. + j as f32 * 26., 480., 0, line, WHITE);
    }
    c.button([396., 404., 50., 35.], "<", Button::Atlas(Op::Prev), false);
    c.button([450., 404., 50., 35.], ">", Button::Atlas(Op::Next), false);
    c.text(
        520.,
        412.,
        0,
        &format!("{} / {}", (i + 1).min(count), count),
        GOLD,
    );
    if region {
        c.button(
            [579., 404., 90., 35.],
            if g.atlas.freight { "History" } else { "Fleet" },
            Button::Atlas(Op::Freight),
            g.atlas.freight,
        );
    }
    if region && !g.city.regional_riders().is_empty() {
        c.button(
            [675., 404., 205., 35.],
            "Follow coach",
            Button::Atlas(Op::Ride),
            false,
        );
    }
    if region || count == 0 {
        return;
    }
    c.button(
        [715., 404., 165., 35.],
        "Visit",
        Button::Atlas(Op::Visit),
        false,
    );
}
#[test]
fn audit_visits() {
    for city in [
        City::house_walk([36, 12, 16, 30, 24]).unwrap(),
        City::festival([36, 12, 16, 30, 24]).unwrap(),
    ] {
        let ids = sites(&city);
        assert!(ids.len() > 3);
        for id in ids {
            assert!(audit(&city, id)[1].ends_with(" m"));
        }
    }
}
#[test]
fn history_controls() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.open_province(province::Extent::County);
    let mut g = Meadow::from_city(c);
    g.act(Button::Atlas(Op::Toggle));
    g.act(Button::Atlas(Op::Region));
    assert!(g.atlas.region);
    g.act(Button::Atlas(Op::Next));
    assert_eq!(g.atlas.index, 0);
    g.act(Button::Atlas(Op::Toggle));
    assert!(!g.atlas.open);
}
impl Meadow {
    fn ride_site(&mut self, site: u16) -> bool {
        if site == self.city.district_number() {
            return true;
        }
        if self.city.regional_city(site).is_none() || self.city.enter_district(site).is_err() {
            return false;
        }
        let empty = City::new(self.city.world.seed, self.city.capacity);
        let town = std::mem::replace(&mut self.city, empty);
        let (paused, speed, clock, zoom, yaw, pitch) = (
            self.paused,
            self.speed,
            self.clock,
            self.zoom,
            self.camera.yaw,
            self.camera.pitch,
        );
        self.replace_town(town, false);
        self.paused = paused;
        self.speed = speed;
        self.clock = clock;
        self.zoom = zoom;
        self.camera.radius = zoom;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.tool = Inspect;
        self.refresh();
        true
    }
    pub(super) fn ride_camera(&mut self) -> bool {
        let resume;
        let (home, id) = match self.atlas.rider {
            Some((home, id, observe)) => {
                resume = observe;
                (home, id)
            }
            None => match self.follow {
                Some(Focus::Person(i)) if self.city.riding(i) => {
                    resume = self.observing();
                    (self.city.district_number(), i)
                }
                _ => return false,
            },
        };
        let current = self
            .city
            .regional_riders()
            .into_iter()
            .chain(self.city.regional_drivers())
            .chain(self.city.regional_mechanics())
            .find(|&(h, i, _, _)| h == home && i == id);
        let Some((_, _, site, cell)) = current else {
            self.atlas.rider = None;
            if self.ride_site(home) && self.city.world.economy.residents.contains_key(&id) {
                if resume {
                    self.start_observing(id)
                } else {
                    self.follow = Some(Focus::Person(id))
                }
            }
            return false;
        };
        if self.observing() {
            self.finish_observing(false);
        }
        if !self.ride_site(site) {
            self.atlas.rider = None;
            return false;
        }
        self.follow = None;
        self.atlas.rider = Some((home, id, resume));
        self.flight.destination = None;
        self.flight.anchor = None;
        let stop = self
            .city
            .regional_visitors()
            .into_iter()
            .find(|&(h, i, _, _, _)| h == home && i == id);
        let target = if let Some((_, _, _, venue, _)) = stop {
            point(venue)
        } else {
            self.city
                .local_vehicles_at(self.clock)
                .into_iter()
                .zip(self.city.local_drivers())
                .find_map(|(v, driver)| {
                    ((v.4 == Some(id) || driver == Some(id)) && v.5 == home).then_some(v)
                })
                .map_or_else(
                    || point(cell),
                    |(a, b, t, _, _, _)| point(a) * (1. - t) + point(b) * t,
                )
        };
        self.camera.target = target;
        self.zoom = self.zoom.clamp(7., 24.);
        self.mark = true;
        true
    }
}
#[test]
fn coach_crosses_and_returns() -> Result<(), String> {
    let mut g = Meadow::from_city(neighbour_visit([36, 12, 16, 30, 24])?);
    let (h, i, _, _) = g.city.regional_riders()[0];
    g.atlas_action(Op::Ride);
    let mut crossed = false;
    for _ in 0..600 {
        if !g.ride_camera() {
            break;
        }
        crossed |= g.city.district_number() != h;
        g.city.step();
    }
    assert!(crossed);
    assert_eq!(g.city.district_number(), h);
    assert!(g.observing() && g.follow == Some(Focus::Person(i)));
    Ok(())
}
impl Meadow {
    pub(super) fn cross_ward(&mut self) {
        if !self.city.region_independent()
            || self.stroke.is_some()
            || self.observing()
            || self.atlas.open
            || self.atlas.rider.is_some()
            || self.layer != 0
            || self.follow.is_some()
            || self.guided()
        {
            return;
        }
        let mut target = self.camera.target;
        let edge = SIDE as f32;
        if target.x.abs() <= edge && target.z.abs() <= edge {
            return;
        }
        let Some(size) = self.city.region_size() else {
            return;
        };
        let site = self.city.district_number();
        let side = size.side();
        let next = if target.x > edge && site % side + 1 < side {
            target.x -= 2. * edge;
            site + 1
        } else if target.x < -edge && !site.is_multiple_of(side) {
            target.x += 2. * edge;
            site - 1
        } else if target.z > edge && site / side + 1 < side {
            target.z -= 2. * edge;
            site + side
        } else if target.z < -edge && site >= side {
            target.z += 2. * edge;
            site - side
        } else {
            return;
        };
        if self.city.settlement_root(site) != self.city.settlement_root(next) {
            return;
        }
        let held = self.flight.held;
        let tool = self.tool;
        if self.ride_site(next) {
            self.flight.held = held;
            self.camera.target = target;
            self.tool = tool;
            self.message = format!(
                "{}   /   Ward {}",
                self.city.town_name(next).unwrap_or_default(),
                next + 1
            );
        }
    }
}
#[test]
fn flight_crosses_only_an_extension() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(province::Extent::Village);
    let home = c.district_number();
    c.extend_town(home + 1)?;
    c.enter_district(home - 1)?;
    c.enter_district(home)?;
    let mut g = Meadow::from_city(c);
    g.camera.target.x = -125.;
    g.cross_ward();
    assert_eq!(g.city.district_number(), home);
    g.camera.target.x = 125.;
    g.cross_ward();
    assert_eq!(g.city.district_number(), home + 1);
    assert_eq!(g.camera.target.x, -123.);
    Ok(())
}
pub(super) fn neighbour_visit(capacity: [u32; 5]) -> Result<City, String> {
    let mut city = City::new_game(46, capacity);
    city.found_region(province::Extent::Village);
    let a = city.district_number();
    for (site, x, first, last) in [(a, 94, 109, 123), (a + 1, 6, 0, 5)] {
        city.enter_district(site)?;
        let id = tile(x, 46).unwrap();
        city.author(creator::Action::Village, id, id)?;
        city.edit(tile(first, 46).unwrap(), tile(last, 46).unwrap(), Road);
    }
    for _ in 0..2160 {
        city.step();
        if let Some(&(home, _, _, _)) = city.regional_riders().first() {
            city.enter_district(home)?;
            return Ok(city);
        }
    }
    Err("No coach departed".into())
}
#[test]
fn visit_has_a_live_departure() -> Result<(), String> {
    let mut city = neighbour_visit([36, 12, 16, 30, 24])?;
    city.restore(&city.encode()?)?;
    assert!(!city.regional_riders().is_empty());
    Ok(())
}
#[test]
fn inspect_fleet_without_travel() -> Result<(), String> {
    let city = neighbour_visit([36, 12, 16, 30, 24])?;
    let mut g = Meadow::from_city(city);
    let before = g.city.encode()?;
    let pos = g.camera.target;
    g.atlas_action(Op::Toggle);
    g.atlas_action(Op::Region);
    let history = g.atlas_rows();
    g.atlas_action(Op::Freight);
    let rows = g.atlas_rows();
    assert!(rows.iter().any(|s| s.contains("Yard")));
    assert!(rows.iter().any(|s| s.contains("horse from")));
    g.atlas_action(Op::Freight);
    assert_eq!(history, g.atlas_rows());
    assert_eq!(pos, g.camera.target);
    assert_eq!(before, g.city.encode()?);
    Ok(())
}
