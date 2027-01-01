//! Daylight miniatures rendered from the same meshes as the city. Isolate their
//! depth buffer from the map and cache horizontal spans for the existing canvas.
use super::super::super::ui::{PANEL, WHITE};
use super::*;
use std::cell::RefCell;

#[derive(Default)]
pub(in crate::ford::meadow) struct Portraits {
    pub(super) angle: u8,
    pub(super) zoom: u8,
    pub(super) details: bool,
    cache: RefCell<Vec<(Key, Vec<Span>)>>,
}

#[derive(Clone, Copy, PartialEq)]
struct Key {
    building: Button,
    style: u8,
    angle: u8,
    zoom: u8,
    small: bool,
}
type Span = ([f32; 4], [f32; 3]);

fn model(building: Button, style: u8) -> Mesh {
    let mut m = Mesh::default();
    match building {
        Button::Facility(k) => view::institutions::portrait(&mut m, k, style),
        Button::Tool(k @ (Clinic | School)) => view::public_sites::local(
            &mut m,
            V::ZERO,
            k,
            0,
            (if k == School { 3. } else { 2. }, 2.),
            style,
        ),
        Button::Estate(kind) => {
            // Build the normal castle layout on an isolated street. No player
            // funds, undo history, time or residents participate in this model.
            let mut city = City::new(46, [36, 12, 16, 30, 24]);
            let center = 48 * SIDE + 48;
            let frontage = center + SIDE * (kind.size() / 2 + 1);
            city.edit(frontage - 3, frontage + 3, Road);
            if city
                .place_estate_with(
                    center,
                    kind,
                    CivicPlan {
                        style: style + 1,
                        access: 0,
                    },
                )
                .is_ok()
            {
                for part in city.world.castle.parts.values_mut() {
                    part.built = true;
                }
                keep_view::draw(&Meadow::from_city(city), &mut m);
            }
        }
        _ => {}
    }
    m
}

fn render(key: Key) -> Vec<Span> {
    let mut m = model(key.building, key.style);
    let (w, h) = if key.small { (28, 28) } else { (268, 166) };
    let (s, c) = (0.55 + key.angle as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
    let side = V::new(c, 0., -s);
    let eye = V::new(s, 0.56, c).normalize();
    let up = eye.cross(side);
    let mut lo = V::splat(f32::INFINITY);
    let mut hi = -lo;
    let point = |v: &[f32; 6]| V::new(v[0], v[1], v[2]);
    for v in &mut m.0 {
        let p = point(v);
        let q = V::new(p.dot(side), -p.dot(up), p.dot(eye));
        lo = lo.min(q);
        hi = hi.max(q);
        v[..3].copy_from_slice(&q.to_array());
    }
    let center = (lo + hi) * 0.5;
    let size = hi - lo;
    let scale = (w as f32 / size.x).min(h as f32 / size.y) * [0.96, 1.32, 1.75][key.zoom as usize];
    let project =
        |v: &[f32; 6]| (point(v) - center) * scale + V::new(w as f32 * 0.5, h as f32 * 0.5, 0.);
    let mut pixels = vec![None; w * h];
    let mut depth = vec![f32::NEG_INFINITY; w * h];
    let sun = V::new(-0.45, -0.66, 0.6).normalize();
    for [a, b, c] in m.0.as_chunks::<3>().0 {
        let origin = project(a);
        let end = project(b);
        let third = project(c);
        let u = end - origin;
        let v = third - origin;
        let normal = u.cross(v);
        if normal.z.abs() < 0.001 {
            continue;
        }
        let light = 0.55 + 0.72 * (normal.normalize() * normal.z.signum()).dot(sun).max(0.);
        let paint = std::array::from_fn::<_, 3, _>(|i| (a[i + 3].abs() * light).clamp(0., 1.));
        let min = origin.min(end).min(third);
        let max = origin.max(end).max(third);
        for y in min.y as usize..(max.y.ceil() as usize).min(h) {
            for x in min.x as usize..(max.x.ceil() as usize).min(w) {
                let dx = x as f32 + 0.5 - origin.x;
                let dy = y as f32 + 0.5 - origin.y;
                let i = (dx * v.y - dy * v.x) / normal.z;
                let j = (dy * u.x - dx * u.y) / normal.z;
                if i < 0. || j < 0. || i + j > 1. {
                    continue;
                }
                let z = origin.z + u.z * i + v.z * j;
                let pixel = x + y * w;
                if z > depth[pixel] {
                    depth[pixel] = z;
                    pixels[pixel] = Some(paint);
                }
            }
        }
    }
    let mut spans = Vec::new();
    for (y, row) in pixels.chunks_exact(w).enumerate() {
        let mut x = 0;
        while x < w {
            let start = x;
            x += 1;
            while x < w && row[x] == row[start] {
                x += 1
            }
            if let Some(color) = row[start] {
                spans.push(([start as f32, y as f32, (x - start) as f32, 1.], color));
            }
        }
    }
    spans
}

fn paint(c: &mut Canvas<Button>, g: &Meadow, building: Button, x: f32, y: f32, small: bool) {
    let s = &g.portraits;
    let fixed = if let Button::Facility(k) = building {
        k.signature()
    } else {
        None
    };
    let style = fixed.unwrap_or_else(|| {
        if small && g.civic.style == 0 {
            match g.layer {
                1 => 2,
                2 => 3,
                _ => 1,
            }
        } else {
            g.city
                .civic_design(g.hover.unwrap_or(g.layer * PLANE), g.civic)
                .style
        }
    }) - 1;
    let key = Key {
        building,
        style,
        small,
        angle: if small { 0 } else { s.angle },
        zoom: if small { 0 } else { s.zoom },
    };
    let mut cache = s.cache.borrow_mut();
    let index = cache
        .iter()
        .position(|(k, _)| *k == key)
        .unwrap_or_else(|| {
            if cache.len() >= 64 {
                cache.remove(0);
            }
            cache.push((key, render(key)));
            cache.len() - 1
        });
    let scale = if small { 0.86 } else { 1. };
    for &([dx, dy, w, h], color) in &cache[index].1 {
        c.rect(
            [x + dx * scale, y + dy * scale, w * scale, h * scale],
            color,
        );
    }
}

pub(in crate::ford::meadow) fn miniature(
    c: &mut Canvas<Button>,
    g: &Meadow,
    b: Button,
    x: f32,
    y: f32,
) {
    paint(c, g, b, x, y, true);
}

fn gallery(c: &mut Canvas<Button>, g: &Meadow, building: Button, title: &str) {
    ribbon::frame(c, [906., 64., 360., 555.]);
    c.text(922., 75., 2, title, GOLD);
    c.rect([917., 103., 338., 170.], PANEL);
    paint(c, g, building, 952., 105., false);
    c.button(
        [917., 278., 165., 28.],
        "Rotate",
        Civic(Action::Rotate),
        false,
    );
    let zoom = ["Zoom in", "Zoom closer", "Reset zoom"][g.portraits.zoom as usize];
    c.button([1090., 278., 165., 28.], zoom, Civic(Action::Zoom), false);
}

fn earnings(k: services::Kind) -> &'static str {
    use services::Kind::*;
    match k {
        k if k.is_sport() => "Weekly tickets + sponsors depend on crowds",
        Exchange => "Visitors + regional sales commissions",
        Temple | Academy | University | Library | Merchants | Cathedral | Archive => {
            "Attraction / connect shops for visitor fees"
        }
        Guild | Bank | Granary | Forge | GreatForge | Mint | Vault | Engineering => {
            "Economic support / no direct income"
        }
        _ => "Civic benefit / no direct income",
    }
}

pub(in crate::ford::meadow) fn service_card(c: &mut Canvas<Button>, g: &Meadow, k: services::Kind) {
    let city = &g.city;
    gallery(c, g, Button::Facility(k), k.label());
    let mut lines = vec![
        city.service_advice(k),
        k.benefit().into(),
        earnings(k).into(),
        format!(
            "{} x {} tiles    {} crowns",
            k.size(),
            k.size(),
            city.service_price(k)
        ),
        format!(
            "{} staff   {} upkeep + {} full pay",
            k.required(),
            k.upkeep(),
            u32::from(k.required()) * 12
        ),
        format!("Base capacity for {} people", k.capacity()),
    ];
    if k.local_shift() && city.village_shift() < 100 && city.staffed_count(k) == 0 {
        lines.push(format!(
            "Village pay   {}% of base wages",
            city.village_shift()
        ));
    }
    if k.is_sport() {
        lines.push(format!(
            "Weekly base cost {} / daily expenses",
            7 * (k.upkeep() + 12 * u32::from(k.required()))
        ));
    }
    if let Some(note) = city.sponsorship(k) {
        lines.push(note);
    }
    let lock = city.signature_lock(k);
    lines.push(
        lock.clone()
            .unwrap_or_else(|| "Build beside a road.".into()),
    );
    if k.signature().is_some() {
        let s = &city.world.services;
        lines.push(format!(
            "{} residents    {} research",
            city.total.people, s.research
        ));
        lines.push(format!(
            "Culture {}   {} staffed",
            s.culture,
            city.staffed_count(k)
        ));
    }
    for (i, line) in lines.iter().enumerate() {
        let bottom = if k.signature().is_some() { 514. } else { 454. };
        let spacing = ((bottom - 330.) / (lines.len() - 1) as f32).min(20.);
        c.fitted(
            922.,
            315. + i as f32 * spacing,
            330.,
            0,
            line,
            if i == 0 { GOLD } else { WHITE },
        );
    }
    if g.tray == 3 {
        return;
    }
    if g.facility != Some(k) {
        if lock.is_none() {
            c.text(922., 550., 0, "Select to choose a site.", GOLD);
        }
        return;
    }
    if let Some(n) = k.signature() {
        c.text(
            922.,
            517.,
            0,
            ["Human design", "Dwarven design", "Elven design"][n as usize - 1],
            GOLD,
        );
    } else {
        c.text(922., 457., 0, "Architecture", GOLD);
        for (i, label) in ["Auto", "Human", "Dwarven", "Elven", "Multicultural"]
            .iter()
            .enumerate()
        {
            let (x, y, w) = if i < 3 {
                (918. + 113. * i as f32, 478., 109.)
            } else {
                (918. + 169. * (i - 3) as f32, 509., 165.)
            };
            c.button(
                [x, y, w, 28.],
                label,
                Civic(Action::Style(i as u8)),
                g.civic.style == i as u8,
            );
        }
    }
    c.button(
        [918., 542., 156., 30.],
        &format!(
            "Site   {}",
            ["Surface", "Mine", "Canopy", "Loft"][g.layer as usize]
        ),
        Civic(Action::Site),
        false,
    );
    c.button(
        [1079., 542., 176., 30.],
        &format!("Serves   {}", g.civic.public()),
        Civic(Action::Access),
        g.civic.access > 0,
    );
    let style = k.signature().unwrap_or(g.civic.style);
    let hint = if style == 0 {
        "Auto follows neighbors.".into()
    } else {
        city.bonus_preview(style, g.tool, Some(k), None)
    };
    c.text(922., 585., 0, &hint, GOLD);
}

pub(super) fn main_card(c: &mut Canvas<Button>, g: &Meadow) {
    use Button::{Estate, Facility, Tool};
    use CastleKind::*;
    let hospital = services::Kind::Hospital;
    let current = g
        .facility
        .map(Facility)
        .or_else(|| g.estate.map(Estate))
        .unwrap_or(Tool(g.tool));
    let (x, y) = g.cursor;
    let b = c
        .buttons
        .iter()
        .find_map(|([a, t, w, h], b)| {
            (matches!(b, Tool(Clinic | School) | Estate(_) | Facility(_))
                && x >= *a
                && x < a + w
                && y >= *t
                && y < t + h)
                .then_some(*b)
        })
        .unwrap_or(current);
    if g.selected.is_some() {
        return;
    }
    if let Facility(k) = b {
        service_card(c, g, k);
        return;
    }
    let (name, benefit, advice) = match b {
        Tool(Clinic) => (
            "Clinic",
            "Treats illness and injury.",
            "Build beside a road.",
        ),
        Tool(School) => ("School", "Trains skilled workers.", "Build beside a road."),
        Estate(Keep) => (
            "Keep",
            "Organizes patrols and defence.",
            "Protect exposed districts.",
        ),
        Estate(Refuge) => (
            "Refuge",
            "Provides emergency shelter.",
            "Shelter residents during attacks.",
        ),
        Estate(Citadel) => (
            "Citadel",
            "Produces supplies for defence.",
            "Support large defence operations.",
        ),
        _ => return,
    };
    if b == Tool(Clinic) && g.portraits.details {
        care::card(c, g, None);
        ribbon::frame(c, [938., 508., 318., 106.]);
    } else {
        gallery(c, g, b, name);
        c.text(922., 322., 0, benefit, GOLD);
        c.text(922., 347., 0, advice, WHITE);
        if let Estate(k) = b {
            c.text(
                922.,
                380.,
                0,
                &format!("{} x {} tiles    {} crowns", k.size(), k.size(), k.price()),
                SOFT,
            );
            c.text(922., 405., 0, "Place on the surface near a road.", WHITE);
        } else if b == Tool(School) {
            c.text(
                922.,
                386.,
                1,
                &format!("{} pupils per school", g.city.capacity[4]),
                GOLD,
            );
            c.text(922., 414., 0, "1 teacher   5 upkeep + 12 base pay", SOFT);
        } else if b == Tool(Clinic) {
            if let Some(report) = g.city.care_report(g.hover, Some(g.civic)) {
                let summary = if report.recovery_design {
                    format!("Healing per day   {}", 100 + report.speed)
                } else {
                    format!("Capacity for {} people", report.places)
                };
                c.text(922., 386., 1, &summary, GOLD);
                c.text(922., 414., 0, "1 healer   5 upkeep + 12 base pay", SOFT);
            }
        }
    }
    if !(b == Tool(Clinic) && g.portraits.details) {
        let action = match b {
            Estate(k) => needs::Plan::Castle(k),
            Tool(k) => needs::Plan::Zone(k),
            _ => return,
        };
        if let Some(row) = g
            .city
            .city_needs()
            .into_iter()
            .find(|row| row.action == action)
        {
            c.text(922., 454., 0, row.category, GOLD);
            c.text(922., 477., 0, &row.reason, WHITE);
        } else if matches!(b, Estate(_)) {
            c.text(922., 454., 0, "Optional defence building", GOLD);
        }
    }
    if b == Tool(Clinic) {
        c.button(
            [948., 518., 298., 33.],
            if g.portraits.details {
                "Show building"
            } else {
                "Healing and capacity"
            },
            Civic(Action::CareDetails),
            false,
        );
        c.button(
            [948., 561., 298., 33.],
            &format!("Hospital   {} crowns", g.city.service_price(hospital)),
            Facility(hospital),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_visitor_and_sports_venues_promise_fees() {
        use services::Kind::*;
        assert!(earnings(Arena).contains("crowds"));
        assert!(earnings(Temple).contains("visitor"));
        assert!(earnings(Watch).contains("no direct"));
        assert!(earnings(Exchange).contains("commissions"));
    }
    #[test]
    fn all_civic_designs_render_at_both_scales() {
        let buildings = [
            Button::Tool(Clinic),
            Button::Tool(School),
            Button::Estate(CastleKind::Keep),
            Button::Estate(CastleKind::Refuge),
            Button::Estate(CastleKind::Citadel),
        ];
        for building in buildings.into_iter().chain(
            services::ALL
                .into_iter()
                .chain(services::SIGNATURES)
                .map(Button::Facility),
        ) {
            for small in [true, false] {
                let spans = render(Key {
                    building,
                    style: 0,
                    angle: 0,
                    zoom: 0,
                    small,
                });
                let (w, h) = if small { (28., 28.) } else { (268., 166.) };
                let area: f32 = spans.iter().map(|([_, _, n, _], _)| *n).sum();
                assert!(area > w * h * 0.04, "Area {area} of {} pixels", w * h);
                for ([x, y, n, m], color) in spans {
                    assert!(x >= 0. && y >= 0. && x + n <= w && y + m <= h);
                    assert!(color.iter().all(|n| (0.0..=1.0).contains(n)));
                }
            }
        }
    }
    #[test]
    fn gallery_controls_only_change_the_portrait() {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.act(Button::Tray(7));
        g.act(Button::Facility(services::Kind::Guild));
        let before = panel::draw(&mut g);
        for action in [Action::Rotate, Action::Zoom, Action::Style(3)] {
            let ([x, y, w, h], _) = g.buttons.iter().find(|(_, b)| *b == Civic(action)).unwrap();
            g.cursor = (*x + *w / 2., *y + *h / 2.);
            assert!(g.button() == Some(Civic(action)));
            g.act(Civic(action));
            let after = panel::draw(&mut g);
            assert!(before != after);
            assert_eq!(g.facility, Some(services::Kind::Guild));
            assert!(g.city.world.services.sites.is_empty());
        }
    }
}
