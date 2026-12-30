//! Session controls. Gains are applied on the two playback workers.
use super::{Bells, Mix, Sound};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Controls {
    levels: [u8; 10],
    duck: bool,
    range: u8,
    pub(super) preview: u8,
    background: u8,
    pub(super) output: usize,
    unfocused: bool,
    rain: bool,
    pub(super) canopy: bool,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            levels: [100, 25, 40, 65, 50, 45, 40, 45, 70, 80],
            duck: true,
            range: 0,
            preview: 0,
            background: 0,
            output: 0,
            unfocused: false,
            rain: false,
            canopy: false,
        }
    }
}
impl Bells {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn configure(
        &mut self,
        levels: [u8; 10],
        duck: bool,
        range: u8,
        preview: u8,
        background: u8,
        output: usize,
        pace: u8,
    ) {
        let levels = levels.map(|v| v.min(100));
        self.controls = Controls {
            levels,
            duck,
            range,
            preview,
            background,
            output,
            ..self.controls
        };
        self.set_voice_settings(levels[9], pace, output);
    }
    pub(crate) fn focus(&mut self, focused: bool) {
        self.controls.unfocused = !focused;
    }
    pub(crate) fn weather(&mut self, raining: bool) {
        self.controls.rain = raining;
    }
    pub(crate) fn outputs() -> Vec<String> {
        let list = vec!["System default".to_owned()];
        #[cfg(windows)]
        {
            let mut list = list;
            list.extend(
                super::device::devices()
                    .iter()
                    .map(|d| d.Name().unwrap_or_default().to_string()),
            );
            list
        }
        #[cfg(not(windows))]
        list
    }
}
impl Controls {
    pub(super) fn master(&self, level: u8) -> f64 {
        let background = match (self.unfocused, self.background) {
            (true, 0) => 0.,
            (true, 1) => 0.2,
            _ => 1.,
        };
        background
            * (f64::from(self.levels[0]) / 100.)
            * match level {
                0 => 0.,
                1 => 0.55,
                _ => 1.,
            }
    }
    pub(super) fn scene(&self, layer: u16, up: bool, populated: bool) -> Sound {
        match self.preview {
            1 | 5 => Sound::Town,
            2 | 4 | 6 => Sound::Forest,
            3 => Sound::Mine,
            _ if layer == 1 => Sound::Mine,
            _ if layer == 2 || up || !populated => Sound::Forest,
            _ => Sound::Town,
        }
    }
}

#[cfg(any(windows, test))]
impl Mix {
    // Stable order: music, location, residents, birds, rainfall, effects, UI, alerts.
    pub(super) fn gains(&self) -> [f64; 8] {
        let c = self.controls;
        let master = c.master(self.level);
        let [_, music, ambience, fx, ui, residents, birds, rain, alert, _] =
            c.levels.map(|v| f64::from(v) / 100.);
        let duck = if self.guide && c.duck { 0.42 } else { 1. };
        let env = if self.ambience { master * duck } else { 0. };
        let bed = env * ambience;
        let town = self.place == Sound::Town;
        let forest = self.place == Sound::Forest;
        let wet = c.preview == 6 || (c.preview == 0 && c.rain && self.place != Sound::Mine);
        // Preserve speech intelligibility and soften transients at night.
        let (impact, texture) = match c.range {
            1 => (0.8, 0.9),
            2 => (0.45, 0.68),
            _ => (1., 1.),
        };
        [
            if self.music {
                master * music * duck * 0.76 * texture
            } else {
                0.
            },
            bed * texture,
            if town { residents * env * texture } else { 0. },
            if forest && !wet {
                birds * env * texture
            } else {
                0.
            },
            if wet { rain * env * texture } else { 0. },
            master * fx * impact,
            master * ui * impact,
            master * alert * impact * 0.8,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_and_voice_follow_master_focus_and_output_without_a_device() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut b = Bells {
            level: 2,
            speech: Some(tx),
            last: Some(Mix {
                controls: Controls::default(),
                music: true,
                ambience: true,
                level: 2,
                place: Sound::Town,
                guide: false,
            }),
            ..Default::default()
        };
        let mut levels = [100; 10];
        levels[0] = 80;
        b.configure(levels, true, 0, 7, 1, 2, 2);
        b.update(true, 0, false, true, None);
        let first = rx.try_recv().unwrap();
        assert_eq!(
            (first.line, first.output, first.gain, first.rate()),
            (Some(56), 2, 80, 1.2)
        );
        assert_eq!(b.last.unwrap().controls.output, 2);
        b.focus(false);
        b.configure(levels, true, 0, 7, 1, 0, 2);
        b.update(true, 0, false, true, None);
        let quiet = rx.try_recv().unwrap();
        assert_eq!((quiet.take, quiet.output, quiet.gain), (first.take, 0, 16));
        let mix = b.last.unwrap();
        assert_eq!(mix.controls.output, 0);
        assert!(mix.gains()[0] > 0.);
        levels[9] = 0;
        b.configure(levels, true, 0, 7, 1, 0, 2);
        b.update(true, 0, false, true, None);
        assert_eq!(rx.try_recv().unwrap().line, None);
        assert!(!b.last.unwrap().guide);
        b.configure(levels, true, 0, 0, 0, 0, 2);
        b.update(true, 0, false, true, None);
        assert_eq!(b.last.unwrap().gains(), [0.; 8]);
        b.focus(true);
        b.weather(true);
        b.update(true, 0, false, true, None);
        assert!(b.last.unwrap().gains()[4] > 0.);
        b.update(true, 1, false, true, None);
        assert_eq!(b.last.unwrap().gains()[4], 0.);
    }
    #[test]
    fn routing_ducking_focus_and_preview() {
        let mut state = Mix {
            controls: Controls::default(),
            music: true,
            ambience: true,
            level: 2,
            place: Sound::Town,
            guide: false,
        };
        let base = state.gains();
        assert!(base[2] > 0. && base[3] == 0.);
        state.guide = true;
        let ducked = state.gains();
        for i in 0..3 {
            assert!(ducked[i] < base[i]);
        }
        assert_eq!(ducked[5..], base[5..]);
        state.controls.duck = false;
        assert_eq!(state.gains(), base);
        state.controls.levels[6] = 0;
        state.controls.preview = 2;
        state.place = state.controls.scene(1, false, true);
        assert_eq!(state.place, Sound::Forest);
        assert_eq!(state.gains()[3], 0.);
        state.controls.preview = 6;
        assert!(state.gains()[4] > 0.);
        state.controls.unfocused = true;
        assert_eq!(state.gains(), [0.; 8]);
        state.controls.background = 1;
        assert!((state.gains()[7] - base[7] * 0.2).abs() < 0.00001);
        state.controls.levels[0] = 0;
        assert_eq!(state.gains(), [0.; 8]);
    }
}
