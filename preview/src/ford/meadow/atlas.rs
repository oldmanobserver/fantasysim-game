use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;
#[derive(Default)]
pub(super) struct Guide {
    open: bool,
    region: bool,
    index: usize,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Toggle,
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
    pub(super) fn atlas_action(&mut self, op: Op) {
        let ids = sites(&self.city);
        let n = if self.atlas.region {
            self.city.region_report().len().div_ceil(9).max(1)
        } else {
            ids.len().max(1)
        };
        match op {
            Op::Region => {
                self.atlas.region = !self.atlas.region;
                self.atlas.index = 0;
            }
            Op::Toggle => {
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
    if !g.atlas.open || g.observing() || g.in_district {
        return;
    }
    let ids = sites(&g.city);
    let region = g.atlas.region;
    let report = if region {
        g.city.region_report()
    } else {
        vec![]
    };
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
            "Regional history"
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
