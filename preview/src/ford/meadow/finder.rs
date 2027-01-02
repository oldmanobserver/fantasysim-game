//! Temporary map shortcut. The camp roster is the sole source of membership.
use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;

const RECT: [f32; 4] = [1064., 50., 192., 29.];

#[derive(Default)]
pub(super) struct Finder {
    site: Option<Id>,
    count: usize,
    glow: f32,
    marker: f32,
}

impl Finder {
    pub(super) fn clear_focus(&mut self) {
        self.site = None;
        self.marker = 0.;
    }
}

pub(super) fn over((x, y): (f32, f32)) -> bool {
    let [a, b, w, h] = RECT;
    (a..a + w).contains(&x) && (b..b + h).contains(&y)
}

pub(super) fn visible(g: &Meadow) -> bool {
    matches!(g.tray, 0..=4)
        && !g.guided()
        && !g.in_district
        && ribbon::standard(g)
        && g.city
            .world
            .camp
            .as_ref()
            .is_some_and(|c| !c.people.is_empty())
}

impl Meadow {
    pub(super) fn tick_finder(&mut self, dt: f32) {
        let count = self.city.world.camp.as_ref().map_or(0, |c| c.people.len());
        let f = &mut self.finder;
        if count != f.count {
            if count > f.count && !self.access.still {
                f.glow = 2.4;
            }
            if count == 0 {
                *f = Finder::default();
            }
            f.count = count;
            self.hud = true;
        }
        if f.glow > 0. || f.marker > 0. {
            self.hud = true;
            f.glow = (f.glow - dt).max(0.);
            f.marker = (f.marker - dt).max(0.);
        }
    }

    pub(super) fn find_settlers(&mut self) {
        let Some(camp) = self
            .city
            .world
            .camp
            .as_ref()
            .filter(|c| !c.people.is_empty())
        else {
            return;
        };
        let site = camp.site;
        let next = if self.finder.site == Some(site) && self.selected == Some(site) {
            match self.follow {
                Some(Focus::Person(id)) => camp.people.keys().copied().find(|&i| i > id),
                None => camp.people.keys().next().copied(),
                _ => None,
            }
        } else {
            None
        };
        self.act(Button::Tool(Inspect));
        self.release_focus();
        self.floors = Default::default();
        self.region = Default::default();
        self.layer = 0;
        self.flight.goal = 0.;
        self.selected = Some(site);
        self.follow = next.map(Focus::Person);
        if next.is_none() {
            self.flight.destination = Some(point(site));
        }
        self.zoom = if next.is_some() { 7. } else { 17. };
        self.actors = true;
        self.finder.site = Some(site);
        self.finder.marker = 2.;
        self.finder.glow = 0.;
    }
}

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if !visible(g) {
        return;
    }
    let camp = g.city.world.camp.as_ref().unwrap();
    let n = camp.people.len();
    let [x, y, w, h] = RECT;
    let hover = over(g.cursor);
    let glow = if hover { 1. } else { g.finder.glow.min(1.) };
    if glow > 0. {
        c.rect(
            [x - 2., y - 2., w + 4., h + 4.],
            [0.42 + 0.5 * glow, 0.28 + 0.38 * glow, 0.08],
        );
    }
    c.button(RECT, "Find settlers", Button::FindSettlers, false);
    c.triangle(
        [[x + 6., y + 22.], [x + 16., y + 6.], [x + 27., y + 22.]],
        GOLD,
    );
    c.triangle(
        [[x + 12., y + 22.], [x + 16., y + 13.], [x + 20., y + 22.]],
        BG,
    );
    c.panel([x + w - 33., y + 4., 28., 21.], GOLD);
    c.center(x + w - 19., y + 6., 0, &n.to_string(), BG);
    if hover {
        let label = if g.finder.site == Some(camp.site) && g.selected == Some(camp.site) {
            match g.follow {
                Some(Focus::Person(id)) if camp.people.keys().any(|&i| i > id) => {
                    "Follow next settler"
                }
                None => "Follow first settler",
                _ => "Center on camp",
            }
        } else {
            "Center on camp"
        };
        let noun = if n == 1 { "settler" } else { "settlers" };
        c.panel([x - 18., y + h + 5., w + 18., 48.], BG);
        c.center(x + 87., y + h + 10., 0, label, GOLD);
        c.center(
            x + 87.,
            y + h + 29.,
            0,
            &format!("{n} {noun} still in camp"),
            WHITE,
        );
    }
    if g.finder.marker > 0. && g.finder.site == Some(camp.site) && g.selected == Some(camp.site) {
        let mut at = point(camp.site);
        if let Some(Focus::Person(id)) = g.follow {
            let Some((mut p, level)) = view::expedition_position(g, id) else {
                return;
            };
            // The HUD projection adds terrain height itself.
            p.y += height(level) - g.relief.rise(p);
            at = p;
        }
        let (a, b) = tutorial::project(g, at + V::Y * 1.1);
        if (12.0..1268.).contains(&a) && (100.0..600.).contains(&b) {
            c.triangle([[a - 10., b - 14.], [a + 10., b - 14.], [a, b + 2.]], BG);
            c.triangle([[a - 8., b - 13.], [a + 8., b - 13.], [a, b]], GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Meadow {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.city.start_frontier().unwrap();
        g.city.edit(5747, 5762, Road);
        g.city.step();
        g.paused = true;
        g
    }
    #[test]
    fn finder_tracks_the_live_camp() {
        let mut g = town();
        g.tick_finder(0.1);
        assert_eq!(g.finder.count, 6);
        let camp = g.city.world.camp.as_ref().unwrap();
        let site = camp.site;
        let ids: Vec<_> = camp.people.keys().copied().collect();
        for size in [(1280, 720), (1920, 1080), (3840, 2054)] {
            g.size = size;
            g.cursor = (1150., 65.);
            panel::draw(&mut g);
            assert!(g.button() == Some(Button::FindSettlers));
            let (menu, _) = g.buttons.iter().find(|(_, b)| *b == Button::Menu).unwrap();
            assert_eq!(menu[0] + menu[2], RECT[0] + RECT[2]);
        }
        g.left_button(true);
        assert_eq!(g.flight.destination, Some(point(site)));
        for id in &ids {
            panel::draw(&mut g);
            g.left_button(true);
            assert!(g.follow == Some(Focus::Person(*id)));
        }
        g.act(Button::FindSettlers);
        assert!(g.follow.is_none() && g.paused);
        let people = &mut g.city.world.camp.as_mut().unwrap().people;
        let saved = people.clone();
        people.retain(|id, _| ids[..3].contains(id));
        g.tick_finder(0.1);
        assert_eq!(g.finder.count, 3);
        g.city.world.camp.as_mut().unwrap().people.clear();
        g.tick_finder(0.1);
        panel::draw(&mut g);
        assert!(g.buttons.iter().all(|(_, b)| *b != Button::FindSettlers));
        g.city.world.camp.as_mut().unwrap().people = saved;
        g.tick_finder(0.1);
        assert!(visible(&g) && g.finder.glow > 0.);
    }
    #[test]
    fn finder_retires_when_founders_move_in() {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.city.world.family_plots = true;
        g.city.start_residential_growth();
        g.city.start_frontier().unwrap();
        let a = tile(44, 46).unwrap();
        g.city.edit(a, a + 7, Road);
        g.city.edit(a + SIDE, a + 4 + 3 * SIDE, Homes);
        g.city.step();
        assert!(visible(&g));
        for _ in 0..7 * 720 {
            g.city.step();
            if g.city
                .world
                .camp
                .as_ref()
                .is_none_or(|c| c.people.is_empty())
            {
                break;
            }
        }
        assert!(g.city.world.economy.residents.len() >= 6);
        assert!(!visible(&g));
    }
    #[test]
    #[ignore = "requires a GPU"]
    fn capture_finder() -> Result<(), Box<dyn std::error::Error>> {
        let terrain = observer_content::read_terrain(
            &include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
            ))[..],
        )?;
        let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/finder-review");
        std::fs::create_dir_all(&out)?;
        let mut g = town();
        g.replace_town(town().city, false);
        g.act(Button::Tool(Inspect));
        let color = gpu.texture(1280, 720, false);
        let depth = gpu.texture(1280, 720, true);
        for name in ["finder", "camp", "settler"] {
            if name != "finder" {
                g.act(Button::FindSettlers);
            }
            g.cursor = if name == "finder" {
                (1150., 65.)
            } else {
                (200., 250.)
            };
            for _ in 0..60 {
                g.tick(1. / 60.);
            }
            g.refresh();
            g.render(&mut gpu, 1280, 720);
            gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
            gpu.save_frame(&color, &out, name)?;
        }
        Ok(())
    }
}
