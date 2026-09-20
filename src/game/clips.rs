//! The sound effects, synthesised in memory.
//!
//! The design leans on sound as a navigation aid — the player is looking at one
//! part of the cube while hits land in another — so the clips are generated
//! rather than shipped as assets. A one-shot WAV in memory is enough for the
//! short percussive sounds this game needs, and it keeps the repository free of
//! binary files.

/// Sample rate of every generated clip.
pub const RATE: u32 = 22_050;

/// A short percussive tone: a sine with an exponential decay and a little noise
/// at the attack, which is what makes it read as an impact rather than a beep.
pub fn blip(freq: f32, secs: f32, decay: f32, noise: f32) -> Vec<f32> {
    let n = (RATE as f32 * secs) as usize;
    let mut out = Vec::with_capacity(n);
    let mut seed = 0x1234_5678u32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let env = (-decay * t).exp();
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let hiss = ((seed >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0;
        let click = hiss * noise * (-260.0 * t).exp();
        out.push((freq * t * std::f32::consts::TAU).sin() * env * 0.75 + click * 0.5);
    }
    out
}

/// The field growing: a low, heavy knock that is the same every round.
pub fn thud() -> Vec<f32> {
    let n = (RATE as f32 * 0.38) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let env = (-7.5 * t).exp() * (1.0 - (-220.0 * t).exp());
        let body = (66.0 * t * std::f32::consts::TAU).sin();
        let overtone = (99.0 * t * std::f32::consts::TAU).sin() * 0.35;
        out.push((body + overtone) * env * 0.9);
    }
    out
}

/// A tone that slides from one frequency to another.
pub fn sweep(from: f32, to: f32, secs: f32, decay: f32) -> Vec<f32> {
    let n = (RATE as f32 * secs) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let k = t / secs;
        let freq = from + (to - from) * k;
        phase += freq * std::f32::consts::TAU / RATE as f32;
        out.push(phase.sin() * (-decay * t).exp() * 0.8);
    }
    out
}

/// A collected pickup: two rising tones, so it is unmistakable from an impact.
pub fn chime() -> Vec<f32> {
    let a = blip(880.0, 0.22, 15.0, 0.0);
    let b = blip(1320.0, 0.30, 12.0, 0.0);
    let n = a.len().max(b.len() + (RATE as f32 * 0.08) as usize);
    let mut out = vec![0.0; n];
    for (i, v) in a.iter().enumerate() {
        out[i] += v * 0.6;
    }
    let offset = (RATE as f32 * 0.08) as usize;
    for (i, v) in b.iter().enumerate() {
        out[i + offset] += v * 0.6;
    }
    out
}

/// A new type's entrance: one clean tone that steps up twice, so it reads as
/// an announcement rather than as part of the fight.
pub fn reveal() -> Vec<f32> {
    let steps = [(523.25, 0.16), (659.25, 0.16), (783.99, 0.30)];
    let mut out = Vec::new();
    for (freq, secs) in steps {
        out.extend(blip(freq, secs, 7.0, 0.0));
    }
    out
}

/// A scrambler: the sound of a shot being sent somewhere else, which nothing
/// else in the game makes.
pub fn warble() -> Vec<f32> {
    let secs = 0.28;
    let n = (RATE as f32 * secs) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let k = t / secs;
        // Down and back up, twice as fast as the eye can follow.
        let wobble = (k * std::f32::consts::TAU * 4.0).sin() * 0.5 + 0.5;
        let freq = 420.0 + wobble * 520.0;
        phase += freq * std::f32::consts::TAU / RATE as f32;
        let env = (-5.5 * t).exp() * (1.0 - (-260.0 * t).exp());
        out.push(phase.sin() * env * 0.8);
    }
    out
}

/// 16-bit mono PCM in a RIFF container.
pub fn encode_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let v = (sample.clamp(-1.0, 1.0) * 32_767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_clips_are_valid_wavs() {
        for samples in [
            blip(440.0, 0.05, 20.0, 0.3),
            thud(),
            sweep(900.0, 200.0, 0.2, 4.0),
            chime(),
            reveal(),
            warble(),
        ] {
            let wav = encode_wav(&samples);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[36..40], b"data");
            let declared = u32::from_le_bytes(wav[40..44].try_into().unwrap());
            assert_eq!(declared as usize, samples.len() * 2);
            assert_eq!(wav.len(), 44 + samples.len() * 2);
        }
    }

    #[test]
    fn clips_decay_to_silence() {
        let clip = blip(700.0, 0.10, 40.0, 0.2);
        let head: f32 = clip[..64].iter().map(|s| s.abs()).sum();
        let tail: f32 = clip[clip.len() - 64..].iter().map(|s| s.abs()).sum();
        assert!(tail < head * 0.2, "the clip does not fade: {head} vs {tail}");
    }

    #[test]
    fn the_four_material_families_sound_clearly_different() {
        // Cheapest first: a dry high click, then progressively lower and
        // heavier material. Zero crossings per second stands in for pitch, and
        // pitch is the thing the player learns to hear.
        let pitch = |samples: &[f32]| -> f32 {
            let crossings = samples
                .windows(2)
                .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
                .count();
            crossings as f32 / (samples.len() as f32 / RATE as f32)
        };
        let families = [
            blip(760.0, 0.10, 44.0, 0.35),
            blip(520.0, 0.14, 30.0, 0.28),
            blip(320.0, 0.18, 22.0, 0.22),
            blip(190.0, 0.26, 13.0, 0.16),
        ];
        for pair in families.windows(2) {
            let (high, low) = (pitch(&pair[0]), pitch(&pair[1]));
            assert!(
                high > low * 1.2,
                "each family has to sit clearly below the one before it: {high} vs {low}"
            );
        }
    }
}
