//! A tour owns only camera timing and the IDs matched when the viewer pressed Start.
use super::super::ui::{Canvas, BG, GOLD, WHITE};
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Start,
    Duration,
    Next,
    Relax,
}
use Action::*;

#[derive(Default)]
pub(super) struct State {
    pool: Vec<u64>,
    seen: BTreeSet<u64>,
    duration: usize,
    elapsed: f32,
    shot: usize,
    manual: bool,
}
impl State {
    pub(super) fn active(&self) -> bool {
        !self.pool.is_empty()
    }
    pub(super) fn seconds(&self) -> u32 {
        [15, 30, 60, 8][self.duration]
    }
    pub(super) fn stop(&mut self) {
        *self = Self {
            duration: self.duration,
            ..Default::default()
        };
    }
    pub(super) fn manual(&mut self) {
        self.manual = true;
    }
}

fn available(g: &Meadow, id: u64) -> bool {
    g.city
        .world
        .economy
        .residents
        .get(&id)
        .is_some_and(|r| r.at < SIZE && r.next < SIZE && !g.city.riding(id))
}
impl Meadow {
    fn subject(&self, pool: &[u64]) -> Option<u64> {
        // Visit every eligible match once per round. Re-evaluate live events at each cut.
        let city = &self.city;
        let current = self
            .observation
            .selected
            .filter(|&id| available(self, id) && self.observing());
        let activity = current.map(|id| city.activity(id));
        pool.iter()
            .copied()
            .filter(|&id| available(self, id))
            .max_by_key(|&id| {
                let r = &city.world.economy.residents[&id];
                let action = city.activity(id);
                (
                    Some(id) != current,
                    !self.tour.seen.contains(&id),
                    Some(action) != activity,
                    r.leisure || r.shopping || r.basket > 0 || action == "Delivering furnishings",
                    r.at != r.next,
                    city.world.journals.favorites.contains(&id),
                    id,
                )
            })
    }
    pub(super) fn tour_place(&mut self, mut pool: Vec<u64>) {
        pool.retain(|&id| available(self, id));
        let Some(first) = self.subject(&pool) else {
            self.message = "No available walkers at this property".into();
            return;
        };
        self.start_observing(first);
        self.switch_view();
        self.tour.pool = pool;
        self.tour.seen.insert(first);
        self.direct_tour(0.);
    }
    pub(super) fn tour_action(&mut self, action: Action) {
        self.hud = true;
        match action {
            Duration => self.tour.duration = (self.tour.duration + 1) % 4,
            Relax => {
                self.toggle_camera_option(KeyCode::KeyV);
            }
            Start => {
                let pool = people::rows(self)
                    .into_iter()
                    .map(|(_, id)| id)
                    .filter(|&id| available(self, id))
                    .collect::<Vec<_>>();
                let Some(id) = self.subject(&pool) else {
                    self.message = "No available walkers in these results".into();
                    return;
                };
                self.people_action(people::Action::Watch(id));
                self.switch_view();
                self.tour.pool = pool;
                self.tour.seen.insert(id);
                self.direct_tour(0.);
            }
            Next if self.tour.active() => {
                let Some(id) = self.subject(&self.tour.pool) else {
                    self.finish_observing(true);
                    return;
                };
                if self.tour.seen.contains(&id) {
                    self.tour.seen.clear();
                }
                self.tour.seen.insert(id);
                if Some(id) != self.observation.selected {
                    self.visit = None;
                    self.checkout = None;
                    self.observation.selected = Some(id);
                    self.follow = Some(Focus::Person(id));
                }
                self.tour.shot = (self.tour.shot + 1) % 3;
                self.tour.elapsed = 0.;
                self.tour.manual = false;
                self.actors = true;
                self.mark = true;
            }
            Next => {}
        }
    }
    pub(super) fn direct_tour(&mut self, dt: f32) {
        if !self.paused {
            self.tour.elapsed += dt;
        }
        if self.tour.elapsed >= self.tour.seconds() as f32
            || !self
                .observation
                .selected
                .is_some_and(|id| available(self, id))
        {
            self.tour_action(Next);
            if !self.tour.active() {
                return;
            }
        }
        let t = self.tour.elapsed / self.tour.seconds() as f32;
        let ease = if self.access.still {
            0.5
        } else {
            t * t * (3. - 2. * t)
        };
        if !self.tour.manual {
            let (angle, pitch, distance) = match self.tour.shot {
                0 => (-0.32 + 0.58 * ease, 0.12, 1.66 - 0.32 * ease),
                1 => (1.22 - 0.72 * ease, 0.25 + 0.14 * ease, 1.9),
                _ => (-0.9 + 0.45 * ease, 0.76 - 0.52 * ease, 2.15 - 0.48 * ease),
            };
            self.frame_tour(angle, pitch, distance);
        }
        self.hud = true;
    }
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow, id: u64, hidden: bool) {
    let duration = g.tour.seconds() as f32;
    let elapsed = g.tour.elapsed;
    if !hidden {
        ribbon::frame(c, [165., 624., 950., 74.]);
        c.fitted(184., 635., 278., 0, &g.city.resident_name(id), GOLD);
        c.fitted(
            184.,
            661.,
            278.,
            0,
            g.visit.map_or_else(|| g.city.activity(id), |v| v.action),
            WHITE,
        );
        c.button(
            [478., 642., 118., 36.],
            if g.paused { "Resume" } else { "Pause" },
            Button::Play,
            false,
        );
        c.button(
            [606., 642., 151., 36.],
            "Next   N",
            Button::Tour(Next),
            false,
        );
        c.button(
            [767., 642., 171., 36.],
            "Hide UI   V",
            Button::Tour(Relax),
            false,
        );
        c.button(
            [948., 642., 148., 36.],
            "Exit   Esc",
            Button::Follow(Focus::Person(id)),
            false,
        );
        c.rect([182., 688., 915. * elapsed / duration, 2.], GOLD);
    }
    // Close the frame over long jumps instead of flying through the map.
    if !g.access.still && !g.paused {
        let edge = elapsed.min(duration - elapsed);
        if edge < 0.45 {
            let t = (1. - edge / 0.45).clamp(0., 1.);
            let h = 0.5 * g.size.1 as f32 / g.scale();
            let d = h * t * t * (3. - 2. * t);
            for y in [360. - h, 360. + h - d] {
                c.rect([-4096., y, 8192., d + 1.], BG);
            }
        }
    }
}
