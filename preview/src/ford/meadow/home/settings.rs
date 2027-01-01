use super::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;
pub(super) const FPS: [u32; 9] = [0, 30, 60, 75, 90, 120, 144, 165, 240];
pub(super) const BG_FPS: [u32; 4] = [5, 15, 30, 0];
pub(super) const SCALE: [u32; 5] = [100, 85, 75, 67, 50];

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub(super) struct SettingsData {
    pub mode: usize,
    pub monitor: usize,
    pub size: usize,
    pub vsync: bool,
    pub fps: usize,
    pub idle: usize,
    pub scale: usize,
    pub overlay: usize,
    pub ui: usize,
    pub quality: [u8; 12],
    pub levels: [u8; 10],
    pub mute: [bool; 10],
    pub duck: bool,
    pub range: usize,
    pub pace: usize,
    pub background: usize,
    pub output: usize,
    pub device: String,
    pub subtitles: bool,
    pub mouse: usize,
    pub wheel: usize,
    pub autosave: usize,
    pub contrast: bool,
}
impl Default for SettingsData {
    fn default() -> Self {
        Self {
            mode: 0,
            monitor: 0,
            size: 0,
            vsync: true,
            fps: 2,
            idle: 1,
            scale: 0,
            overlay: 0,
            ui: 0,
            quality: [2; 12],
            levels: [80, 25, 40, 65, 50, 45, 40, 45, 70, 85],
            mute: [false; 10],
            duck: true,
            range: 0,
            pace: 0,
            background: 0,
            output: 0,
            device: String::new(),
            subtitles: true,
            mouse: 1,
            wheel: 1,
            autosave: 0,
            contrast: false,
        }
    }
}
impl SettingsData {
    pub fn validate(&mut self) {
        for (value, count) in [
            (&mut self.mode, 3),
            (&mut self.size, 7),
            (&mut self.fps, FPS.len()),
            (&mut self.idle, 4),
            (&mut self.scale, 5),
            (&mut self.overlay, 3),
            (&mut self.ui, 7),
            (&mut self.range, 3),
            (&mut self.pace, 3),
            (&mut self.background, 3),
            (&mut self.mouse, 3),
            (&mut self.wheel, 3),
            (&mut self.autosave, 4),
        ] {
            if *value >= count {
                *value = 0
            }
        }
        self.quality.iter_mut().for_each(|v| *v = (*v).min(3));
        self.levels.iter_mut().for_each(|v| *v = (*v).min(100));
    }
    fn placement(&self) -> (usize, usize, usize) {
        (self.mode, self.monitor, self.size)
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Edit {
    Mode,
    Monitor,
    Size,
    Vsync,
    Cap,
    Idle,
    Scale,
    Overlay,
    Ui,
    Reset,
    Recommend,
    Quality,
    Detail(usize),
    Volume(usize),
    Mute(usize),
    Duck,
    Range,
    Pace,
    Background,
    Output,
    Sample,
    Subtitles,
    Mouse,
    Wheel,
    Auto,
    Contrast,
    Advisor,
    Apply,
    Cancel,
    Keep,
    Revert,
    ResetTab,
}
#[derive(Clone)]
pub(super) struct Snapshot {
    prefs: Prefs,
    gray: bool,
    still: bool,
    large: bool,
    advisor: u8,
    level: u8,
    off: [bool; 3],
}
#[derive(Default)]
pub(super) struct Session {
    pub original: Option<Snapshot>,
    pub deadline: Option<Instant>,
    pub reset: bool,
    pub drag: Option<usize>,
    pub monitors: Vec<String>,
    pub devices: Vec<String>,
    pub recommended: u8,
    pub adapter: String,
    pub sample: usize,
    pub advisor: u8,
    pub reset_id: u64,
    pub elapsed: f32,
    pub fps: f32,
    pub frames: u32,
    pub period: f32,
}
impl Meadow {
    pub(crate) fn profile(&self) -> PathBuf {
        self.menu.root.clone()
    }
    pub(crate) fn hardware(&mut self, names: Vec<String>, adapter: wgpu::AdapterInfo) {
        let s = &mut self.menu.session;
        s.monitors = names;
        s.recommended = match adapter.device_type {
            wgpu::DeviceType::DiscreteGpu => 2,
            wgpu::DeviceType::Cpu => 0,
            _ => 1,
        };
        s.adapter = adapter.name;
        s.devices = bells::Bells::outputs();
        if s.devices.is_empty() {
            s.devices.push("System default".into())
        }
        let d = &mut self.menu.prefs.data;
        if d.monitor >= s.monitors.len() {
            d.monitor = 0
        }
        d.output = s.devices.iter().position(|v| v == &d.device).unwrap_or(0);
        self.mix();
    }
    pub(crate) fn display(&self) -> (usize, usize, usize, u64, bool) {
        let s = &self.menu.session;
        let mut d = &self.menu.prefs.data;
        if let Some(old) = &s.original {
            if s.deadline.is_none() {
                d = &old.prefs.data
            }
        }
        (d.mode, d.monitor, d.size, s.reset_id, s.deadline.is_some())
    }
    pub(crate) fn rendering(&self, active: bool) -> (u32, [u8; 12], bool, u32) {
        let d = &self.menu.prefs.data;
        let mut cap = FPS[d.fps];
        let idle = BG_FPS[d.idle];
        if !active && idle > 0 && (cap == 0 || cap > idle) {
            cap = idle
        }
        (SCALE[d.scale], d.quality, d.vsync, cap)
    }
    pub(crate) fn audio_focus(&mut self, focused: bool) {
        self.access.bells.focus(focused)
    }
    pub(in crate::ford::meadow) fn mix(&mut self) {
        let d = &self.menu.prefs.data;
        let levels = std::array::from_fn(|i| if d.mute[i] { 0 } else { d.levels[i] });
        self.access.bells.configure(
            levels,
            d.duck,
            d.range as u8,
            self.menu.session.sample as u8,
            d.background as u8,
            d.output,
            d.pace as u8,
        );
    }
    pub(in crate::ford::meadow) fn remember_voice(&mut self) {
        if self.menu.root.as_os_str().is_empty() {
            return;
        }
        let (vol, pace) = self.access.bells.voice_settings();
        let d = &mut self.menu.prefs.data;
        if vol > 0 {
            d.levels[9] = vol;
            d.mute[9] = false;
        } else {
            d.mute[9] = true;
        }
        d.pace = pace as usize;
        self.persist();
    }
    pub(super) fn begin_options(&mut self) {
        let mode = self.advice_mode();
        let b = &self.access.bells;
        let s = &mut self.menu.session;
        s.advisor = mode;
        s.original = Some(Snapshot {
            prefs: self.menu.prefs.clone(),
            gray: self.access.gray,
            still: self.access.still,
            large: self.access.large,
            advisor: s.advisor,
            level: b.level,
            off: [b.music_off, b.ambience_off, b.voice_off],
        });
    }
    pub(super) fn rollback(&mut self) {
        let s = &mut self.menu.session;
        if let Some(old) = s.original.take() {
            self.menu.prefs = old.prefs;
            self.access.gray = old.gray;
            self.access.still = old.still;
            self.access.large = old.large;
            let b = &mut self.access.bells;
            b.level = old.level;
            [b.music_off, b.ambience_off, b.voice_off] = old.off;
            s.advisor = old.advisor;
        }
        s.sample = 0;
        s.reset = false;
        s.drag = None;
        s.deadline = None;
        self.mix();
        self.menu.buttons.clear();
        self.menu.focus = None;
        self.hud = true;
    }
    fn commit_options(&mut self) {
        self.menu.prefs.full = self.menu.prefs.data.mode == 2;
        self.persist();
        if !self.menu.note.is_empty() {
            self.rollback();
            self.begin_options();
            return;
        }
        let s = &mut self.menu.session;
        if s.reset {
            s.reset_id += 1
        }
        s.reset = false;
        s.deadline = None;
        s.sample = 0;
        let mode = s.advisor;
        if mode != self.advice_mode() {
            self.set_advice_mode(mode)
        }
        self.mix();
        self.begin_options();
        self.menu.buttons.clear();
        self.menu.focus = None;
        self.menu.note = "Settings saved on this PC.".into();
    }
    pub(super) fn seconds_left(&self) -> u64 {
        self.menu
            .session
            .deadline
            .map_or(0, |t| 15u64.saturating_sub(t.elapsed().as_secs()))
    }
    pub(crate) fn check_preview(&mut self) {
        if self.menu.session.deadline.is_some() {
            self.hud = true;
            if self.seconds_left() == 0 {
                self.edit(Edit::Revert, 1)
            }
        }
    }
    pub(super) fn edit(&mut self, op: Edit, step: i32) {
        use Edit::*;
        let Settings(tab) = self.menu.page else {
            return;
        };
        self.hud = true;
        self.menu.note.clear();
        let m = &mut self.menu;
        let s = &mut m.session;
        let p = &mut m.prefs;
        let d = &mut p.data;
        let b = &mut self.access.bells;
        let cycle = |i: usize, n: usize| (i as i32 + step).rem_euclid(n.max(1) as i32) as usize;
        match op {
            Cancel | Revert => {
                self.rollback();
                self.begin_options();
                self.menu.note = "Changes discarded.".into();
                return;
            }
            Apply => {
                if !s.reset
                    && s.original
                        .as_ref()
                        .is_some_and(|o| o.prefs.data.placement() != d.placement())
                {
                    s.deadline = Some(Instant::now());
                    s.drag = None;
                    m.buttons.clear();
                    m.focus = None;
                } else {
                    self.commit_options()
                }
                return;
            }
            Keep => {
                if self.seconds_left() > 0 {
                    self.commit_options()
                } else {
                    self.edit(Revert, 1)
                }
                return;
            }
            Mode => {
                s.reset = false;
                d.mode = cycle(d.mode, 3)
            }
            Monitor => {
                s.reset = false;
                d.monitor = cycle(d.monitor, s.monitors.len())
            }
            Size => {
                s.reset = false;
                d.size = cycle(d.size, 7)
            }
            Reset => {
                d.mode = 0;
                d.monitor = 0;
                d.size = 0;
                s.reset = true;
                m.note = "Apply to center the window on the primary display.".into()
            }
            Vsync => d.vsync ^= true,
            Cap => d.fps = cycle(d.fps, 9),
            Idle => d.idle = cycle(d.idle, 4),
            Scale => d.scale = cycle(d.scale, 5),
            Overlay => d.overlay = cycle(d.overlay, 3),
            Ui => d.ui = cycle(d.ui, 7),
            Quality => d.quality = [cycle(d.quality[0] as usize, 4) as u8; 12],
            Detail(i) => d.quality[i] = cycle(d.quality[i] as usize, 4) as u8,
            Recommend => {
                d.quality = [s.recommended; 12];
                d.scale = 2 - s.recommended as usize;
            }
            Volume(i) | Mute(i) => {
                if matches!(op, Mute(_)) {
                    d.mute[i] = !(d.mute[i]
                        || match i {
                            0 => b.level == 0,
                            1 => b.music_off,
                            2 => b.ambience_off,
                            9 => b.voice_off,
                            _ => false,
                        })
                } else {
                    d.levels[i] = (d.levels[i] as i32 + step).clamp(0, 100) as u8;
                    d.mute[i] = false
                }
                match i {
                    0 => b.level = 2,
                    1 => b.music_off = false,
                    2 => b.ambience_off = false,
                    9 => b.voice_off = false,
                    _ => {}
                }
            }
            Duck => d.duck ^= true,
            Range => d.range = cycle(d.range, 3),
            Pace => d.pace = cycle(d.pace, 3),
            Background => d.background = cycle(d.background, 3),
            Output => {
                d.output = cycle(d.output, s.devices.len());
                d.device = s.devices.get(d.output).cloned().unwrap_or_default()
            }
            Sample => s.sample = cycle(s.sample, 9),
            Subtitles => d.subtitles ^= true,
            Mouse => d.mouse = cycle(d.mouse, 3),
            Wheel => d.wheel = cycle(d.wheel, 3),
            Auto => d.autosave = cycle(d.autosave, 4),
            Contrast => d.contrast ^= true,
            Advisor => s.advisor = cycle(s.advisor as usize, 3) as u8,
            ResetTab => {
                let old = d.clone();
                let def = SettingsData::default();
                match tab {
                    0 => {
                        d.mode = 0;
                        d.monitor = 0;
                        d.size = 0;
                        d.vsync = true;
                        d.fps = 2;
                        d.idle = 1;
                        d.scale = 0;
                        d.overlay = 0;
                        s.reset = false
                    }
                    1 => {
                        d.levels = def.levels;
                        d.mute = def.mute;
                        d.duck = true;
                        d.range = 0;
                        d.pace = 0;
                        d.background = 0;
                        d.output = 0;
                        d.device.clear();
                        b.level = 2;
                        b.music_off = false;
                        b.ambience_off = false;
                        b.voice_off = false;
                        s.sample = 0
                    }
                    2 => {
                        p.speed = 1;
                        d.autosave = 0;
                        s.advisor = 0
                    }
                    3 => {
                        p.keys = options::KEYS.map(|k| k.0);
                        d.mouse = 1;
                        d.wheel = 1
                    }
                    4 => d.quality = def.quality,
                    _ => {
                        d.ui = 0;
                        d.subtitles = true;
                        d.contrast = false;
                        self.access.gray = false;
                        self.access.still = false;
                        self.access.large = false
                    }
                }
                if old.ui != d.ui {
                    m.focus = None
                }
            }
        }
        if tab == 1 {
            self.mix()
        }
    }
}

impl Meadow {
    pub(in crate::ford::meadow) fn sensitivity(&self, wheel: bool) -> f32 {
        let d = &self.menu.prefs.data;
        [0.65, 1., 1.5][if wheel { d.wheel } else { d.mouse }]
    }
    pub(in crate::ford::meadow) fn captions(&self) -> bool {
        self.menu.prefs.data.subtitles
    }
    pub(in crate::ford::meadow) fn ui_factor(&self) -> f32 {
        let i = self.menu.prefs.data.ui;
        if i == 0 {
            return 1.;
        }
        let fit = (self.size.0 as f32 / 1280.).min(self.size.1 as f32 / 720.);
        let percent = [100, 75, 85, 100, 115, 125, 150][i];
        (1.5 * percent as f32 / 100. / fit).clamp(0.48, 1.)
    }
    pub(in crate::ford::meadow) fn preferences_tick(&mut self, dt: f32) {
        let play = self.menu.playing
            && !self.paused
            && !self.menu_open()
            && !self.guided()
            && !self.in_district
            && self.studio.draft.is_none();
        let s = &mut self.menu.session;
        if self.menu.prefs.data.overlay != 0 {
            s.period += dt;
            s.frames += 1;
            if s.period >= 0.5 {
                s.fps = s.frames as f32 / s.period;
                s.frames = 0;
                s.period = 0.;
                self.hud = true
            }
        }
        let interval = self.menu.prefs.data.autosave;
        if play
            && self.menu.review.is_none()
            && interval != 0
            && (self.realm.is_some()
                || !self.menu.autosave.occupied
                || self.menu.autosave.stamp.is_some())
            && !self.menu.root.as_os_str().is_empty()
        {
            s.elapsed += dt;
            if s.elapsed >= 300. * interval as f32 {
                s.elapsed = 0.;
                if let Err(e) = if self.realm.is_some() {
                    self.save_realm()
                } else {
                    self.save_town(&self.menu.root.join("autosave"))
                } {
                    self.message = e;
                    self.hud = true
                }
            }
        }
    }
    pub(in crate::ford::meadow) fn show_interface(&self, g: &mut Gpu, mut mesh: Vec<[f32; 6]>) {
        let d = &self.menu.prefs.data;
        if d.contrast {
            for v in &mut mesh {
                if v[3] <= -4. {
                    let adjust = |x: f32| if x < 0.2 { x * 0.4 } else { (x * 1.35).min(1.) };
                    v[3] = -4. - adjust(-4. - v[3]);
                    v[4] = adjust(v[4]);
                    v[5] = adjust(v[5]);
                }
            }
        }
        if d.overlay != 0 {
            use super::super::super::ui::{Canvas, BG, GOLD};
            let mut c = Canvas::<Action>::new(
                2. * self.scale() / self.size.0 as f32,
                2. * self.scale() / self.size.1 as f32,
            );
            let fps = self.menu.session.fps;
            let txt = if d.overlay == 1 {
                format!("{fps:.0} FPS")
            } else {
                format!(
                    "{fps:.0} FPS   {:.1} ms   {}x{}   {}%",
                    1000. / fps.max(1.),
                    self.size.0,
                    self.size.1,
                    SCALE[d.scale]
                )
            };
            let w = super::super::super::ui::width(0, &txt) + 16.;
            c.panel([1275. - w, 49., w, 24.], BG);
            c.text(1283. - w, 53., 0, &txt, GOLD);
            for v in &mut c.mesh {
                v[2] -= 0.05;
            }
            mesh.extend(c.mesh);
        }
        g.overlay(&mesh);
    }
}
