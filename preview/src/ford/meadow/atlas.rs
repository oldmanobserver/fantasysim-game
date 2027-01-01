use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;
#[derive(Default)]
pub(super) struct Guide {
    open: bool,
    index: usize,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Toggle,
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
        let n = ids.len().max(1);
        match op {
            Op::Toggle => {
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
    let i = g.atlas.index % ids.len().max(1);
    c.buttons.clear();
    c.panel([375., 82., 530., 380.], BG);
    c.text(396., 102., 1, "Visit Architecture", GOLD);
    c.button([842., 96., 42., 30.], "X", Button::Atlas(Op::Toggle), false);
    let rows = ids.get(i).map_or_else(
        || vec!["Build a property to inspect it".to_string()],
        |&id| audit(&g.city, id),
    );
    for (j, line) in rows.iter().take(9).enumerate() {
        c.fitted(396., 148. + j as f32 * 26., 480., 0, line, WHITE);
    }
    c.button([396., 404., 50., 35.], "<", Button::Atlas(Op::Prev), false);
    c.button([450., 404., 50., 35.], ">", Button::Atlas(Op::Next), false);
    c.text(
        520.,
        412.,
        0,
        &format!("{} / {}", (i + 1).min(ids.len()), ids.len()),
        GOLD,
    );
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
