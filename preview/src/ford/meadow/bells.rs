//! Optional bell motifs with captions. The game never waits for the audio device.
use super::City;
use std::sync::mpsc::{SyncSender, TrySendError};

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
    use super::Cue;
    use windows::{
        core::Result,
        Media::{Core::MediaSource, Playback::MediaPlayer},
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };

    fn source(cue: Cue) -> Result<MediaSource> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(&cue.wave())?;
        writer.StoreAsync()?.get()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        MediaSource::CreateFromStream(&stream, &"audio/wav".into())
    }

    pub(super) fn play(rx: std::sync::mpsc::Receiver<(Cue, f64)>) -> Result<()> {
        let player = MediaPlayer::new()?;
        while let Ok((cue, volume)) = rx.recv() {
            player.SetVolume(volume)?;
            player.SetSource(&source(cue)?)?;
            player.Play()?;
        }
        player.Close()
    }
}

#[derive(Default)]
pub(super) struct Bells {
    worker: Option<std::thread::JoinHandle<()>>,
    tx: Option<SyncSender<(Cue, f64)>>,
    pub(super) level: u8,
    pub(super) unavailable: bool,
    recent: Option<Cue>,
    pub(super) remaining: f32,
}
impl Bells {
    pub(super) fn caption(&self) -> Option<&'static str> {
        self.recent.map(Cue::caption)
    }
    pub(super) fn cycle(&mut self) {
        self.level = (self.level + 1) % 3;
        self.unavailable = false;
        if self.level == 0 {
            self.tx = None;
            self.worker = None;
            return;
        }
        #[cfg(windows)]
        if self.tx.is_none() {
            let (tx, rx) = std::sync::mpsc::sync_channel(2);
            if let Ok(worker) =
                std::thread::Builder::new()
                    .name("Vale bells".into())
                    .spawn(move || {
                        let _ = device::play(rx);
                    })
            {
                self.worker = Some(worker);
                self.tx = Some(tx);
            }
        }
        self.sound(Cue::Welcome)
    }
    fn sound(&mut self, cue: Cue) {
        if self.level == 0 {
            return;
        }
        if let Some(tx) = &self.tx {
            match tx.try_send((cue, if self.level == 1 { 0.22 } else { 0.55 })) {
                Ok(()) | Err(TrySendError::Full(_)) => return,
                Err(TrySendError::Disconnected(_)) => {}
            }
        }
        self.level = 0;
        self.tx = None;
        self.unavailable = true;
    }
    pub(super) fn elapse(&mut self, dt: f32) -> bool {
        if self.worker.as_ref().is_some_and(|h| h.is_finished()) {
            self.worker = None;
            self.tx = None;
            self.level = 0;
            self.unavailable = true;
            return true;
        }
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
        self.sound(cue);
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
