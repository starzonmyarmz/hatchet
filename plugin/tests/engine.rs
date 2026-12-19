mod support;

use std::f64::consts::PI;

use hatchet::engine::{Controls, Engine, Settings, Voice};

const SR: f32 = 48_000.0;

/// Runs mono input through the engine in host-sized blocks and returns the
/// left output. The engine starts at `settings` rather than gliding to them.
fn render_at(input: &[f32], settings: Settings, sample_rate: f32) -> Vec<f32> {
    let mut engine = Engine::new(sample_rate);
    engine.set(settings);
    engine.reset();
    let mut left = input.to_vec();
    let mut right = input.to_vec();
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
    }
    left
}

fn render(input: &[f32], settings: Settings) -> Vec<f32> {
    render_at(input, settings, SR)
}

fn riff() -> Vec<f32> {
    let (samples, rate) = support::read_wav(&support::path("di", "riff.wav"));
    assert_eq!(rate, SR as u32, "the riff is recorded at 48 kHz");
    samples
}

fn sine(freq: f64, amplitude: f64, seconds: f64) -> Vec<f32> {
    let sr = SR as f64;
    (0..(seconds * sr) as usize).map(|i| (amplitude * (2.0 * PI * freq * i as f64 / sr).sin()) as f32).collect()
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// The amplitude of `freq` in `x`, by Goertzel.
fn magnitude(x: &[f32], freq: f64) -> f64 {
    let w = 2.0 * PI * freq / SR as f64;
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for &v in x {
        let s0 = v as f64 + c * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    (s1 * s1 + s2 * s2 - c * s1 * s2).sqrt() * 2.0 / x.len() as f64
}

fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}

fn second_half(x: &[f32]) -> &[f32] {
    &x[x.len() / 2..]
}

#[test]
fn saw_riff_matches_golden() {
    support::check_golden("saw-riff", &render(&riff(), Settings::default()), SR as u32);
}

#[test]
fn muff_riff_matches_golden() {
    let settings = Settings { voice: Voice::Muff, ..Settings::default() };
    support::check_golden("muff-riff", &render(&riff(), settings), SR as u32);
}

#[test]
fn octave_riff_matches_golden() {
    let settings = Settings { voice: Voice::Muff, octave: 0.8, fuzz: 0.9, ..Settings::default() };
    support::check_golden("octave-riff", &render(&riff(), settings), SR as u32);
}

#[test]
fn the_voices_are_about_as_loud_as_each_other() {
    let input = riff();
    let saw = rms(&render(&input, Settings::default()));
    let muff = rms(&render(&input, Settings { voice: Voice::Muff, ..Settings::default() }));
    let gap = db(saw / muff).abs();
    assert!(gap < 3.0, "Saw and Muff differ by {gap:.1} dB");
}

#[test]
fn it_hits_the_amp_harder_than_the_dry_guitar() {
    let input = riff();
    let gain = db(rms(&render(&input, Settings::default())) / rms(&input));
    assert!((3.0..18.0).contains(&gain), "default output is {gain:.1} dB over the DI");
}

#[test]
fn stomp_off_fades_to_the_dry_signal() {
    let input = support::tone(110.0, 2.0, SR);
    let mut engine = Engine::new(SR);
    engine.set(Settings { stomp: false, ..Settings::default() });
    let (mut left, mut right) = (input.clone(), input.clone());
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
    }
    assert_eq!(second_half(&left), second_half(&input));
}

#[test]
fn blend_at_zero_passes_the_dry_signal() {
    let input = support::tone(110.0, 0.2, SR);
    assert_eq!(render(&input, Settings { blend: 0.0, ..Settings::default() }), input);
}

#[test]
fn silence_stays_silent() {
    let out = render(&vec![0.0; 48_000], Settings { octave: 1.0, ..Settings::default() });
    assert!(out.iter().all(|&s| s == 0.0));
}

#[test]
fn tight_cuts_the_lows_before_the_fuzz() {
    let input = sine(60.0, 0.001, 0.5);
    let quiet = Settings { fuzz: 0.0, gate: 0.0, push_db: 0.0, ..Settings::default() };
    let loose = rms(second_half(&render(&input, Settings { tight_hz: 40.0, ..quiet })));
    let tight = rms(second_half(&render(&input, Settings { tight_hz: 500.0, ..quiet })));
    assert!(db(loose / tight) > 20.0, "Tight only cut {:.1} dB at 60 Hz", db(loose / tight));
}

#[test]
fn push_lifts_the_mids_into_the_fuzz() {
    let input = sine(900.0, 0.0005, 0.5);
    let quiet = Settings { fuzz: 0.0, gate: 0.0, voice: Voice::Muff, ..Settings::default() };
    let flat = rms(second_half(&render(&input, Settings { push_db: 0.0, ..quiet })));
    let pushed = rms(second_half(&render(&input, Settings { push_db: 12.0, ..quiet })));
    let lift = db(pushed / flat);
    assert!((11.0..13.0).contains(&lift), "Push lifted 900 Hz by {lift:.1} dB");
}

#[test]
fn octave_adds_the_octave_up() {
    // The clippers are symmetric, so alone they make only odd harmonics.
    let input = sine(220.0, 0.3, 0.5);
    let base = Settings { gate: 0.0, tight_hz: 40.0, ..Settings::default() };
    let plain = render(&input, base);
    let octave = render(&input, Settings { octave: 1.0, ..base });
    let plain_ratio = magnitude(second_half(&plain), 440.0) / magnitude(second_half(&plain), 220.0);
    let octave_ratio = magnitude(second_half(&octave), 440.0) / magnitude(second_half(&octave), 220.0);
    assert!(plain_ratio < 0.05, "no octave already has 440 Hz at {plain_ratio:.3}");
    assert!(octave_ratio > 1.0, "the octave is only {octave_ratio:.3} of the fundamental");
}

#[test]
fn the_gate_shuts_a_quiet_tail() {
    let mut input = sine(110.0, 0.3, 0.5);
    input.extend(sine(110.0, 0.0001, 1.0));
    let tail = |x: &[f32]| rms(&x[x.len() - 24_000..]);
    let open = tail(&render(&input, Settings { gate: 0.0, ..Settings::default() }));
    let gated = tail(&render(&input, Settings { gate: 0.5, ..Settings::default() }));
    assert!(open > 0.0005, "the ungated tail is already quiet ({open})");
    assert!(gated < open * 0.01, "the gate left {:.1} dB", db(gated / open));
}

#[test]
fn the_gate_lets_playing_through() {
    let input = riff();
    let open = rms(&render(&input, Settings { gate: 0.0, ..Settings::default() }));
    let gated = rms(&render(&input, Settings { gate: 0.3, ..Settings::default() }));
    assert!(db(open / gated) < 1.0, "the default gate cuts {:.1} dB of the riff", db(open / gated));
}

#[test]
fn tone_darkens_the_top() {
    let input = riff();
    let dark = render(&input, Settings { tone: 0.0, ..Settings::default() });
    let bright = render(&input, Settings { tone: 1.0, ..Settings::default() });
    assert!(db(magnitude(&bright, 5000.0) / magnitude(&dark, 5000.0)) > 10.0);
}

#[test]
fn extremes_stay_finite_at_every_sample_rate() {
    let extremes = [
        Settings {
            fuzz: 1.0,
            octave: 1.0,
            push_db: 15.0,
            tight_hz: 40.0,
            tone: 1.0,
            level_db: 12.0,
            ..Settings::default()
        },
        Settings {
            voice: Voice::Muff,
            fuzz: 1.0,
            octave: 1.0,
            tight_hz: 500.0,
            tone: 0.0,
            gate: 1.0,
            ..Settings::default()
        },
    ];
    for rate in [22_050.0, 44_100.0, 96_000.0, 192_000.0] {
        let input: Vec<f32> = support::tone(82.0, 0.5, rate).iter().map(|s| s * 3.0).collect();
        for s in extremes {
            let out = render_at(&input, s, rate);
            assert!(out.iter().all(|v| v.is_finite() && v.abs() < 8.0), "{rate} Hz: {s:?}");
        }
    }
}

#[test]
fn bite_tightens_and_pushes_together() {
    let loose = Controls { bite: 0.0, ..Controls::default() }.settings();
    let bitten = Controls { bite: 1.0, ..Controls::default() }.settings();
    assert!(bitten.tight_hz > loose.tight_hz * 4.0);
    assert!(bitten.push_db > loose.push_db + 10.0);
}

#[test]
fn a_clean_boost_never_gates() {
    assert_eq!(Controls { fuzz: 0.0, ..Controls::default() }.settings().gate, 0.0);
    assert!(Controls { fuzz: 1.0, ..Controls::default() }.settings().gate > Settings::default().gate);
}
