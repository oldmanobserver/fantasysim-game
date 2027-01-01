//! Coalesce rapid manual selections. Automatic milestones let the current
//! recording finish before starting the next cue, without blocking gameplay.
use super::{Bells, Line};
use crate::ford::meadow::tutorial::duration;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Speech {
    pub(super) line: Line,
    pub(super) words: Option<Arc<str>>,
    pub(super) take: u64,
    pub(super) volume: u8,
    pub(super) slow: bool,
    pub(super) fast: bool,
    pub(super) gain: u8,
    pub(super) output: usize,
}
impl Default for Speech {
    fn default() -> Self {
        Self {
            line: None,
            words: None,
            take: 0,
            volume: 80,
            slow: false,
            fast: false,
            gain: 100,
            output: 0,
        }
    }
}
impl Speech {
    pub(super) fn rate(&self) -> f64 {
        if self.slow {
            0.8
        } else if self.fast {
            1.2
        } else {
            1.0
        }
    }
}

#[derive(Default)]
pub(super) struct Voice {
    command: Speech,
    sent: Speech,
    elapsed: f32,
    protect: bool,
    waiting: Line,
    replay: bool,
    pub(super) ended: Arc<AtomicU64>,
}
impl Voice {
    pub(super) fn finished(&self) -> bool {
        // Allow a little decoding headroom if a device never reports MediaEnded.
        self.command.line.is_none_or(|i| {
            self.elapsed
                >= if i == super::READ {
                    90.
                } else {
                    duration(i) + 0.6
                }
                || self.ended.load(Ordering::Acquire) == self.command.take
        })
    }
    pub(super) fn elapse(&mut self, dt: f32) -> bool {
        if self.finished() {
            return false;
        }
        self.elapsed += dt * self.command.rate() as f32;
        true
    }
    fn next(&mut self, line: Line) -> Option<Speech> {
        if std::mem::take(&mut self.protect) && self.command.line != line {
            self.waiting = line;
        }
        let replay = std::mem::take(&mut self.replay);
        if replay || self.waiting != line || self.finished() {
            self.waiting = None;
        }
        if self.waiting.is_none() && (line != self.command.line || replay) {
            self.command.line = line;
            self.command.take = self.command.take.wrapping_add(1);
            self.elapsed = 0.;
        }
        if self.command == self.sent {
            return None;
        }
        self.sent = self.command.clone();
        Some(self.sent.clone())
    }
}
impl Bells {
    pub(in crate::ford::meadow) fn read_lesson(&mut self, text: String) {
        self.voice.command.words = Some(text.into());
        self.replay();
    }
    pub(in crate::ford::meadow) fn replay(&mut self) {
        self.voice.replay = true;
    }
    pub(in crate::ford::meadow) fn protect_line(&mut self) {
        self.voice.protect = true;
    }
    pub(in crate::ford::meadow) fn cycle_voice_volume(&mut self) {
        let volume = &mut self.voice.command.volume;
        *volume = if *volume >= 100 {
            20
        } else {
            (*volume + 20).min(100)
        };
    }
    pub(in crate::ford::meadow) fn cycle_voice_rate(&mut self) {
        self.voice.command.slow = !self.voice.command.slow;
        self.voice.command.fast = false;
    }
    pub(crate) fn voice_settings(&self) -> (u8, u8) {
        let cmd = &self.voice.command;
        (cmd.volume, if cmd.fast { 2 } else { u8::from(cmd.slow) })
    }
    pub(super) fn set_voice_settings(&mut self, volume: u8, pace: u8, output: usize) {
        self.voice.command.volume = volume;
        self.voice.command.slow = pace == 1;
        self.voice.command.fast = pace == 2;
        self.voice.command.output = output;
    }
    pub(super) fn speaking(&self) -> bool {
        !self.voice.finished()
    }
    pub(super) fn voice_gain(&mut self, gain: u8) {
        self.voice.command.gain = gain;
    }
    pub(super) fn audible(&self) -> bool {
        self.voice.command.volume > 0
            && !self.voice_off
            && self.level > 0
            && self.voice.command.gain > 0
    }
    pub(in crate::ford::meadow) fn voice_label(&self) -> String {
        let settings = &self.voice.command;
        format!("{}% {}x", settings.volume, settings.rate())
    }
    pub(in crate::ford::meadow) fn voice_fraction(&self) -> f32 {
        if !self.audible() {
            return 0.;
        }
        self.voice.command.line.map_or(0., |i| {
            if self.voice.finished() {
                1.
            } else if i == super::READ {
                0.
            } else {
                (self.voice.elapsed / duration(i).max(0.01)).clamp(0., 1.)
            }
        })
    }
    pub(super) fn update_voice(&mut self, line: Line) {
        if let Some(command) = self.voice.next(line) {
            if self
                .speech
                .as_ref()
                .is_some_and(|tx| tx.send(command).is_err())
            {
                self.speech = None;
                self.voice_off = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_adjust_live_and_replay_current_instruction() {
        let mut b = Bells {
            level: 1,
            ..Default::default()
        };
        let first = b.voice.next(Some(1)).unwrap();
        b.elapse(0.5);
        let progress = b.voice_fraction();
        assert!(progress > 0. && progress < 1.);
        b.cycle_voice_rate();
        b.cycle_voice_volume();
        assert_eq!(b.voice_label(), "100% 0.8x");
        let modified = b.voice.next(Some(1)).unwrap();
        assert_eq!(modified.take, first.take);
        assert_eq!(b.voice_fraction(), progress);
        b.elapse(0.5);
        assert!((b.voice_fraction() - progress * 1.8).abs() < 0.001);
        b.replay();
        assert_ne!(b.voice.next(Some(1)).unwrap().take, first.take);
        assert_eq!(b.voice_fraction(), 0.);
        b.cycle_voice_volume();
        assert_eq!(b.voice_label(), "20% 0.8x");
    }
    #[test]
    fn milestones_wait_but_manual_steps_mute_and_replay_win() {
        let mut b = Bells::default();
        let start = b.voice.next(Some(1)).unwrap();
        b.protect_line();
        assert!(b.voice.next(Some(2)).is_none());
        b.voice.ended.store(start.take, Ordering::Release);
        assert_eq!(b.voice.next(Some(2)).unwrap().line, Some(2));
        b.protect_line();
        assert!(b.voice.next(Some(3)).is_none());
        assert_eq!(b.voice.next(Some(4)).unwrap().line, Some(4));
        b.protect_line();
        assert!(b.voice.next(Some(5)).is_none());
        b.replay();
        assert_eq!(b.voice.next(Some(5)).unwrap().line, Some(5));
        b.protect_line();
        assert!(b.voice.next(Some(6)).is_none());
        assert_eq!(b.voice.next(None).unwrap().line, None);
        b.voice.next(Some(7));
        b.protect_line();
        assert!(b.voice.next(Some(8)).is_none());
        b.elapse(duration(7) + 1.);
        assert_eq!(b.voice.next(Some(8)).unwrap().line, Some(8));
    }
}
