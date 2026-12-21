//! Original Alder Vale music and foley. All times in seconds, pitch in Hz.
//! Events and reflections wrap across the bar line so tails survive a loop.
use std::f32::consts::TAU;

const RATE: usize = 22050;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Sound {
    Music,
    Town,
    Forest,
    Mine,
    Build,
    Zone,
    Select,
}

struct Track(Vec<f32>);
impl Track {
    fn new(seconds: f32) -> Self {
        Self(vec![0.; (seconds * RATE as f32).round() as usize])
    }

    fn mix(&mut self, at: f32, length: f32, mut voice: impl FnMut(f32) -> f32) {
        let first = (at * RATE as f32) as usize;
        let n = self.0.len();
        for i in 0..(length * RATE as f32) as usize {
            let t = i as f32 / RATE as f32;
            self.0[(first + i) % n] += voice(t) * ((length - t) * 45.).min(1.);
        }
    }

    fn room(&mut self, strength: f32) {
        let n = self.0.len();
        for (delay, level) in [(0.073, 0.48), (0.154, 0.32), (0.294, 0.22), (0.438, 0.11)] {
            let offset = (delay * RATE as f32) as usize;
            for i in 0..n {
                let echo = self.0[(i + n - offset) % n] * strength * level;
                self.0[i] += echo;
            }
        }
    }

    // A short, bright second course gives each pluck a softer ringing tail.
    fn pluck(&mut self, at: f32, hz: f32, gain: f32) {
        self.mix(at, 1.93, |t| {
            let a = TAU * hz * t;
            let fall = (-2.49 * t).exp();
            gain * (t * 235.).min(1.)
                * fall
                * (a.sin()
                    + 0.34 * (a * 1.003).sin()
                    + fall * (0.36 * (a * 2.002).sin() + 0.14 * (a * 3.01).sin()))
        });
    }

    fn strike(&mut self, at: f32, hz: f32, gain: f32, decay: f32) {
        self.mix(at, (6. / decay).min(2.), |t| {
            let a = TAU * hz * t;
            let fall = (-decay * t).exp();
            gain * (t * 900.).min(1.)
                * fall
                * (a.sin() + fall * (0.44 * (a * 2.72).sin() + 0.21 * (a * 4.13).sin()))
        });
    }

    fn score(&mut self) {
        // Four eight-bar phrases in D, lilting six-eight. The flute rests
        // through the introduction and leaves the last cadence to the harp.
        let chords = [
            [38, 57, 62, 66],
            [33, 57, 61, 64],
            [35, 54, 59, 62],
            [31, 55, 59, 62],
            [40, 55, 59, 64],
            [42, 57, 62, 66],
            [33, 57, 62, 64],
            [33, 57, 61, 64],
        ];
        let progression = [
            [0, 1, 2, 3, 0, 4, 6, 7],
            [0, 5, 3, 1, 2, 4, 7, 0],
            [2, 5, 3, 0, 4, 3, 6, 7],
            [3, 1, 2, 4, 3, 7, 0, 0],
        ];
        let airs = [
            [
                [69, 74, 76],
                [78, 76, 74],
                [71, 69, 67],
                [64, 0, 69],
                [71, 74, 78],
                [76, 74, 71],
                [73, 71, 69],
                [74, 0, 0],
            ],
            [
                [78, 0, 81],
                [78, 76, 74],
                [79, 78, 74],
                [69, 0, 66],
                [67, 71, 76],
                [74, 71, 67],
                [69, 74, 76],
                [73, 0, 0],
            ],
            [
                [71, 74, 79],
                [76, 73, 69],
                [71, 74, 78],
                [76, 0, 71],
                [74, 71, 67],
                [69, 73, 76],
                [74, 0, 0],
                [0, 0, 0],
            ],
        ];
        let hz = |key: i32| 440. * 2f32.powf((key - 69) as f32 / 12.);
        for (section, bars) in progression.iter().enumerate() {
            for (bar, &index) in bars.iter().enumerate() {
                let start = (8 * section + bar) as f32 * 2.5;
                let chord = chords[index];
                for (key, level) in [
                    (chord[0], 0.102),
                    (chord[2] - 12, 0.044),
                    (chord[3] - 12, 0.042),
                ] {
                    let pitch = hz(key);
                    self.mix(start, 3.05, |t| {
                        let a = TAU * pitch * t;
                        let bow = (t * 2.8).min(1.) * ((3.05 - t) * 1.32).min(1.);
                        bow * level
                            * (a.sin() + 0.41 * (a * 1.996).sin() + 0.22 * (a * 3.006).sin())
                    });
                }
                let pattern = if bar % 2 == 0 {
                    [1, 2, 3, 4, 3, 2]
                } else {
                    [1, 3, 2, 4, 2, 3]
                };
                for (i, &k) in pattern.iter().enumerate() {
                    if (section == 2 && i % 3 == 1) || (bar == 7 && i > 2) {
                        continue;
                    }
                    let pitch = if k == 4 { chord[1] + 12 } else { chord[k] };
                    self.pluck(
                        start + i as f32 * 2.5 / 6. + (i % 2) as f32 * 0.012,
                        hz(pitch),
                        if i % 3 == 0 { 0.126 } else { 0.081 },
                    );
                }
                if section == 0 {
                    continue;
                }
                for (&key, (offset, duration)) in
                    airs[section - 1][bar]
                        .iter()
                        .zip([(0., 1.19), (1.25, 0.39), (1.67, 0.77)])
                {
                    if key == 0 {
                        continue;
                    }
                    let pitch = hz(key);
                    self.mix(start + offset, duration, |t| {
                        let a = TAU * pitch * t + 0.24 * (TAU * 4.81 * t).sin();
                        let air = (t * 9.).min(1.) * ((duration - t) * 6.).min(1.);
                        0.084 * air * (a.sin() + 0.13 * (2. * a).sin() + 0.043 * (3. * a).sin())
                    });
                }
            }
        }
        self.room(0.43);
    }

    fn ambience(&mut self, sound: Sound) {
        // Low-pass wind, rustling leaves and distant street rumble.
        let mut seed = 4783u32;
        let mut rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32
        };
        let (mut low, mut high) = (0., 0.);
        self.mix(0., 22., |t| {
            let noise = rand() * 2. - 1.;
            low += 0.021 * (noise - low);
            high += 0.23 * (noise - high);
            let breeze = 0.79 + 0.14 * (1.17 * t).sin() + 0.07 * (3.42 * t).sin();
            let rustle = if sound == Sound::Forest { 0.053 } else { 0.018 };
            (t * 3.).min(1.) * ((22. - t) * 3.).min(1.) * breeze * (0.19 * low + rustle * high)
        });
        match sound {
            Sound::Mine => {
                for at in [0.7, 1.29, 4.12, 9.6, 10.17, 10.83, 18.21] {
                    self.strike(at, 145. + 31. * rand(), 0.17, 17.);
                    self.strike(at, 726. + 38. * rand(), 0.066, 4.1);
                }
                for _ in 0..10 {
                    self.mix(rand() * 22., 0.21, |t| {
                        0.07 * (t * 800.).min(1.)
                            * (-28. * t).exp()
                            * (TAU * t * (590. + 2100. * t)).sin()
                    });
                }
                self.room(0.84);
            }
            Sound::Town => {
                for at in [0., 8.65, 15.1] {
                    for i in 0..13 {
                        let gain = 0.119 * (i as f32 * 0.24).sin();
                        let t = at + i as f32 * 0.36;
                        self.strike(t, 106. + 19. * rand(), gain, 31.);
                        self.strike(t + 0.123, 212. + 17. * rand(), gain * 0.74, 39.);
                    }
                }
                for at in [6.13, 6.8, 14.2, 19.88, 20.41] {
                    self.strike(at, 305. + rand() * 46., 0.084, 14.);
                    self.strike(at, 918., 0.032, 5.);
                }
                self.room(0.26);
            }
            _ => {
                for at in [1.12, 3.94, 8.17, 15.34, 19.82] {
                    let pitch = 1230. + rand() * 790.;
                    for j in 0..3 {
                        let hz = pitch * (1. + 0.19 * rand());
                        self.mix(at + j as f32 * 0.207, 0.155, |t| {
                            let phase = TAU * t * (hz + 1470. * t) + 1.3 * (TAU * t * 13.).sin();
                            0.045 * (t * TAU / 0.31).sin().powi(2) * phase.sin()
                        });
                    }
                }
                self.room(0.28);
            }
        }
    }

    fn wav(self) -> Vec<u8> {
        let size = (self.0.len() * 2) as u32;
        let mut out = Vec::with_capacity(size as usize + 44);
        out.extend(b"RIFF");
        out.extend((size + 36).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend([1, 0, 1, 0]);
        out.extend((RATE as u32).to_le_bytes());
        out.extend((RATE as u32 * 2).to_le_bytes());
        out.extend([2, 0, 16, 0]);
        out.extend(b"data");
        out.extend(size.to_le_bytes());
        for sample in self.0 {
            out.extend(((sample * 32767.) as i16).to_le_bytes());
        }
        out
    }
}

pub(super) fn wave(sound: Sound) -> Vec<u8> {
    let mut track = Track::new(match sound {
        Sound::Music => 80.,
        Sound::Mine | Sound::Town | Sound::Forest => 22.,
        Sound::Build => 0.75,
        Sound::Select => 0.23,
        Sound::Zone => 0.67,
    });
    match sound {
        Sound::Music => track.score(),
        Sound::Build => {
            track.strike(0., 133., 0.41, 21.);
            track.strike(0.149, 173., 0.31, 19.);
            track.strike(0.15, 783., 0.126, 10.);
        }
        Sound::Select => track.strike(0., 739., 0.19, 28.),
        Sound::Zone => {
            for (i, pitch) in [392., 493.88, 587.33].into_iter().enumerate() {
                track.strike(i as f32 * 0.086, pitch, 0.18, 12.);
            }
        }
        _ => track.ambience(sound),
    }
    track.wav()
}

#[test]
fn original_tracks_have_headroom_and_no_hard_loop_edge() {
    use Sound::*;
    for sound in [Music, Forest, Town, Mine, Build, Zone, Select] {
        let bytes = wave(sound);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize,
            bytes.len() - 44
        );
        let mut frames = bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| i16::from_le_bytes(*v) as i32);
        let peak = frames.clone().map(i32::abs).max().unwrap();
        let delta = (frames.clone().next().unwrap() - frames.next_back().unwrap()).abs();
        assert!(
            (1500..32000).contains(&peak) && delta < 1900,
            "{sound:?} peak {peak} seam {delta}"
        );
    }
}
