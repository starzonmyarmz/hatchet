mod support;

use hatchet::engine::{Controls, Engine, Voice};
use hatchet::params::HatchetParams;
use hatchet::presets::{describe, PRESETS};
use nice_plug::prelude::Param;

fn render(controls: Controls) -> Vec<f32> {
    let (input, rate) = support::read_wav(&support::path("di", "riff.wav"));
    let mut engine = Engine::new(rate as f32);
    engine.set(controls.settings());
    engine.reset();
    let (mut left, mut right) = (input.clone(), input);
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
    }
    left
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

#[test]
fn names_are_unique_and_short() {
    for (i, p) in PRESETS.iter().enumerate() {
        assert!(p.name.len() <= 14, "{} is too long for the panel", p.name);
        assert!(PRESETS[i + 1..].iter().all(|q| q.name != p.name), "{} is repeated", p.name);
    }
}

#[test]
fn the_first_preset_is_the_default_sound() {
    let params = HatchetParams::default();
    let init = describe(|c| params.normalized(c));
    let first = &init[0]["values"];
    assert_eq!(init[0]["name"], "Init");
    for (id, v) in params.normalized(&Controls::default()) {
        assert_eq!(first[id].as_f64().unwrap() as f32, v, "{id}");
    }
}

#[test]
fn presets_leave_blend_and_stomp_alone() {
    let params = HatchetParams::default();
    for p in PRESETS {
        assert_eq!((p.controls.blend, p.controls.stomp), (1.0, true), "{}", p.name);
        let ids: Vec<_> = params.normalized(&p.controls).into_iter().map(|(id, _)| id).collect();
        assert!(!ids.contains(&"blend") && !ids.contains(&"stomp"), "{}", p.name);
    }
}

#[test]
fn presets_survive_the_trip_through_the_params() {
    let params = HatchetParams::default();
    for p in PRESETS {
        let c = &p.controls;
        let n: std::collections::HashMap<_, _> = params.normalized(c).into_iter().collect();
        for (id, v) in &n {
            assert!((0.0..=1.0).contains(v), "{}: {id} = {v} is off the knob", p.name);
        }
        let near = |a: f32, b: f64| (a as f64 - b).abs() < 1e-3 * b.abs().max(1.0);
        assert!(near(params.bite.preview_plain(n["bite"]), c.bite), "{} bite", p.name);
        assert!(near(params.octave.preview_plain(n["octave"]), c.octave), "{} octave", p.name);
        assert!(near(params.fuzz.preview_plain(n["fuzz"]), c.fuzz), "{} fuzz", p.name);
        assert!(near(params.tone.preview_plain(n["tone"]), c.tone), "{} tone", p.name);
        assert!(near(params.level.preview_plain(n["level"]), c.level_db), "{} level", p.name);
        assert_eq!(n["voice"] >= 0.5, c.voice == Voice::Muff, "{} voice", p.name);
    }
}

#[test]
fn presets_sit_near_the_init_level() {
    let init = rms(&render(PRESETS[0].controls));
    let mut off = Vec::new();
    for p in PRESETS {
        let out = render(p.controls);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() < 4.0), "{} blew up", p.name);
        let gap = 20.0 * (rms(&out) / init).log10();
        if gap.abs() >= 3.0 {
            off.push(format!("{} is {gap:+.1} dB from Init", p.name));
        }
    }
    assert!(off.is_empty(), "{}", off.join("; "));
}
