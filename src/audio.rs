//! Sound level and spectrum of what the computer is playing.
//!
//! * [`Envelope`] turns raw readings into a smooth 0..=1 level with automatic
//!   gain, so quiet and loud material both move the picture.
//! * [`Analyzer`] splits a block of samples into [`BANDS`] log-spaced
//!   frequency bands; [`bass_weighted`] folds them into one value in which low
//!   frequencies count most.
//!
//! The capture itself (a Windows sound device) is in the screensaver build,
//! platomon-scr; here the sound metrics have no source and stay silent.

/// What the sound features listen to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SoundSource {
    /// Nothing.
    Off,
    /// What the default output device plays.
    #[default]
    Output,
    /// The default input device (a microphone, a line in).
    Input,
    /// What one output device plays (its Windows device id).
    OutputDevice(String),
    /// One input device.
    InputDevice(String),
}

impl SoundSource {
    /// Longer than any device id.
    const ID_MAX: usize = 256;

    /// `off`, `output`, `input`, `output:ID` or `input:ID`.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        let (kind, id) = s.split_once(':').map_or((s, None), |(k, i)| (k, Some(i.trim())));
        if id.is_some_and(|i| i.is_empty() || i.len() > Self::ID_MAX || i.chars().any(char::is_control)) {
            return None;
        }
        match (kind.to_ascii_lowercase().as_str(), id) {
            ("off", None) => Some(Self::Off),
            ("output", None) => Some(Self::Output),
            ("input", None) => Some(Self::Input),
            ("output", Some(i)) => Some(Self::OutputDevice(i.into())),
            ("input", Some(i)) => Some(Self::InputDevice(i.into())),
            _ => None,
        }
    }

    pub fn id(&self) -> String {
        match self {
            Self::Off => "off".into(),
            Self::Output => "output".into(),
            Self::Input => "input".into(),
            Self::OutputDevice(i) => format!("output:{i}"),
            Self::InputDevice(i) => format!("input:{i}"),
        }
    }

    /// Listens to a microphone or line in, not to what is played.
    pub fn is_input(&self) -> bool {
        matches!(self, Self::Input | Self::InputDevice(_))
    }
}

/// Most channels told apart (7.1 sound); a device's further ones count in
/// the mix only.
pub const MAX_CHANNELS: usize = 8;

/// The channels by their place in a device's frames (the usual Windows
/// order): (id, name, short name).
pub const CHANNEL_NAMES: [(&str, &str, &str); MAX_CHANNELS] = [
    ("left", "Left", "L"),
    ("right", "Right", "R"),
    ("centre", "Centre", "C"),
    ("lfe", "LFE (subwoofer)", "LFE"),
    ("rear-left", "Rear left", "RL"),
    ("rear-right", "Rear right", "RR"),
    ("side-left", "Side left", "SL"),
    ("side-right", "Side right", "SR"),
];

/// Which of a sound's channels something follows: all of them mixed, or
/// one (by its place: 0 = left, 1 = right, ...; a mono device's one channel
/// is the left).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SoundChannel {
    #[default]
    Mix,
    Ch(u8),
}

impl SoundChannel {
    /// `mix`, a channel's id (`left`, `rear-right`, ...) or its number from
    /// 1 (`centre`, `center` and `3` are the same).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase().replace(['_', ' '], "-").replace("center", "centre");
        if s == "mix" {
            return Some(Self::Mix);
        }
        if let Ok(n) = s.parse::<usize>() {
            return (1..=MAX_CHANNELS).contains(&n).then(|| Self::Ch(n as u8 - 1));
        }
        CHANNEL_NAMES.iter().position(|(id, _, _)| *id == s).map(|i| Self::Ch(i as u8))
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Mix => "mix",
            Self::Ch(i) => CHANNEL_NAMES[(i as usize).min(MAX_CHANNELS - 1)].0,
        }
    }

    /// As the dialogs show it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mix => "Mix (all channels)",
            Self::Ch(i) => CHANNEL_NAMES[(i as usize).min(MAX_CHANNELS - 1)].1,
        }
    }

    /// As the stats bar and tags show it.
    pub fn short(self) -> &'static str {
        match self {
            Self::Mix => "mix",
            Self::Ch(i) => CHANNEL_NAMES[(i as usize).min(MAX_CHANNELS - 1)].2,
        }
    }

    pub const ALL: [SoundChannel; MAX_CHANNELS + 1] = [
        Self::Mix,
        Self::Ch(0),
        Self::Ch(1),
        Self::Ch(2),
        Self::Ch(3),
        Self::Ch(4),
        Self::Ch(5),
        Self::Ch(6),
        Self::Ch(7),
    ];
}

/// The parts of the spectrum the band gains and the sound metrics use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandPart {
    /// Up to [`MID_HZ`].
    Bass,
    Mid,
    /// From [`TREBLE_HZ`].
    Treble,
}

/// Where the bass ends and the treble starts, Hz (by a band's centre).
pub const MID_HZ: f32 = 250.0;
pub const TREBLE_HZ: f32 = 4000.0;

impl BandPart {
    /// The part band `b` belongs to.
    pub fn of(b: usize) -> Self {
        let c = band_centre(b);
        if c < MID_HZ {
            Self::Bass
        } else if c < TREBLE_HZ {
            Self::Mid
        } else {
            Self::Treble
        }
    }
}

/// How loud a part of the spectrum is: its bands' tilt-corrected mean
/// (as [`band_mix`] hears a solid's slice).
pub fn part_level(bands: &[f32; BANDS], part: BandPart) -> f32 {
    let (mut sum, mut n) = (0.0f32, 0usize);
    for (b, &a) in bands.iter().enumerate().filter(|(b, _)| BandPart::of(*b) == part) {
        sum += tilt(b) * if a.is_finite() { a.clamp(0.0, 1.0) } else { 0.0 };
        n += 1;
    }
    if n == 0 { 0.0 } else { (sum / n as f32).min(1.0) }
}

/// What is done to a sound before anything follows it (the Inputs
/// dialog's sound settings; channel gains are the meter's own).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundTuning {
    /// Multiplies the level and the bands (Sensitivity).
    pub gain: f32,
    /// A peak below this (0..=1 of full scale, before `gain`) counts as
    /// silence; 0 = no gate.
    pub gate: f32,
    /// The bass, mid and treble bands' multipliers.
    pub parts: [f32; 3],
}

impl Default for SoundTuning {
    fn default() -> Self {
        Self { gain: 1.0, gate: 0.0, parts: [1.0; 3] }
    }
}

impl SoundTuning {
    /// A gate `db` decibels below full scale (0 = none) as an amplitude.
    pub fn gate_of_db(db: u8) -> f32 {
        if db == 0 { 0.0 } else { 10f32.powf(-(db as f32) / 20.0) }
    }

    /// The peak and band amplitudes as they are followed.
    pub fn apply(&self, peak: f32, bands: &[f32; BANDS]) -> Heard {
        let peak = if peak.is_finite() { peak.max(0.0) } else { 0.0 };
        if peak < self.gate {
            return Heard::default();
        }
        let mut out = [0.0; BANDS];
        for (b, (o, &a)) in out.iter_mut().zip(bands).enumerate() {
            let part = match BandPart::of(b) {
                BandPart::Bass => self.parts[0],
                BandPart::Mid => self.parts[1],
                BandPart::Treble => self.parts[2],
            };
            *o = if a.is_finite() { a.max(0.0) * part * self.gain } else { 0.0 };
        }
        Heard { peak: peak * self.gain, bands: out }
    }
}

/// What one channel (or the mix) sounded like since it was last asked: its
/// highest peak and its latest band amplitudes, tuned.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Heard {
    pub peak: f32,
    pub bands: [f32; BANDS],
}

/// A sound device that is there now: its source, and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundDevice {
    pub source: SoundSource,
    pub name: String,
}

/// Readings → smooth, auto-gained level.
#[derive(Debug, Clone)]
pub struct Envelope {
    env: f32,
    reference: f32,
    floor: f32,
}

impl Default for Envelope {
    fn default() -> Self {
        Self::new()
    }
}

impl Envelope {
    /// Rise and fall time constants, seconds.
    pub const ATTACK: f32 = 0.03;
    pub const RELEASE: f32 = 0.25;
    /// How long the auto-gain reference takes to fall back after a loud part.
    pub const GAIN_DECAY: f32 = 8.0;
    /// Smallest reference: below this, sound counts as (near) silence and is
    /// not amplified to full size.
    pub const REF_FLOOR: f32 = 0.05;

    pub fn new() -> Self {
        Self::with_floor(Self::REF_FLOOR)
    }

    /// An envelope whose auto-gain reference never falls below `floor`
    /// (smaller for quiet signals such as single treble bands).
    pub fn with_floor(floor: f32) -> Self {
        let floor = if floor.is_finite() { floor.clamp(1e-4, 1.0) } else { Self::REF_FLOOR };
        Self { env: 0.0, reference: floor, floor }
    }

    /// Feed the reading since the last call; returns the level 0..=1.
    pub fn update(&mut self, value: f32, dt: f32) -> f32 {
        let p = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
        let dt = dt.clamp(0.0, 1.0);
        let tau = if p > self.env { Self::ATTACK } else { Self::RELEASE };
        self.env += (p - self.env) * (1.0 - (-dt / tau).exp());
        self.reference = (self.reference * (-dt / Self::GAIN_DECAY).exp()).max(self.env).max(self.floor);
        self.level()
    }

    pub fn level(&self) -> f32 {
        (self.env / self.reference).clamp(0.0, 1.0)
    }

    /// The auto-gain reference (what counts as full level now).
    pub fn reference(&self) -> f32 {
        self.reference
    }

    /// Change the smallest reference; takes effect on the next update.
    pub fn set_floor(&mut self, floor: f32) {
        if floor.is_finite() {
            self.floor = floor.clamp(1e-4, 1.0);
        }
    }
}

// ------------------------------------------------------------------ spectrum

/// Number of frequency bands.
pub const BANDS: usize = 12;
/// FFT block length, samples (about 43 ms at 48 kHz: enough for bass).
pub const FFT_N: usize = 2048;
/// Band range, Hz.
pub const BAND_LO: f32 = 20.0;
pub const BAND_HI: f32 = 16_000.0;
/// Frequency where a band's weight in [`bass_weighted`] has fallen to half.
pub const BASS_HZ: f32 = 150.0;

/// Edge `i` (0..=BANDS) of the log-spaced bands, Hz.
pub fn band_edge(i: usize) -> f32 {
    BAND_LO * (BAND_HI / BAND_LO).powf(i as f32 / BANDS as f32)
}

/// Geometric centre of band `b`, Hz.
pub fn band_centre(b: usize) -> f32 {
    (band_edge(b) * band_edge(b + 1)).sqrt()
}

/// Weight of band `b`: 1 at the lowest frequencies, ½ at [`BASS_HZ`], falling
/// further with frequency.
pub fn band_weight(b: usize) -> f32 {
    1.0 / (1.0 + band_centre(b) / BASS_HZ)
}

/// One value 0..=1 from the band amplitudes, low frequencies counting most:
/// a bass tone of a given loudness scores far higher than a treble one.
pub fn bass_weighted(bands: &[f32; BANDS]) -> f32 {
    let v: f32 = bands.iter().enumerate().map(|(b, &e)| band_weight(b) * if e.is_finite() { e.max(0.0) } else { 0.0 }).sum();
    v.clamp(0.0, 1.0)
}

// ------------------------------------------------------- solids ↔ frequencies

/// Auto-gain floor for a solid's band level ([`band_mix`]): single bands,
/// treble especially, are far quieter than the overall peak.
pub const BAND_REF_FLOOR: f32 = 0.01;
/// Width (in bands, one standard deviation) of a solid's slice of the
/// spectrum in [`band_mix`]: neighbouring solids overlap a little.
pub const BAND_SPREAD: f32 = 1.25;

/// How complex a solid is: its edge count (= faces + vertices − 2), faces
/// breaking ties (the icosahedron ranks above the dodecahedron).
pub fn complexity(kind: crate::scene::sdf::SolidKind) -> f32 {
    kind.complexity()
}

/// Each solid's place on the frequency gradient, 0 (bass) ..= 1 (treble):
/// the simplest solid in the scene gets 0, the most complex 1, the rest in
/// between on a log scale of [`complexity`]. Equal solids share a place; a
/// scene of one kind sits in the middle.
pub fn frequency_gradient(kinds: &[crate::scene::sdf::SolidKind]) -> Vec<f32> {
    let c: Vec<f32> = kinds.iter().map(|&k| complexity(k).ln()).collect();
    let (lo, hi) = c.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    c.iter().map(|&v| if hi - lo > 1e-6 { (v - lo) / (hi - lo) } else { 0.5 }).collect()
}

/// Frequency where [`tilt`] is 1, Hz.
pub const TILT_HZ: f32 = 1000.0;

/// Spectral tilt correction for band `b`: `√(f / TILT_HZ)`. Music falls off
/// about 3 dB per octave (a pink spectrum), so after this every band of
/// typical material reads about equally loud and treble solids move too.
pub fn tilt(b: usize) -> f32 {
    (band_centre(b) / TILT_HZ).sqrt()
}

/// A solid's level from the band amplitudes: a Gaussian-weighted average of
/// the tilt-corrected bands around band `pos × (BANDS − 1)`, so `pos` 0
/// hears the bass and 1 the treble.
pub fn band_mix(bands: &[f32; BANDS], pos: f32) -> f32 {
    let p = if pos.is_finite() { pos.clamp(0.0, 1.0) } else { 0.0 };
    let centre = p * (BANDS - 1) as f32;
    let (mut sum, mut wsum) = (0.0, 0.0);
    for (b, &a) in bands.iter().enumerate() {
        let d = (b as f32 - centre) / BAND_SPREAD;
        let w = (-0.5 * d * d).exp();
        sum += w * tilt(b) * if a.is_finite() { a.clamp(0.0, 1.0) } else { 0.0 };
        wsum += w;
    }
    (sum / wsum).min(1.0)
}

/// Where a sound sits on the spectrum, 0 (all bass) ..= 1 (all treble): the
/// tilt-corrected band amplitudes' centre of mass (so typical music sits
/// mid-way). `None` in silence.
pub fn spectral_place(bands: &[f32; BANDS]) -> Option<f32> {
    let (mut sum, mut wsum) = (0.0f32, 0.0f32);
    for (b, &a) in bands.iter().enumerate() {
        let w = tilt(b) * if a.is_finite() { a.clamp(0.0, 1.0) } else { 0.0 };
        sum += w * b as f32;
        wsum += w;
    }
    (wsum > 1e-4).then(|| (sum / wsum / (BANDS - 1) as f32).clamp(0.0, 1.0))
}

/// Light reactivity's pitch: [`spectral_place`] smoothed over time, held
/// through silence.
#[derive(Debug, Clone)]
pub struct Pitch {
    place: f32,
}

impl Default for Pitch {
    fn default() -> Self {
        Self { place: 0.5 }
    }
}

impl Pitch {
    /// Smoothing time constant, seconds.
    pub const TAU: f32 = 0.35;

    /// Feed the latest bands; returns the place 0..=1.
    pub fn update(&mut self, bands: &[f32; BANDS], dt: f32) -> f32 {
        if let Some(p) = spectral_place(bands) {
            let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 };
            self.place += (p - self.place) * (1.0 - (-dt / Self::TAU).exp());
        }
        self.place
    }
}

/// Each solid's auto-gain never reaches below this share of the loudest
/// solid's: a sound with nothing in a solid's slice leaves it calm instead
/// of amplifying the leftovers to full size.
pub const BAND_RELATIVE_FLOOR: f32 = 0.1;

/// Per-solid levels 0..=1 from the spectrum, each solid listening to its
/// place on the frequency gradient ([`frequency_gradient`]).
#[derive(Debug, Clone)]
pub struct SolidLevels {
    places: Vec<f32>,
    env: Vec<Envelope>,
    levels: Vec<f32>,
}

impl SolidLevels {
    pub fn new(places: Vec<f32>) -> Self {
        let env = places.iter().map(|_| Envelope::with_floor(BAND_REF_FLOOR)).collect();
        let levels = vec![0.0; places.len()];
        Self { places, env, levels }
    }

    pub fn places(&self) -> &[f32] {
        &self.places
    }

    /// Feed the latest band amplitudes; returns one level per solid.
    pub fn update(&mut self, bands: &[f32; BANDS], dt: f32) -> &[f32] {
        let loudest = self.env.iter().map(Envelope::reference).fold(0.0, f32::max);
        let floor = BAND_REF_FLOOR.max(BAND_RELATIVE_FLOOR * loudest);
        for ((&p, e), l) in self.places.iter().zip(&mut self.env).zip(&mut self.levels) {
            e.set_floor(floor);
            *l = e.update(band_mix(bands, p), dt);
        }
        &self.levels
    }
}

/// In-place radix-2 complex FFT; `re.len()` must be a power of two.
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
        }
        len <<= 1;
    }
}

/// Hann-windowed FFT → band amplitudes.
pub struct Analyzer {
    window: Vec<f32>,
    gain: f32,
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer {
    pub fn new() -> Self {
        let window: Vec<f32> = (0..FFT_N)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / FFT_N as f32).cos())
            .collect();
        // A full-scale sine then reads as amplitude 1 at its bin.
        let gain = 2.0 / window.iter().sum::<f32>();
        Self { window, gain, re: vec![0.0; FFT_N], im: vec![0.0; FFT_N] }
    }

    /// Amplitude (0..≈1 of full scale) of the strongest component in each
    /// band of the last [`FFT_N`] `samples` (mono) at `rate` Hz.
    pub fn bands(&mut self, samples: &[f32], rate: f32) -> [f32; BANDS] {
        let mut out = [0.0; BANDS];
        if samples.len() < FFT_N || rate <= 0.0 {
            return out;
        }
        let s = &samples[samples.len() - FFT_N..];
        for i in 0..FFT_N {
            self.re[i] = if s[i].is_finite() { s[i] } else { 0.0 } * self.window[i];
            self.im[i] = 0.0;
        }
        fft(&mut self.re, &mut self.im);
        let hz_per_bin = rate / FFT_N as f32;
        for k in 1..FFT_N / 2 {
            let f = k as f32 * hz_per_bin;
            if !(BAND_LO..BAND_HI).contains(&f) {
                continue;
            }
            let b = (((f / BAND_LO).ln() / (BAND_HI / BAND_LO).ln()) * BANDS as f32) as usize;
            let a = self.re[k].hypot(self.im[k]) * self.gain;
            let b = b.min(BANDS - 1);
            out[b] = out[b].max(a);
        }
        out
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_stays_at_zero() {
        let mut e = Envelope::new();
        for _ in 0..200 {
            assert_eq!(e.update(0.0, 1.0 / 60.0), 0.0);
        }
    }

    #[test]
    fn rises_fast_falls_slower_and_auto_gains() {
        let dt = 1.0 / 60.0;
        let mut e = Envelope::new();
        // a quiet tone (peak 0.2) reaches full level: the reference follows it
        let mut l = 0.0;
        for _ in 0..30 {
            l = e.update(0.2, dt);
        }
        assert!(l > 0.95, "auto-gained to full: {l}");
        // attack: from silence to most of the way within ~0.1 s
        let mut e = Envelope::new();
        let mut t = 0;
        while e.update(0.5, dt) < 0.9 {
            t += 1;
        }
        assert!(t <= 8, "attack frames {t}");
        // release: after the sound stops, it takes several frames to fall
        let after: Vec<f32> = (0..30).map(|_| e.update(0.0, dt)).collect();
        assert!(after[0] > 0.8 && after[5] > 0.3, "falls gradually: {after:?}");
        assert!(after[29] < 0.2, "and does fall: {}", after[29]);
        // after a loud burst, a quiet part shows as a small level at first
        let mut e = Envelope::new();
        for _ in 0..30 {
            e.update(1.0, dt);
        }
        for _ in 0..30 {
            e.update(0.2, dt);
        }
        assert!(e.level() < 0.35, "quiet after loud: {}", e.level());
        // ... and grows back as the reference decays
        for _ in 0..60 * 20 {
            e.update(0.2, dt);
        }
        assert!(e.level() > 0.95, "re-gained: {}", e.level());
    }

    #[test]
    fn near_silence_is_not_amplified() {
        let mut e = Envelope::new();
        for _ in 0..600 {
            e.update(0.005, 1.0 / 60.0);
        }
        assert!(e.level() < 0.15, "noise floor stays small: {}", e.level());
    }

    /// One FFT block of a sine at `hz`.
    fn sine(hz: f32, amp: f32, rate: f32) -> Vec<f32> {
        (0..FFT_N).map(|i| amp * (2.0 * std::f32::consts::PI * hz * i as f32 / rate).sin()).collect()
    }

    #[test]
    fn fft_finds_a_sine() {
        let n = 64;
        let mut re: Vec<f32> = (0..n).map(|i| (2.0 * std::f32::consts::PI * 5.0 * i as f32 / n as f32).cos()).collect();
        let mut im = vec![0.0; n];
        fft(&mut re, &mut im);
        let mag: Vec<f32> = re.iter().zip(&im).map(|(r, i)| r.hypot(*i)).collect();
        assert!((mag[5] - n as f32 / 2.0).abs() < 1e-3 && (mag[59] - n as f32 / 2.0).abs() < 1e-3);
        assert!(mag.iter().enumerate().all(|(k, &m)| k == 5 || k == 59 || m < 1e-3));
    }

    #[test]
    fn bands_place_tones_and_measure_amplitude() {
        let mut a = Analyzer::new();
        let rate = 48_000.0;
        // tones on FFT bins 2, 19 and 213 (≈47 Hz, 445 Hz, 4.99 kHz), away from band edges
        let bin = |k: f32| k * rate / FFT_N as f32;
        for (hz, amp) in [(bin(2.0), 0.5), (bin(19.0), 0.8), (bin(213.0), 0.3)] {
            let b = a.bands(&sine(hz, amp, rate), rate);
            let strongest = (0..BANDS).max_by(|&i, &j| b[i].total_cmp(&b[j])).unwrap();
            assert!(band_edge(strongest) <= hz && hz < band_edge(strongest + 1), "{hz} Hz in band {strongest}: {b:?}");
            assert!((b[strongest] - amp).abs() < 0.12 * amp, "{hz} Hz amplitude {} vs {amp}", b[strongest]);
        }
        assert_eq!(a.bands(&[0.0; FFT_N], rate), [0.0; BANDS], "silence");
        assert_eq!(a.bands(&[0.5; 10], rate), [0.0; BANDS], "too short");
    }

    #[test]
    fn low_frequencies_weigh_most() {
        let mut a = Analyzer::new();
        let rate = 48_000.0;
        let score = |hz: f32, a: &mut Analyzer| bass_weighted(&a.bands(&sine(hz, 0.5, rate), rate));
        let (bass, mid, treble) = (score(50.0, &mut a), score(800.0, &mut a), score(6000.0, &mut a));
        assert!(bass > 2.0 * mid && mid > 2.0 * treble, "{bass} {mid} {treble}");
        assert!(bass > 0.3, "a loud bass tone scores high: {bass}");
        for b in 1..BANDS {
            assert!(band_weight(b) < band_weight(b - 1));
        }
        assert!((band_weight(0) - 1.0).abs() < 0.25);
        assert_eq!(bass_weighted(&[f32::NAN; BANDS]), 0.0);
        assert_eq!(bass_weighted(&[10.0; BANDS]), 1.0, "clamped");
    }

    #[test]
    fn sound_sources_as_text() {
        use SoundSource as S;
        for s in [S::Off, S::Output, S::Input, S::OutputDevice("{0.0.0.0}.{ab}".into()), S::InputDevice("{0.0.1.0}.{CD}".into())] {
            assert_eq!(S::parse(&s.id()), Some(s));
        }
        assert_eq!(S::parse(" OUTPUT "), Some(S::Output));
        for bad in ["", "speaker", "output:", "input: ", "off:x", "output:a\nb", &format!("input:{}", "x".repeat(300))] {
            assert_eq!(S::parse(bad), None, "{bad}");
        }
        assert!(S::Input.is_input() && !S::OutputDevice("x".into()).is_input());
    }

    #[test]
    fn channels_by_name_or_number() {
        use SoundChannel as C;
        for c in C::ALL {
            assert_eq!(C::parse(c.id()), Some(c));
        }
        assert_eq!(C::parse(" Left "), Some(C::Ch(0)));
        assert_eq!(C::parse("2"), Some(C::Ch(1)));
        assert_eq!(C::parse("center"), Some(C::Ch(2)));
        assert_eq!(C::parse("rear_right"), Some(C::Ch(5)));
        assert_eq!(C::parse("8"), Some(C::Ch(7)));
        for bad in ["", "0", "9", "up", "left:"] {
            assert_eq!(C::parse(bad), None, "{bad}");
        }
        assert_eq!((C::Mix.short(), C::Ch(1).short(), C::Ch(3).name()), ("mix", "R", "LFE (subwoofer)"));
    }

    #[test]
    fn the_spectrum_in_three_parts() {
        let parts: Vec<BandPart> = (0..BANDS).map(BandPart::of).collect();
        assert_eq!(parts[0], BandPart::Bass);
        assert_eq!(parts[BANDS - 1], BandPart::Treble);
        assert!(parts.contains(&BandPart::Mid));
        assert!(parts.windows(2).all(|w| w[0] as u8 <= w[1] as u8), "in order: {parts:?}");
        let mut bands = [0.0; BANDS];
        bands[0] = 0.5;
        assert!(part_level(&bands, BandPart::Bass) > 0.0);
        assert_eq!((part_level(&bands, BandPart::Mid), part_level(&bands, BandPart::Treble)), (0.0, 0.0));
        assert_eq!(part_level(&[f32::NAN; BANDS], BandPart::Mid), 0.0);
        assert!(part_level(&[10.0; BANDS], BandPart::Treble) <= 1.0);
    }

    #[test]
    fn tuning_gates_and_weighs_the_parts() {
        let bands = [0.1; BANDS];
        let none = SoundTuning::default().apply(0.3, &bands);
        assert_eq!((none.peak, none.bands), (0.3, bands), "untuned: as it is");
        let t = SoundTuning { gain: 2.0, gate: SoundTuning::gate_of_db(40), parts: [0.0, 1.0, 4.0] };
        assert!((SoundTuning::gate_of_db(40) - 0.01).abs() < 1e-6 && SoundTuning::gate_of_db(0) == 0.0);
        assert_eq!(t.apply(0.005, &bands), Heard::default(), "below the gate: silence");
        let h = t.apply(0.3, &bands);
        assert!((h.peak - 0.6).abs() < 1e-6);
        for (b, &a) in h.bands.iter().enumerate() {
            let want = match BandPart::of(b) {
                BandPart::Bass => 0.0,
                BandPart::Mid => 0.2,
                BandPart::Treble => 0.8,
            };
            assert!((a - want).abs() < 1e-6, "band {b}: {a}");
        }
        assert_eq!(t.apply(f32::NAN, &bands), Heard::default());
    }

    #[test]
    fn simple_solids_get_bass_complex_ones_treble() {
        use crate::scene::sdf::SolidKind as K;
        let kinds = [K::Icosahedron, K::Cube, K::Tetrahedron, K::Dodecahedron, K::Octahedron];
        let g = frequency_gradient(&kinds);
        assert_eq!(g[2], 0.0, "tetrahedron: lowest");
        assert_eq!(g[0], 1.0, "icosahedron: highest");
        assert!(g[2] < g[1] && g[1] < g[4] && g[4] < g[3] && g[3] < g[0], "gradient order {g:?}");
        // one kind only: middle of the spectrum
        assert_eq!(frequency_gradient(&[K::Cube, K::Cube]), vec![0.5, 0.5]);
        // Archimedean solids extend the scale
        let g = frequency_gradient(&[K::Tetrahedron, K::Icosahedron, K::TruncatedIcosahedron]);
        assert!(g[0] == 0.0 && g[1] > 0.3 && g[1] < 0.8 && g[2] == 1.0, "{g:?}");
    }

    #[test]
    fn band_mix_follows_the_solids_place() {
        let mut a = Analyzer::new();
        let rate = 48_000.0;
        let bin = |k: f32| k * rate / FFT_N as f32;
        let bass = a.bands(&sine(bin(2.0), 0.5, rate), rate);
        let treble = a.bands(&sine(bin(300.0), 0.5, rate), rate);
        // a bass tone moves the bass solid, not the treble one, and vice versa
        assert!(band_mix(&bass, 0.0) > 5.0 * band_mix(&bass, 1.0), "{bass:?}");
        assert!(band_mix(&treble, 1.0) > 5.0 * band_mix(&treble, 0.0), "{treble:?}");
        // in between, the level slides along the gradient
        let mid: Vec<f32> = (0..=4).map(|i| band_mix(&treble, i as f32 / 4.0)).collect();
        assert!(mid.windows(2).all(|w| w[0] <= w[1] + 1e-6), "{mid:?}");
        assert_eq!(band_mix(&[0.0; BANDS], 0.5), 0.0);
        assert_eq!(band_mix(&[f32::NAN; BANDS], f32::NAN), 0.0);
        // band envelopes auto-gain small levels
        let mut e = Envelope::with_floor(BAND_REF_FLOOR);
        let mut l = 0.0;
        for _ in 0..30 {
            l = e.update(0.02, 1.0 / 60.0);
        }
        assert!(l > 0.95, "{l}");
    }

    #[test]
    fn solid_levels_split_the_spectrum() {
        let mut a = Analyzer::new();
        let rate = 48_000.0;
        let bin = |k: f32| k * rate / FFT_N as f32;
        let dt = 1.0 / 60.0;
        let run = |bands: [f32; BANDS]| {
            let mut s = SolidLevels::new(vec![0.0, 0.5, 1.0]);
            for _ in 0..120 {
                s.update(&bands, dt);
            }
            s.update(&bands, dt).to_vec()
        };
        // a bass tone: the simplest solid at full size, the most complex calm
        let l = run(a.bands(&sine(bin(2.0), 0.3, rate), rate));
        assert!(l[0] > 0.9 && l[2] < 0.15, "bass tone {l:?}");
        // a treble tone: the other way round
        let l = run(a.bands(&sine(bin(400.0), 0.3, rate), rate));
        assert!(l[2] > 0.9 && l[0] < 0.15, "treble tone {l:?}");
        // a mid tone: the middle solid leads
        let l = run(a.bands(&sine(bin(25.0), 0.3, rate), rate));
        assert!(l[1] > 0.9 && l[0] < 0.5 && l[2] < 0.5, "mid tone {l:?}");
        // a pink-ish spectrum (falling 3 dB/octave, like music): all move
        let mut pink = [0.0; BANDS];
        for (b, v) in pink.iter_mut().enumerate() {
            *v = 0.05 / tilt(b);
        }
        let l = run(pink);
        assert!(l.iter().all(|&v| v > 0.9), "pink {l:?}");
        // silence: all still
        assert!(run([0.0; BANDS]).iter().all(|&v| v == 0.0));
    }

    #[test]
    fn pitch_follows_the_spectrum() {
        let mut a = Analyzer::new();
        let rate = 48_000.0;
        let bin = |k: f32| k * rate / FFT_N as f32;
        let bass = spectral_place(&a.bands(&sine(bin(2.0), 0.5, rate), rate)).unwrap();
        let mid = spectral_place(&a.bands(&sine(bin(25.0), 0.5, rate), rate)).unwrap();
        let treble = spectral_place(&a.bands(&sine(bin(400.0), 0.5, rate), rate)).unwrap();
        assert!(bass < 0.15 && treble > 0.85 && bass < mid && mid < treble, "{bass} {mid} {treble}");
        assert_eq!(spectral_place(&[0.0; BANDS]), None, "silence");
        // smoothed, and held through silence
        let mut p = Pitch::default();
        let hi = a.bands(&sine(bin(400.0), 0.5, rate), rate);
        let first = p.update(&hi, 1.0 / 60.0);
        assert!(first > 0.5 && first < 0.6, "glides: {first}");
        for _ in 0..120 {
            p.update(&hi, 1.0 / 60.0);
        }
        let settled = p.update(&[0.0; BANDS], 1.0 / 60.0);
        assert!(settled > 0.85, "{settled}");
        assert_eq!(p.update(&[f32::NAN; BANDS], f32::NAN), settled);
    }

    #[test]
    fn junk_input_is_safe() {
        let mut e = Envelope::new();
        for v in [f32::NAN, f32::INFINITY, -1.0, 5.0] {
            let l = e.update(v, 0.016);
            assert!((0.0..=1.0).contains(&l));
        }
    }
}
