//! Interactive soundscape, spoken directions and captioned events. Playback stays off the game thread.
#[cfg(any(windows, test))]
use super::score;
use super::score::Sound;
use super::City;
use std::sync::mpsc::Sender;
type Line = Option<usize>;
pub(super) const READ: usize = usize::MAX;
#[cfg(any(windows, test))]
mod foley;
mod mixer;
mod voice;
use mixer::Controls;
use voice::{Speech, Voice};
#[derive(Clone, Copy, PartialEq)]
struct Mix {
    controls: Controls,
    music: bool,
    ambience: bool,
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
    use super::{Message, Sound, Speech};
    use std::sync::mpsc::Receiver;
    use std::sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    };
    use windows::Devices::Enumeration::{DeviceClass, DeviceInformation};
    use windows::Foundation::TypedEventHandler;
    use windows::{
        core::Result,
        Media::{Core::MediaSource, Playback::MediaPlayer},
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };
    pub(super) fn devices() -> &'static [DeviceInformation] {
        static DEVICES: std::sync::OnceLock<Vec<DeviceInformation>> = std::sync::OnceLock::new();
        DEVICES.get_or_init(|| {
            std::thread::spawn(|| {
                DeviceInformation::FindAllAsyncDeviceClass(DeviceClass::AudioRender)
                    .and_then(|a| a.get())
                    .map(|collection| collection.into_iter().collect())
                    .unwrap_or_default()
            })
            .join()
            .unwrap_or_default()
        })
    }
    fn route(player: &MediaPlayer, index: usize) {
        let output = index.checked_sub(1).and_then(|i| devices().get(i));
        if player.SetAudioDevice(output).is_err() {
            let _ = player.SetAudioDevice(None::<&DeviceInformation>);
        }
    }
    fn source(bytes: &[u8]) -> Result<MediaSource> {
        media(bytes, "audio/wav")
    }
    fn media(bytes: &[u8], mime: &str) -> Result<MediaSource> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(bytes)?;
        writer.StoreAsync()?.get()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        MediaSource::CreateFromStream(&stream, &mime.into())
    }
    fn synthesize(words: &str) -> Result<MediaSource> {
        use windows::Media::SpeechSynthesis::SpeechSynthesizer;
        let voice = SpeechSynthesizer::new()?;
        let stream = voice.SynthesizeTextToStreamAsync(&words.into())?.get()?;
        MediaSource::CreateFromStream(&stream, &stream.ContentType()?)
    }
    #[test]
    fn settler_voice_creates_a_media_source() {
        std::thread::spawn(|| synthesize("Follow the settlers.").is_ok())
            .join()
            .map(|ok| assert!(ok))
            .unwrap();
    }
    fn spoken(i: usize) -> Result<MediaSource> {
        media(super::super::tutorial::clip(i), "audio/mpeg")
    }
    pub(super) fn narrate(rx: Receiver<Speech>, ended: Arc<AtomicU64>) -> Result<()> {
        let player = MediaPlayer::new()?;
        player.SetAutoPlay(false)?;
        #[cfg(test)]
        player.SetIsMuted(true)?;
        let mut prior = None;
        let mut output = 0;
        let mut token = None;
        while let Ok(command) = rx.recv() {
            let command = rx.try_iter().last().unwrap_or(command);
            if output != command.output {
                output = command.output;
                route(&player, output);
            }
            let changed = prior != Some(command.take);
            if changed {
                if let Some(id) = token.take() {
                    player.RemoveMediaEnded(id)?;
                }
                player.Pause()?;
                prior = Some(command.take);
            }
            let Some(i) = command.line else { continue };
            player.SetVolume(f64::from(command.volume) * f64::from(command.gain) / 10000.)?;
            if changed {
                let take = command.take;
                let notify = ended.clone();
                if i == super::READ {
                    let Some(source) = command
                        .words
                        .as_deref()
                        .and_then(|text| synthesize(text).ok())
                    else {
                        ended.fetch_max(take, Ordering::Release);
                        continue;
                    };
                    player.SetSource(&source)?;
                } else {
                    player.SetSource(&spoken(i)?)?;
                }
                token = Some(player.MediaEnded(&TypedEventHandler::new(move |_, _| {
                    notify.fetch_max(take, Ordering::Release);
                    Ok(())
                }))?);
                player.Play()?;
            }
            player.PlaybackSession()?.SetPlaybackRate(command.rate())?;
        }
        if let Some(id) = token {
            player.RemoveMediaEnded(id)?;
        }
        player.Close()
    }
    pub(super) fn play(rx: Receiver<Message>) -> Result<()> {
        let players = (0..8)
            .map(|_| MediaPlayer::new())
            .collect::<Result<Vec<_>>>()?;
        #[cfg(test)]
        for p in &players {
            p.SetIsMuted(true)?;
        }
        for p in &players {
            p.SetAutoPlay(false)?;
        }
        for p in &players[..5] {
            p.SetIsLoopingEnabled(true)?;
        }
        players[0].SetSource(&source(&score::wave(Sound::Music))?)?;
        players[2].SetSource(&source(&score::wave(Sound::Town))?)?;
        players[3].SetSource(&source(&score::wave(Sound::Forest))?)?;
        players[4].SetSource(&source(&super::foley::environment(Sound::Forest, 6))?)?;
        let mut scene = None;
        let mut gain = [0.; 8];
        let mut output = 0;
        let mut preview = 0;
        while let Ok(msg) = rx.recv() {
            match msg {
                Message::State(state) => {
                    if output != state.controls.output {
                        output = state.controls.output;
                        for player in &players {
                            route(player, output);
                        }
                    }
                    let next = state.controls.preview;
                    let location = (
                        state.place,
                        match next {
                            4 | 5 => next,
                            0 if state.controls.canopy => 4,
                            _ => 0,
                        },
                    );
                    let changed = scene != Some(location);
                    if changed {
                        players[1].SetSource(&source(&super::foley::environment(
                            location.0, location.1,
                        ))?)?;
                        scene = Some(location);
                    }
                    let values = state.gains();
                    for (i, p) in players.iter().enumerate() {
                        p.SetVolume(values[i])?;
                        if values[i] == 0. {
                            p.Pause()?;
                        } else if i < 5 && (gain[i] == 0. || (changed && i == 1)) {
                            p.Play()?;
                        }
                    }
                    gain = values;
                    if preview != next {
                        if next == 8 && gain[7] > 0. {
                            players[7].SetSource(&source(&super::Cue::Hunger.wave())?)?;
                            players[7].Play()?;
                        } else if preview == 8 {
                            players[7].Pause()?;
                        }
                        preview = next;
                    }
                }
                Message::Effect(sound) => {
                    let i = if sound == Sound::Select { 6 } else { 5 };
                    if gain[i] > 0. {
                        players[i].SetSource(&source(&score::wave(sound))?)?;
                        players[i].Play()?;
                    }
                }
                Message::Bell(cue) if gain[7] > 0. => {
                    players[7].SetSource(&source(&cue.wave())?)?;
                    players[7].Play()?;
                }
                _ => {}
            }
        }
        for p in players {
            p.Close()?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires Windows media playback"]
    fn muted_device_check() -> Result<()> {
        let (tx, rx) = std::sync::mpsc::channel();
        for level in [1, 0, 2] {
            tx.send(Message::State(super::Mix {
                controls: super::Controls::default(),
                music: true,
                ambience: true,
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
        // Exercise the real protected-line signal with an entire muted clip.
        let ended = Arc::new(AtomicU64::new(0));
        let signal = ended.clone();
        let voice = std::thread::spawn(move || narrate(rx, signal));
        let started = std::time::Instant::now();
        tx.send(Speech {
            line: Some(4),
            take: 1,
            slow: true,
            ..Default::default()
        })
        .unwrap();
        for _ in 0..320 {
            if ended.load(Ordering::Acquire) == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        drop(tx);
        voice.join().unwrap()?;
        assert_eq!(ended.load(Ordering::Acquire), 1);
        // At 80% a line takes 125% of its normal duration.
        assert!(started.elapsed().as_secs_f32() >= super::super::tutorial::duration(4) * 1.15);
        for src in [
            source(&score::wave(Sound::Music))?,
            source(&score::wave(Sound::Town))?,
            source(&score::wave(Sound::Build))?,
            spoken(4)?,
            spoken(30)?,
            spoken(31)?,
            spoken(32)?,
            spoken(super::super::tutorial::MAIN_VOICE)?,
            spoken(super::super::tutorial::MAIN_VOICE + 20)?,
            spoken(super::super::tutorial::MAIN_VOICE + 29)?,
            spoken(super::super::tutorial::MAIN_VOICE + 31)?,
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
    controls: Controls,
    tx: Option<Sender<Message>>,
    speech: Option<Sender<Speech>>,
    last: Option<Mix>,
    voice: Voice,
    pub(super) music_off: bool,
    pub(super) ambience_off: bool,
    pub(super) voice_off: bool,
    pub(super) level: u8,
    pub(super) unavailable: bool,
    recent: Option<Cue>,
    pub(super) log: std::collections::VecDeque<(u64, &'static str)>,
    pub(super) remaining: f32,
}
impl Bells {
    pub(super) fn initial() -> Self {
        Self {
            level: u8::from(cfg!(windows)),
            ..Self::default()
        }
    }
    pub(super) fn clear_captions(&mut self) {
        self.log.clear();
        self.remaining = 0.;
        self.recent = None;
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
                let ended = self.voice.ended.clone();
                std::thread::spawn(move || {
                    let _ = device::narrate(rx, ended);
                });
                self.speech = Some(tx);
            }
            #[cfg(not(windows))]
            {
                self.unavailable = true;
                self.voice_off = true;
            }
        }
        self.controls.canopy = layer == 2 || up;
        let place = self.controls.scene(layer, up, populated);
        let level = if active { self.level } else { 0 };
        self.voice_gain((self.controls.master(level) * 100.).round() as u8);
        let line = if self.controls.preview == 7 {
            Some(56)
        } else {
            line
        };
        self.update_voice(line.filter(|_| self.audible()));
        let state = Mix {
            controls: self.controls,
            music: !self.music_off,
            ambience: !self.ambience_off,
            level,
            place,
            guide: self.speaking(),
        };
        if self.last != Some(state) {
            self.send(Message::State(state));
            self.last = Some(state);
        }
    }
    pub(super) fn elapse(&mut self, dt: f32) -> bool {
        let speaking = self.voice.elapse(dt);
        if self.remaining <= 0. {
            return speaking;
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
        if self.log.len() == 8 {
            self.log.pop_back();
        }
        self.log.push_front((city.day(), cue.caption()));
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
    assert_eq!(bells.log.front().unwrap().1, Cue::Hunger.caption());
    bells.clear_captions();
    assert!(bells.log.is_empty());
}

#[test]
fn directions_only_change_with_the_lesson_and_focus() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut audio = Bells {
        level: 1,
        speech: Some(tx),
        last: Some(Mix {
            controls: Controls::default(),
            music: true,
            ambience: true,
            level: 0,
            place: Sound::Forest,
            guide: false,
        }),
        ..Default::default()
    };
    let line = Some(4);
    for _ in 0..30 {
        audio.update(true, 0, false, false, line);
    }
    assert_eq!(rx.try_iter().map(|s| s.line).collect::<Vec<_>>(), [line]);
    audio.update(false, 0, false, false, line);
    assert_eq!(rx.try_recv().map(|s| s.line), Ok(None));
    audio.update(true, 1, false, true, line);
    assert_eq!(rx.try_recv().map(|s| s.line), Ok(line));
    assert_eq!(audio.last.unwrap().place, Sound::Mine);
    audio.voice_off = true;
    audio.update(true, 0, true, true, line);
    assert_eq!(rx.try_recv().map(|s| s.line), Ok(None));
    assert_eq!(audio.last.unwrap().place, Sound::Forest);
    audio.voice_off = false;
    audio.update(true, 0, false, true, None);
    assert_eq!(audio.last.unwrap().place, Sound::Town);
    assert!(rx.try_recv().is_err());
}
