//! Rebuild a practice town from the lesson script and only the player's strokes.
//! No town slots, regular undo history or world saves are involved.
use super::*;
use advanced::*;
use field::*;
use foundations::*;
use std::path::Path;

pub(crate) const TITLES: [(&str, &str); 11] = [
    ("First settlement", "Roads, homes and the first market"),
    ("Three communities", "Plot ownership, halls and treetops"),
    (
        "People and families",
        "Follow a worker through a career change",
    ),
    ("Roads and trade", "Draw routes and trace the supply chain"),
    (
        "Civic buildings",
        "Compare styles, staffing and local bonuses",
    ),
    ("Neighbors and diplomacy", "Visit Haven and send a caravan"),
    (
        "Frontier defense",
        "Scout ruins, manage threats and recover a relic",
    ),
    (
        "Generations",
        "Read deeds, explore the museum and set goals",
    ),
    ("Surviving a crisis", "Feed families and reconnect the farm"),
    (
        "Managing the treasury",
        "Test funding, credit and debt recovery",
    ),
    (
        "Governing a realm",
        "Appoint a citizen and negotiate a pact",
    ),
];
type Step = (Task, &'static str, &'static str);
pub(super) const COURSE: [&[Step]; 11] = [
    ONE, TWO, THREE, FOUR, FIVE, SIX, SEVEN, EIGHT, NINE, TEN, ELEVEN,
];
type Drag = (usize, Id, Id, Vec<[i32; 2]>);
#[derive(Default, Clone)]
pub(crate) struct Progress {
    pub(crate) step: Option<usize>,
    pub(crate) completed: bool,
    pub(crate) mastered: bool,
    pub(super) applied: bool,
    pub(crate) skipped: bool,
    pub(super) branch: u8,
    strokes: Vec<Drag>,
    tick: u64,
}
impl Progress {
    pub(crate) fn read(root: &Path, n: u8) -> Option<Self> {
        if root.as_os_str().is_empty() {
            return None;
        }
        let file = root.join(format!("lessons/{n}.json"));
        if file.metadata().ok()?.len() > 1_000_000 {
            return None;
        }
        let mut data: serde_json::Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
        let fields = data.as_array_mut()?;
        let branch = if fields.len() == 9 {
            u8::try_from(fields.pop()?.as_u64()?).ok()?
        } else {
            0
        };
        let applied = if fields.len() == 8 {
            fields.pop()?.as_bool()?
        } else {
            false
        };
        let mastered = if fields.len() == 7 {
            fields.pop()?.as_bool()?
        } else {
            false
        };
        let (version, step, completed, skipped, strokes, tick): (
            u8,
            Option<usize>,
            bool,
            bool,
            Vec<Drag>,
            u64,
        ) = serde_json::from_value(data).ok()?;
        if !(1..=3).contains(&version) {
            return None;
        }
        if version < 3 && step.is_some() && (2..=8).contains(&n) {
            // Revised scripts cannot replay strokes against obsolete tasks.
            return Some(Self {
                completed,
                mastered,
                skipped,
                ..Default::default()
            });
        }
        let script = COURSE[n as usize - 1];
        if step.is_some_and(|i| i >= script.len())
            || strokes.len() > 256
            || strokes.iter().any(|(i, a, b, k)| {
                let Some((Paint(x, z, u, v), _, _)) = script.get(*i) else {
                    return true;
                };
                let inside = |x1, z1| (*x..=*u).contains(&x1) && (*z..=*v).contains(&z1);
                *i > step.unwrap_or(0)
                    || ![a, b]
                        .iter()
                        .all(|&&id| inside((id % SIDE).into(), (id / SIDE).into()))
                    || k.len() > 4096
                    || k.iter().any(|[a, b]| !inside(a / 200, b / 200))
            })
        {
            return None;
        }
        Some(Self {
            step,
            completed,
            mastered,
            applied,
            branch,
            skipped,
            strokes,
            tick,
        })
    }
    pub(crate) fn save(&self, root: &Path, n: u8) -> std::io::Result<()> {
        if root.as_os_str().is_empty() {
            return Ok(());
        }
        let path = root.join("lessons");
        fs::create_dir_all(&path)?;
        let tmp = path.join(format!("{n}.pending"));
        fs::write(
            &tmp,
            serde_json::to_vec(&(
                3,
                self.step,
                self.completed,
                self.skipped,
                &self.strokes,
                self.tick,
                self.mastered,
                self.applied,
                self.branch,
            ))?,
        )?;
        fs::rename(tmp, path.join(format!("{n}.json")))
    }
}
#[derive(Default)]
pub(crate) struct Training {
    pub(super) arrival: bool,
    pub(super) opening: bool,
    pub(super) journey: u8,
    pub(super) completed: u16,
    pub(super) resume: u8,
    pub(super) before: [i64; 4],
    pub(super) decision: u8,
    pub(super) practiced: bool,
    pub(in crate::ford::meadow) can_review: bool,
    pub(in crate::ford::meadow) view: Option<camera::ViewStep>,
    pub(crate) number: u8,
    pub(crate) previous: Option<Box<Meadow>>,
    pub(super) progress: Progress,
    pub(super) error: &'static str,
    pub(super) attempts: u8,
    pub(super) answered: Option<bool>,
    pub(super) shipment: Option<(Id, Id, u32, u64)>,
    pub(super) start_tick: u64,
    pub(super) bend: Option<Vec<[i32; 2]>>,
    pub(super) hint: bool,
    pub(super) practical: bool,
    pub(super) practice_road_built: bool,
    restoring: bool,
    pub(crate) failed: bool,
}
impl Meadow {
    pub(super) fn steps(&self) -> &'static [Step] {
        if let Some(s) = self.journey_steps() {
            s
        } else if self.founding_lesson() {
            settlement::FOUNDING
        } else if self.settlement() {
            settlement::OPENING
        } else if self.training.number == 0 {
            STEPS
        } else {
            COURSE[self.training.number as usize - 1]
        }
    }
    pub(crate) fn lesson_line(&self, i: usize) -> usize {
        if self.training.journey != 0 {
            return MAIN_VOICE
                + settlement::VOICE.len()
                + journey::LESSONS[..self.training.journey as usize - 1]
                    .iter()
                    .map(|s| s.len())
                    .sum::<usize>()
                + i;
        }
        if let Some(step) = self.view_step() {
            return MAIN_VOICE + 35 + step as usize;
        }
        if self.training.number == 0 {
            if let Some((index, ..)) = self.report_prompt() {
                if self.settlement() && index == 0 {
                    return MAIN_VOICE + 31;
                }
                return REPORT_START + index;
            }
            if self.founding_lesson() {
                if i == 0 {
                    return line(0, self.paused);
                }
                if i == 6 && self.paused {
                    return MAIN_VOICE + 30;
                }
                return MAIN_VOICE + [0, 0, 1, 2, 3, 5, 6, 29][i];
            }
            if self.settlement() {
                return MAIN_VOICE
                    + if self.paused && matches!(self.steps()[i].0, Wait) {
                        30
                    } else {
                        i
                    };
            }
            // Reuse the chapter's Freehand explanation and the gold-line drag cue.
            if matches!(STEPS[i].0, Choose(RoadShape(2))) {
                let roads = COURSE[3];
                let index = roads
                    .iter()
                    .position(|s| matches!(s.0, Choose(RoadShape(2))))
                    .unwrap();
                return CLIPS.len() + COURSE[..3].iter().map(|s| s.len()).sum::<usize>() + index;
            }
            if self.practice_road() {
                return line(2, self.paused);
            }
            return line(i, self.paused);
        }
        CLIPS.len()
            + COURSE[..self.training.number as usize - 1]
                .iter()
                .map(|s| s.len())
                .sum::<usize>()
            + i
    }
    pub(super) fn record_drag(&mut self, i: usize, a: Id, b: Id, k: Vec<[i32; 2]>) {
        if self.training.number != 0 && !self.training.restoring {
            let strokes = &mut self.training.progress.strokes;
            if !strokes
                .iter()
                .any(|(step, x, y, _)| (*step, *x, *y) == (i, a, b))
            {
                strokes.push((i, a, b, k));
            }
        }
    }
    pub(crate) fn checkpoint(&mut self) {
        let t = &mut self.training;
        if t.number == 0 || t.restoring {
            return;
        }
        t.progress.step = self.lesson;
        t.progress.tick = self.city.world.ticks;
        t.failed = t.progress.save(&self.menu.root, t.number).is_err();
    }
    pub(super) fn exit_chapter(&mut self, done: bool, skip: bool) {
        if done {
            self.lesson = None;
            self.training.progress.strokes.clear();
            self.training.progress.completed = true;
            self.training.progress.applied = false;
        }
        self.training.progress.skipped = skip;
        self.checkpoint();
        self.restore_town();
    }
    pub(crate) fn begin_chapter(&mut self, n: u8, mut p: Progress, resume: bool) -> bool {
        if !resume {
            p = Progress {
                completed: p.completed,
                mastered: p.mastered,
                ..Default::default()
            };
        }
        self.start_extended_tour();
        if n <= 5 {
            foundations::prepare(self, n);
        } else if n <= 8 {
            advanced::prepare(self, n);
        } else {
            field::prepare(self, n);
        }
        self.lesson = Some(0);
        self.training.number = n;
        self.training.restoring = true;
        self.training.progress.branch = p.branch;
        self.paused = true;
        self.refresh();
        let end = p.step.unwrap_or(0);
        for i in 0..=end {
            if self.lesson != Some(i) {
                return false;
            }
            match self.steps()[i].0 {
                Paint(..) => {
                    for (_, a, b, k) in p.strokes.iter().filter(|d| d.0 == i) {
                        if self.lesson != Some(i) {
                            return false;
                        }
                        if self.shaped() {
                            if i == end || k.len() < 2 || self.city.lay_road(k, self.tool).is_err()
                            {
                                return false;
                            }
                            self.advance();
                        } else {
                            self.finish_lesson_stroke(*a, *b);
                        }
                    }
                }
                Choose(b) if i < end => {
                    self.lesson_action(field::resolve(self, b));
                    self.tick(1.);
                }
                Run(id) if i < end || p.tick > self.city.world.ticks => {
                    self.lesson_action(Play);
                    for _ in 0..4096 {
                        if self.lesson != Some(i) || (i == end && self.city.world.ticks >= p.tick) {
                            break;
                        }
                        self.tick(if id == 4 {
                            1. / self.speed as f32
                        } else {
                            1. / 12.
                        });
                    }
                    self.paused = true;
                }
                _ => {}
            }
        }
        if self.lesson != Some(end) {
            return false;
        }
        if p.applied && end + 1 == self.steps().len() {
            self.training.answered = Some(true);
            self.apply_challenge(n);
        }
        self.training.restoring = false;
        p.skipped = false;
        self.training.progress = p;
        self.refresh();
        true
    }
}
#[test]
fn narrated_course() {
    assert_eq!(
        COURSE.iter().map(|s| s.len()).sum::<usize>(),
        narration::TRACKS.len()
    );
    assert!(narration::TRACKS.iter().all(|b| b.len() > 1000));
}

impl Meadow {
    #[cfg(test)]
    pub(crate) fn lesson_count(&self) -> usize {
        self.steps().len()
    }
    pub(crate) fn exercise_step(&mut self) {
        let i = self.lesson.unwrap();
        let (task, title, _) = self.guided_step(i);
        panel::draw(self);
        match task {
            Choose(_) | Run(_) => {
                let b = if let Choose(b) = task { b } else { Play };
                let b = field::resolve(self, b);
                let ([x, y, w, h], _) = self
                    .buttons
                    .iter()
                    .find(|(_, v)| *v == b)
                    .unwrap_or_else(|| panic!("missing {title} step {i}"));
                self.cursor = (*x + *w / 2., *y + *h / 2.);
                assert!(self.button() == Some(b), "blocked {title}");
                self.left_button(true);
                self.left_button(false);
                for _ in 0..500 {
                    self.tick(1.);
                    if self.lesson != Some(i) {
                        break;
                    }
                }
            }
            Paint(x, z, u, v) => {
                self.cursor = project(self, point(tile(x, z).unwrap()));
                self.left_button(true);
                if self.shaped() && self.path.mode == 2 {
                    self.cursor = project(self, point(tile(51, 43).unwrap()));
                    self.road_sample(tile(51, 43).unwrap());
                }
                self.cursor = project(self, point(tile(u, v).unwrap()));
                self.hover = self.hit();
                self.left_button(false);
            }
            _ => unreachable!(),
        }
        assert_ne!(
            self.lesson,
            Some(i),
            "stuck {title} tick {}",
            self.city.world.ticks
        );
    }
}
