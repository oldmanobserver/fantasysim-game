//! A relief survey of the chosen founding district.
use super::*;
use crate::ford::ui::{Canvas, GOLD, SOFT, WHITE};
const D: usize = SIDE as usize / 2;
const STEP: f32 = 336. / D as f32;
const SITES: [(i32, i32); 3] = [(41, 48), (62, 62), (88, 36)];
pub(super) const NAMES: [&str; 3] = ["River meadow", "Central plain", "Eastern trail"];
pub(super) fn site(index: usize) -> Id {
    let (x, z) = SITES[index];
    tile(x, z).unwrap()
}
pub(super) struct Chart {
    key: (Landform, u32),
    colors: Vec<[f32; 3]>,
    readings: [Option<survey::Survey>; 3],
    weather: &'static str,
}
impl Meadow {
    pub(in crate::ford::meadow::home) fn cache_chart(&mut self) {
        let key = (self.menu.landscape, self.menu.seed);
        if self.menu.chart.as_ref().is_some_and(|p| p.key == key) {
            return;
        }
        let mut town = self.blank();
        town.world.landform = key.0;
        let model = Meadow::from_city(town);
        let relief = view::Relief::bake(&model);
        let c = &model.city;
        let mut colors = Vec::with_capacity(D * D);
        for z in 0..D {
            for x in 0..D {
                let at = tile((x * 2) as i32, (z * 2) as i32).unwrap();
                let shade = if let Some(s) = survey::scout(c, at, at, 1) {
                    let p = point(at);
                    let h = relief.rise(p);
                    let lit = (1. + (relief.rise(p + V::X * 2.) - h) * 1.7).clamp(0.6, 1.35);
                    let base = if h > 2.45 {
                        [0.42, 0.39, 0.28]
                    } else if s.timber > 0 {
                        [0.045, 0.19, 0.095]
                    } else if s.water > 55 {
                        [0.17, 0.39, 0.21]
                    } else if s.soil > 42 {
                        [0.28, 0.45, 0.16]
                    } else {
                        [0.43, 0.37, 0.17]
                    };
                    base.map(|v| v * lit)
                } else {
                    [0.04, 0.30, 0.46]
                };
                colors.push(shade);
            }
        }
        let readings = std::array::from_fn(|i| survey::scout(c, site(i), site(i), 1));
        self.menu.chart = Some(Chart {
            key,
            colors,
            readings,
            weather: c.weather(),
        });
    }
}
pub(super) fn draw(c: &mut Canvas<Action>, m: &Menu) {
    let Some(chart) = &m.chart else { return };
    let x = 699.;
    let y = 116.;
    c.panel([625., 47., 484., 626.], [0.012, 0.048, 0.053]);
    c.center(867., 69., 2, m.landscape.label(), GOLD);
    c.rect([x - 2., y - 2., 340., 340.], GOLD);
    for (i, &color) in chart.colors.iter().enumerate() {
        c.rect(
            [
                x + STEP * (i % D) as f32,
                y + STEP * (i / D) as f32,
                STEP,
                STEP,
            ],
            color,
        );
    }
    let (a, b) = SITES[m.campsite];
    let px = x + STEP * 0.5 * (a as f32 + 0.5);
    let py = y + STEP * 0.5 * (b as f32 + 0.5);
    c.rect([px - 7., py - 7., 14., 14.], [0.045, 0.055, 0.062]);
    c.rect([px - 5., py - 5., 10., 10.], GOLD);
    c.rect([px - 2., py - 2., 4., 4.], WHITE);
    c.center(
        867.,
        467.,
        0,
        "River in blue    /    Woodland in dark green",
        SOFT,
    );
    let Some(s) = chart.readings[m.campsite] else {
        return;
    };
    c.center(
        867.,
        502.,
        1,
        &format!("{}    /    {}", NAMES[m.campsite], chart.weather),
        WHITE,
    );
    let risk = if s.flood > 35 || s.slope > 50 {
        "Difficult terrain"
    } else if s.soil < 35 || s.water < 18 {
        "Limited resources"
    } else {
        "Favourable terrain"
    };
    c.center(
        867.,
        531.,
        0,
        &format!("{risk}   /   Local resource scores"),
        GOLD,
    );
    for (j, (label, n)) in [
        ("Water", s.water),
        ("Soil", s.soil),
        ("Timber", s.timber),
        ("Stone", s.stone),
        ("Pasture", s.pasture),
        ("Game", s.game),
    ]
    .into_iter()
    .enumerate()
    {
        let a = 659. + (j % 3) as f32 * 147.;
        let b = 563. + (j / 3) as f32 * 45.;
        c.text(a, b, 0, &format!("{label}  {n}"), WHITE);
        c.rect([a, b + 22., 117., 5.], [0.05, 0.10, 0.10]);
        if n > 0 {
            c.rect([a, b + 22., 1.17 * f32::from(n.min(100)), 5.], GOLD);
        }
    }
}
