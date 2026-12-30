//! Remember the normal window separately from temporary display previews.
use serde_json::{json, Value};
use std::{fs, io, path::PathBuf};
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::EventLoop,
    monitor::MonitorHandle,
    window::{Fullscreen, Window, WindowBuilder},
};

const PRESETS: [(u32, u32); 6] = [
    (960, 540),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];

struct Screen {
    name: String,
    origin: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
}

impl From<&MonitorHandle> for Screen {
    fn from(m: &MonitorHandle) -> Self {
        Self {
            name: m.name().unwrap_or_default(),
            origin: m.position(),
            size: m.size(),
            scale: m.scale_factor(),
        }
    }
}

// Position refers to the outer title bar. Dimensions refer to the drawable area.
// Use coordinates local to the monitor so reordering displays is harmless.
#[derive(Clone, Debug, PartialEq)]
struct Normal {
    monitor: String,
    offset: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
    maximized: bool,
}

impl Normal {
    fn read(data: &[u8]) -> Option<Self> {
        let v: Value = serde_json::from_slice(data).ok()?;
        let scale = v["scale"].as_f64()?;
        let w = u32::try_from(v["width"].as_u64()?).ok()?;
        let h = u32::try_from(v["height"].as_u64()?).ok()?;
        if !(0.25..=10.).contains(&scale) || w < 320 || h < 180 {
            return None;
        }
        Some(Self {
            monitor: v["monitor"].as_str()?.to_owned(),
            offset: PhysicalPosition::new(
                v["x"].as_i64()?.try_into().ok()?,
                v["y"].as_i64()?.try_into().ok()?,
            ),
            size: PhysicalSize::new(w, h),
            scale,
            maximized: v["maximized"].as_bool()?,
        })
    }

    fn json(&self) -> Value {
        json!({"monitor":self.monitor,"x":self.offset.x,"y":self.offset.y,"width":self.size.width,"height":self.size.height,"scale":self.scale,"maximized":self.maximized})
    }

    fn fit(screen: &Screen, saved: Option<&Self>, preset: usize, frame: (u32, u32)) -> Self {
        let stored = saved.filter(|_| preset == 0);
        let fixed = preset.checked_sub(1).and_then(|i| PRESETS.get(i));
        let axis = |span: u32, border: u32, fixed: Option<u32>, old: u32, pos: i32| {
            let available = span.saturating_sub(border).max(1);
            let ratio = stored.map_or(1., |s| screen.scale / s.scale);
            let length = if let Some(px) = fixed {
                px
            } else if stored.is_some() {
                (old as f64 * ratio).round() as u32
            } else {
                (span as f64 * 0.8).round() as u32
            };
            let length = length.clamp(1, available);
            let limit = (available - length).min(i32::MAX as u32) as i32;
            let start = if stored.is_some_and(|s| s.monitor == screen.name) {
                ((pos as f64 * ratio).round() as i32).clamp(0, limit)
            } else {
                limit / 2
            };
            (start, length)
        };
        let (x, w) = axis(
            screen.size.width,
            frame.0,
            fixed.map(|p| p.0),
            stored.map_or(0, |s| s.size.width),
            stored.map_or(0, |s| s.offset.x),
        );
        let (y, h) = axis(
            screen.size.height,
            frame.1,
            fixed.map(|p| p.1),
            stored.map_or(0, |s| s.size.height),
            stored.map_or(0, |s| s.offset.y),
        );
        Self {
            monitor: screen.name.clone(),
            offset: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(w, h),
            scale: screen.scale,
            maximized: stored.is_some_and(|s| s.maximized),
        }
    }

    fn position(&self, screen: &Screen) -> PhysicalPosition<i32> {
        PhysicalPosition::new(
            screen.origin.x.saturating_add(self.offset.x),
            screen.origin.y.saturating_add(self.offset.y),
        )
    }

    fn observe(
        &mut self,
        screen: &Screen,
        pos: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
        maximized: bool,
        minimized: bool,
    ) {
        if minimized || size.width == 0 || size.height == 0 {
            return;
        }
        if maximized {
            // A move to a second monitor while maximized must preserve restore size.
            *self = Self::fit(screen, Some(self), 0, (0, 0));
            self.maximized = true;
        } else {
            self.maximized = false;
            self.offset = PhysicalPosition::new(
                pos.x.saturating_sub(screen.origin.x),
                pos.y.saturating_sub(screen.origin.y),
            );
            self.size = size;
            self.monitor.clone_from(&screen.name);
            self.scale = screen.scale;
        }
    }
}

pub(crate) struct Placement {
    root: PathBuf,
    screens: Vec<Screen>,
    normal: Normal,
    tracking: bool,
    pending: bool,
}

impl Placement {
    pub(crate) fn new(events: &EventLoop<()>, root: PathBuf) -> Self {
        let path = root.join("window.json");
        let saved = fs::metadata(&path)
            .ok()
            .filter(|m| m.len() < 4096)
            .and_then(|_| fs::read(path).ok())
            .and_then(|data| Normal::read(&data));
        let primary = events.primary_monitor();
        let mut screens: Vec<_> = events
            .available_monitors()
            .map(|m| Screen::from(&m))
            .collect();
        screens.sort_by(|a, b| a.name.cmp(&b.name));
        let fallback = Screen {
            name: String::new(),
            origin: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(1600, 900),
            scale: 1.,
        };
        let screen = saved
            .as_ref()
            .and_then(|s| screens.iter().find(|m| m.name == s.monitor))
            .or_else(|| {
                screens
                    .iter()
                    .find(|m| primary.as_ref().is_some_and(|p| p.position() == m.origin))
            })
            .or_else(|| screens.first())
            .unwrap_or(&fallback);
        let normal = Normal::fit(screen, saved.as_ref(), 0, (0, 0));
        Self {
            root,
            screens,
            normal,
            tracking: false,
            pending: false,
        }
    }

    pub(crate) fn names(&self) -> Vec<String> {
        std::iter::once("Automatic".to_owned())
            .chain(
                self.screens
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("{}  {}x{}", i + 1, s.size.width, s.size.height)),
            )
            .collect()
    }

    pub(crate) fn builder(&self, builder: WindowBuilder) -> WindowBuilder {
        let mut b = builder.with_inner_size(self.normal.size);
        if let Some(m) = self.screens.iter().find(|s| s.name == self.normal.monitor) {
            b = b.with_position(self.normal.position(m));
        }
        b.with_maximized(self.normal.maximized)
    }

    pub(crate) fn apply(
        &mut self,
        window: &Window,
        mode: usize,
        monitor: usize,
        size: usize,
        reset: bool,
        preview: bool,
    ) {
        self.tracking = mode == 0 && size == 0 && !preview;
        self.pending = self.tracking;
        let target = monitor
            .checked_sub(1)
            .and_then(|i| self.screens.get(i))
            .map_or(&self.normal.monitor, |s| &s.name);
        // Obtain fresh handles in case a display was removed since the menu opened.
        let selected = window
            .available_monitors()
            .find(|m| !reset && m.name().as_ref() == Some(target))
            .or_else(|| window.primary_monitor())
            .or_else(|| window.current_monitor());
        if mode == 2 {
            window.set_fullscreen(Some(Fullscreen::Borderless(selected)));
            return;
        }
        // The builder has already applied this on startup. Avoid a visible
        // maximize/restore cycle and do not disturb Windows' normal bounds.
        if self.tracking
            && !reset
            && self.normal.maximized
            && window.is_maximized()
            && window.fullscreen().is_none()
            && window.is_decorated()
            && target == &self.normal.monitor
            && window.current_monitor() == selected
        {
            return;
        }
        if window.fullscreen().is_some() {
            window.set_fullscreen(None);
        }
        if window.is_maximized() {
            window.set_maximized(false);
        }
        if window.is_decorated() != (mode == 0) {
            window.set_decorations(mode == 0);
        }
        let Some(m) = selected else {
            return;
        };
        let screen = Screen::from(&m);
        let outer = window.outer_size();
        let inner = window.inner_size();
        let frame = (
            outer.width.saturating_sub(inner.width),
            outer.height.saturating_sub(inner.height),
        );
        let p = Normal::fit(&screen, (!reset).then_some(&self.normal), size, frame);
        window.set_outer_position(p.position(&screen));
        let _ = window.request_inner_size(p.size);
        if p.maximized && mode == 0 {
            window.set_maximized(true);
        }
        if self.tracking {
            self.normal = p;
        }
    }

    pub(crate) fn track(&mut self, window: &Window, event: &WindowEvent) {
        if !self.tracking {
            return;
        }
        match event {
            WindowEvent::Moved(_)
            | WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. } => self.pending = true,
            WindowEvent::RedrawRequested | WindowEvent::CloseRequested if self.pending => {
                self.pending = false;
                if window.fullscreen().is_some() {
                    return;
                }
                if let (Some(m), Ok(pos)) = (window.current_monitor(), window.outer_position()) {
                    self.normal.observe(
                        &Screen::from(&m),
                        pos,
                        window.inner_size(),
                        window.is_maximized(),
                        window.is_minimized() == Some(true),
                    );
                }
            }
            _ => {}
        }
    }

    fn store(&self) -> io::Result<()> {
        let tmp = self.root.join(format!("window-{}.tmp", std::process::id()));
        fs::create_dir_all(&self.root)?;
        fs::write(&tmp, self.normal.json().to_string())?;
        fs::rename(tmp, self.root.join("window.json"))
    }

    pub(crate) fn save(&self) {
        if let Err(e) = self.store() {
            eprintln!("Could not save window placement: {e}");
        }
    }
}

#[cfg(test)]
mod tests;
