use crate::engine::{Settings, Voice};
use nice_plug::prelude::*;

#[derive(Enum, Clone, Copy, PartialEq, Debug)]
pub enum VoiceParam {
    Saw,
    Muff,
}

#[derive(Params)]
pub struct HatchetParams {
    #[id = "voice"]
    pub voice: EnumParam<VoiceParam>,
    #[id = "tight"]
    pub tight: FloatParam,
    #[id = "push"]
    pub push: FloatParam,
    #[id = "octave"]
    pub octave: FloatParam,
    #[id = "fuzz"]
    pub fuzz: FloatParam,
    #[id = "tone"]
    pub tone: FloatParam,
    #[id = "gate"]
    pub gate: FloatParam,
    #[id = "level"]
    pub level: FloatParam,
    #[id = "blend"]
    pub blend: FloatParam,
    #[id = "stomp"]
    pub stomp: BoolParam,
}

fn percent(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

fn decibels(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_step_size(0.1)
        .with_unit(" dB")
        .with_value_to_string(formatters::v2s_f32_rounded(1))
}

impl Default for HatchetParams {
    fn default() -> Self {
        let s = Settings::default();
        Self {
            voice: EnumParam::new("Voice", VoiceParam::Saw),
            tight: FloatParam::new(
                "Tight",
                s.tight_hz as f32,
                FloatRange::Skewed { min: 40.0, max: 500.0, factor: FloatRange::skew_factor(-1.0) },
            )
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(0))
            .with_string_to_value(formatters::s2v_f32_hz_then_khz()),
            push: decibels("Push", s.push_db as f32, 0.0, 15.0),
            octave: percent("Octave", s.octave as f32),
            fuzz: percent("Fuzz", s.fuzz as f32),
            tone: percent("Tone", s.tone as f32),
            gate: percent("Gate", s.gate as f32),
            level: decibels("Level", s.level_db as f32, -24.0, 12.0),
            blend: percent("Blend", s.blend as f32),
            stomp: BoolParam::new("Stomp", s.stomp),
        }
    }
}

impl HatchetParams {
    /// Every preset parameter's normalized value for `s`, by ID: what the
    /// editor sends when a preset is chosen. Blend and Stomp stay out.
    pub fn normalized(&self, s: &Settings) -> Vec<(&'static str, f32)> {
        let voice = match s.voice {
            Voice::Saw => VoiceParam::Saw,
            Voice::Muff => VoiceParam::Muff,
        };
        vec![
            ("voice", self.voice.preview_normalized(voice)),
            ("tight", self.tight.preview_normalized(s.tight_hz as f32)),
            ("push", self.push.preview_normalized(s.push_db as f32)),
            ("octave", self.octave.preview_normalized(s.octave as f32)),
            ("fuzz", self.fuzz.preview_normalized(s.fuzz as f32)),
            ("tone", self.tone.preview_normalized(s.tone as f32)),
            ("gate", self.gate.preview_normalized(s.gate as f32)),
            ("level", self.level.preview_normalized(s.level_db as f32)),
        ]
    }

    pub fn settings(&self) -> Settings {
        Settings {
            voice: match self.voice.value() {
                VoiceParam::Saw => Voice::Saw,
                VoiceParam::Muff => Voice::Muff,
            },
            tight_hz: self.tight.value() as f64,
            push_db: self.push.value() as f64,
            octave: self.octave.value() as f64,
            fuzz: self.fuzz.value() as f64,
            tone: self.tone.value() as f64,
            gate: self.gate.value() as f64,
            level_db: self.level.value() as f64,
            blend: self.blend.value() as f64,
            stomp: self.stomp.value(),
        }
    }
}
