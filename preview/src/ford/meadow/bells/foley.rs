//! Short discrete environmental sounds. The gaps between events are silent.
use super::{score, Sound};
use std::f32::consts::TAU;

pub(super) fn environment(place: Sound, preview: u8) -> Vec<u8> {
    if place == Sound::Mine {
        return score::wave(place);
    }
    let mut wav = score::wave(Sound::Select);
    const RATE: usize = 22050;
    let size = RATE * 2 * 8;
    wav.resize(44 + size, 0);
    wav[4..8].copy_from_slice(&((size + 36) as u32).to_le_bytes());
    wav[40..44].copy_from_slice(&(size as u32).to_le_bytes());
    let mut seed = 37521_u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f32 / u32::MAX as f32
    };
    let mut samples = vec![0_f32; size / 2];
    let count = match preview {
        6 => 650,
        5 => 26,
        4 => 12,
        _ => 8,
    };
    for i in 0..count {
        let (pitch, fall, gain) = match preview {
            6 => (850. + rand() * 1800., 105., 0.045),
            5 => (475. + rand() * 130., 18., 0.08),
            4 => (215. + rand() * 26., 14., 0.08),
            _ if place == Sound::Town => (131. + rand() * 35., 21., 0.1),
            _ => (428. + rand() * 180., 55., 0.06),
        };
        let start = ((i as f32 + rand() * 0.65) * 7.45 / count as f32 * RATE as f32) as usize;
        for (j, s) in samples[start..].iter_mut().take(RATE / 2).enumerate() {
            let t = j as f32 / RATE as f32;
            let envelope = (t * 480.).min(1.) * (-fall * t).exp() * (1. - 2. * t);
            let phase = TAU * t * pitch * (1. + t * 0.3);
            *s += gain * envelope * (phase.sin() + 0.36 * (phase * 2.31).sin());
        }
    }
    for (bytes, value) in wav[44..].as_chunks_mut::<2>().0.iter_mut().zip(samples) {
        bytes.copy_from_slice(&((value * 32767.) as i16).to_le_bytes());
    }
    wav
}
#[test]
fn separate_foley_for_natural_and_built_environments() {
    let mut seen = Vec::new();
    for (place, preview) in [
        (Sound::Town, 1),
        (Sound::Forest, 2),
        (Sound::Mine, 3),
        (Sound::Forest, 4),
        (Sound::Town, 5),
        (Sound::Forest, 6),
    ] {
        let wav = environment(place, preview);
        assert_eq!(
            wav.len() - 44,
            u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize
        );
        assert!(wav[44..].iter().any(|v| *v != 0));
        assert!(!seen.contains(&wav));
        seen.push(wav);
    }
}
