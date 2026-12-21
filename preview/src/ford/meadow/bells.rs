//! Interactive soundscape, spoken directions and captioned events. Playback stays off the game thread.
use super::score::Sound;
use super::City;
use std::sync::mpsc::Sender;
type Line = Option<(&'static str, &'static str)>;
#[derive(Clone, Copy, PartialEq)]
struct Mix {
    level: u8,
    place: Sound,
    guide: bool,
}
#[cfg_attr(not(windows), allow(dead_code))]
enum Message {
    State(Mix),
    Effect(Sound),
    Bell(Cue),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    Welcome,
    Delivery,
    Hunger,
    Fed,
    Honor,
}

impl Cue {
    fn caption(self) -> &'static str {
        match self {
            Self::Welcome => "First residents have arrived",
            Self::Delivery => "First cart reached a market",
            Self::Hunger => "Missed meals    L > Food > Last shortage",
            Self::Fed => "Everyone ate at the last meal",
            Self::Honor => "Achievement earned    O > Living goals",
        }
    }

    #[cfg(any(windows, test))]
    fn wave(self) -> Vec<u8> {
        // Two struck bells in mono, 16-bit PCM. Leave a short tail on the second strike.
        const RATE: u32 = 22050;
        let notes = match self {
            Self::Welcome => [392., 523.25],
            Self::Delivery => [523.25, 659.25],
            Self::Hunger => [392., 261.63],
            Self::Fed => [329.63, 493.88],
            Self::Honor => [523.25, 784.],
        };
        let frames = RATE / 2;
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((36 + frames * 2).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0]);
        bytes.extend(RATE.to_le_bytes());
        bytes.extend((RATE * 2).to_le_bytes());
        bytes.extend([2, 0, 16, 0]);
        bytes.extend(b"data");
        bytes.extend((frames * 2).to_le_bytes());
        for frame in 0..frames {
            let time = frame as f32 / RATE as f32;
            let mut sample = 0.;
            for (i, hz) in notes.into_iter().enumerate() {
                let t = time - i as f32 * 0.16;
                if t >= 0. {
                    let phase = t * hz * std::f32::consts::TAU;
                    sample += (phase.sin() + 0.23 * (phase * 2.02).sin())
                        * (t * 150.).min(1.)
                        * (-11. * t).exp();
                }
            }
            let tail = ((frames - frame - 1) as f32 / 440.).min(1.);
            bytes.extend(((sample * tail * 9200.) as i16).to_le_bytes());
        }
        bytes
    }
}

#[cfg(windows)]
mod device {
    use super::super::score;
    use super::{Line, Message, Sound};
    use std::sync::mpsc::Receiver;
    use windows::{
        core::Result,
        Media::{Core::MediaSource, Playback::MediaPlayer, SpeechSynthesis::SpeechSynthesizer},
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };
    fn source(bytes: &[u8]) -> Result<MediaSource> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(bytes)?;
        writer.StoreAsync()?.get()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        MediaSource::CreateFromStream(&stream, &"audio/wav".into())
    }
    fn spoken(synth: &SpeechSynthesizer, title: &str, detail: &str) -> Result<MediaSource> {
        let text = format!("{}. {}", title.trim_end_matches('.'), detail);
        let stream = synth.SynthesizeTextToStreamAsync(&text.into())?.get()?;
        MediaSource::CreateFromStream(&stream, &stream.ContentType()?)
    }
    pub(super) fn narrate(rx: Receiver<Line>) -> Result<()> {
        let player = MediaPlayer::new()?;
        let synth = SpeechSynthesizer::new()?;
        #[cfg(test)]
        player.SetIsMuted(true)?;
        player.SetVolume(0.82)?;
        while let Ok(line) = rx.recv() {
            let mut current = rx.try_iter().last().unwrap_or(line);
            player.Pause()?;
            while let Some((title, detail)) = current {
                let clip = spoken(&synth, title, detail)?;
                // A quick learner may already have advanced while Windows was speaking.
                if let Some(next) = rx.try_iter().last() {
                    current = next;
                    continue;
                }
                player.SetSource(&clip)?;
                player.Play()?;
                break;
            }
        }
        player.Close()
    }
    pub(super) fn play(rx: Receiver<Message>) -> Result<()> {
        let music = MediaPlayer::new()?;
        let town = MediaPlayer::new()?;
        let effects = MediaPlayer::new()?;
        let bells = MediaPlayer::new()?;
        #[cfg(test)]
        for p in [&music, &town, &effects, &bells] {
            p.SetIsMuted(true)?;
        }
        music.SetIsLoopingEnabled(true)?;
        town.SetIsLoopingEnabled(true)?;
        music.SetSource(&source(&score::wave(Sound::Music))?)?;
        let mut place = None;
        let mut level = 0;
        while let Ok(msg) = rx.recv() {
            match msg {
                Message::State(state) => {
                    level = state.level;
                    if level == 0 {
                        for p in [&music, &town, &effects, &bells] {
                            p.Pause()?;
                        }
                        continue;
                    }
                    if place != Some(state.place) {
                        town.SetSource(&source(&score::wave(state.place))?)?;
                        place = Some(state.place);
                    }
                    let gain = if level == 1 { 0.55 } else { 1. };
                    let bed = gain * if state.guide { 0.42 } else { 1. };
                    music.SetVolume(0.19 * bed)?;
                    town.SetVolume(0.56 * bed)?;
                    effects.SetVolume(0.65 * gain)?;
                    bells.SetVolume(0.44 * gain)?;
                    music.Play()?;
                    town.Play()?;
                }
                Message::Effect(sound) if level > 0 => {
                    effects.SetSource(&source(&score::wave(sound))?)?;
                    effects.Play()?;
                }
                Message::Bell(cue) if level > 0 => {
                    bells.SetSource(&source(&cue.wave())?)?;
                    bells.Play()?;
                }
                _ => {}
            }
        }
        for p in [music, town, effects, bells] {
            p.Close()?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires Windows media playback and an installed voice"]
    fn muted_device_check() -> Result<()> {
        let (tx, rx) = std::sync::mpsc::channel();
        for level in [1, 0, 2] {
            tx.send(Message::State(super::Mix {
                level,
                place: Sound::Mine,
                guide: false,
            }))
            .unwrap();
        }
        tx.send(Message::Effect(Sound::Select)).unwrap();
        drop(tx);
        play(rx)?;
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(Some(("Open Road", "Select the highlighted button.")))
            .unwrap();
        drop(tx);
        narrate(rx)?;
        let synth = SpeechSynthesizer::new()?;
        for src in [
            source(&score::wave(Sound::Music))?,
            source(&score::wave(Sound::Town))?,
            source(&score::wave(Sound::Build))?,
            spoken(&synth, "Choose Homes", "Private homes need a road.")?,
        ] {
            let player = MediaPlayer::new()?;
            player.SetVolume(0.)?;
            player.SetSource(&src)?;
            player.Play()?;
            for _ in 0..100 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                if player.PlaybackSession()?.Position()?.Duration > 0 {
                    break;
                }
            }
            assert!(player.PlaybackSession()?.Position()?.Duration > 0);
            player.Close()?;
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Bells {
    tx: Option<Sender<Message>>,
    speech: Option<Sender<Line>>,
    last: Option<Mix>,
    line: Line,
    pub(super) voice_off: bool,
    pub(super) level: u8,
    pub(super) unavailable: bool,
    recent: Option<Cue>,
    pub(super) remaining: f32,
}
impl Bells {
    pub(super) fn initial() -> Self {
        Self {
            level: u8::from(cfg!(windows)),
            ..Self::default()
        }
    }
    pub(super) fn caption(&self) -> Option<&'static str> {
        self.recent.map(Cue::caption)
    }
    pub(super) fn label(&self) -> &'static str {
        if self.unavailable {
            "N/A"
        } else {
            ["Off", "Soft", "On"][self.level as usize]
        }
    }
    pub(super) fn cycle(&mut self) {
        self.level = (self.level + 1) % 3;
    }
    fn send(&mut self, msg: Message) {
        if self.tx.as_ref().is_some_and(|tx| tx.send(msg).is_err()) {
            self.tx = None;
            self.unavailable = true;
        }
    }
    pub(super) fn select(&mut self) {
        self.send(Message::Effect(Sound::Select));
    }
    pub(super) fn place(&mut self, zone: bool) {
        self.send(Message::Effect(if zone {
            Sound::Zone
        } else {
            Sound::Build
        }));
    }
    // Only the interactive window starts playback. Captures and simulations stay silent.
    pub(super) fn update(
        &mut self,
        active: bool,
        layer: u16,
        up: bool,
        populated: bool,
        line: Line,
    ) {
        if self.last.is_none() {
            if !active {
                return;
            }
            #[cfg(windows)]
            {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let _ = device::play(rx);
                });
                self.tx = Some(tx);
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let _ = device::narrate(rx);
                });
                self.speech = Some(tx);
            }
            #[cfg(not(windows))]
            {
                self.unavailable = true;
                self.voice_off = true;
            }
        }
        let place = if layer == 1 {
            Sound::Mine
        } else if layer == 2 || up || !populated {
            Sound::Forest
        } else {
            Sound::Town
        };
        let level = if active { self.level } else { 0 };
        let line = line.filter(|_| level > 0 && !self.voice_off);
        let state = Mix {
            level,
            place,
            guide: line.is_some(),
        };
        if self.last != Some(state) {
            self.send(Message::State(state));
            self.last = Some(state);
        }
        if self.line != line {
            if self
                .speech
                .as_ref()
                .is_some_and(|tx| tx.send(line).is_err())
            {
                self.speech = None;
                self.voice_off = true;
            }
            self.line = line;
        }
    }
    pub(super) fn elapse(&mut self, dt: f32) -> bool {
        if self.remaining <= 0. {
            return false;
        }
        self.remaining = (self.remaining - dt).max(0.);
        if self.remaining == 0. {
            self.recent = None;
        }
        true
    }
    pub(super) fn compare(&mut self, before: State, city: &City) {
        let after = State::from(city);
        let cue = if after.hungry != before.hungry {
            if after.hungry {
                Cue::Hunger
            } else {
                Cue::Fed
            }
        } else if after.fame > before.fame {
            Cue::Honor
        } else if !before.occupied && after.occupied {
            Cue::Welcome
        } else if !before.received && after.received {
            Cue::Delivery
        } else {
            return;
        };
        self.recent = Some(cue);
        self.remaining = 4.;
        self.send(Message::Bell(cue));
    }
}

pub(super) struct State {
    occupied: bool,
    received: bool,
    hungry: bool,
    fame: u32,
}
impl From<&City> for State {
    fn from(c: &City) -> Self {
        let e = &c.world.economy;
        Self {
            occupied: c.total.people > 0,
            received: e.received > 0,
            hungry: e.relief.missed > 0,
            fame: c.world.objectives.fame(),
        }
    }
}

#[test]
fn silent_bell_shapes() {
    for cue in [
        Cue::Welcome,
        Cue::Delivery,
        Cue::Hunger,
        Cue::Fed,
        Cue::Honor,
    ] {
        let wav = cue.wave();
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(wav.len(), 44 + 22050);
        assert!(wav[44..].iter().any(|&b| b != 0));
        assert!(wav.ends_with(&[0, 0]));
    }
}

#[test]
fn funded_captions_without_a_device() {
    use super::{tile, Use::*};
    let mut town = City::new(46, [36, 12, 16, 30, 24]);
    town.edit(tile(30, 48).unwrap(), tile(41, 48).unwrap(), Road);
    town.edit(tile(32, 49).unwrap(), tile(38, 50).unwrap(), Homes);
    let mut bells = Bells::default();
    let mut welcome = false;
    for _ in 0..240 {
        let before = State::from(&town);
        town.step();
        bells.compare(before, &town);
        welcome |= bells.recent == Some(Cue::Welcome);
    }
    assert!(welcome && bells.recent == Some(Cue::Hunger));
    assert!(!town.world.finance.unlimited && town.world.finance.cash > 0);
    assert!(bells.tx.is_none());
    assert!(bells.elapse(4.) && bells.caption().is_none());
}

#[test]
fn directions_only_change_with_the_lesson_and_focus() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut audio = Bells {
        level: 1,
        speech: Some(tx),
        last: Some(Mix {
            level: 0,
            place: Sound::Forest,
            guide: false,
        }),
        ..Default::default()
    };
    let line = Some(("Choose Homes", "Leave space for food."));
    for _ in 0..30 {
        audio.update(true, 0, false, false, line);
    }
    assert_eq!(rx.try_iter().collect::<Vec<_>>(), [line]);
    audio.update(false, 0, false, false, line);
    assert_eq!(rx.try_recv(), Ok(None));
    audio.update(true, 1, false, true, line);
    assert_eq!(rx.try_recv(), Ok(line));
    assert_eq!(audio.last.unwrap().place, Sound::Mine);
    audio.voice_off = true;
    audio.update(true, 0, true, true, line);
    assert_eq!(rx.try_recv(), Ok(None));
    assert_eq!(audio.last.unwrap().place, Sound::Forest);
    audio.voice_off = false;
    audio.update(true, 0, false, true, None);
    assert_eq!(audio.last.unwrap().place, Sound::Town);
    assert!(rx.try_recv().is_err());
}
