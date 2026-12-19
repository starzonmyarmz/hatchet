use crate::engine::{Controls, Voice};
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
    #[id = "bite"]
    pub bite: FloatParam,
    #[id = "octave"]
    pub octave: FloatParam,
    #[id = "fuzz"]
    pub fuzz: FloatParam,
    #[id = "tone"]
    pub tone: FloatParam,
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

impl Default for HatchetParams {
    fn default() -> Self {
        let c = Controls::default();
        Self {
            voice: EnumParam::new("Voice", VoiceParam::Saw),
            bite: percent("Bite", c.bite as f32),
            octave: percent("Octave", c.octave as f32),
            fuzz: percent("Fuzz", c.fuzz as f32),
            tone: percent("Tone", c.tone as f32),
            level: FloatParam::new("Level", c.level_db as f32, FloatRange::Linear { min: -24.0, max: 12.0 })
                .with_step_size(0.1)
                .with_unit(" dB")
                .with_value_to_string(formatters::v2s_f32_rounded(1)),
            blend: percent("Blend", c.blend as f32),
            stomp: BoolParam::new("Stomp", c.stomp),
        }
    }
}

impl HatchetParams {
    /// Every preset parameter's normalized value for `c`, by ID: what the
    /// editor sends when a preset is chosen. Blend and Stomp stay out.
    pub fn normalized(&self, c: &Controls) -> Vec<(&'static str, f32)> {
        let voice = match c.voice {
            Voice::Saw => VoiceParam::Saw,
            Voice::Muff => VoiceParam::Muff,
        };
        vec![
            ("voice", self.voice.preview_normalized(voice)),
            ("bite", self.bite.preview_normalized(c.bite as f32)),
            ("octave", self.octave.preview_normalized(c.octave as f32)),
            ("fuzz", self.fuzz.preview_normalized(c.fuzz as f32)),
            ("tone", self.tone.preview_normalized(c.tone as f32)),
            ("level", self.level.preview_normalized(c.level_db as f32)),
        ]
    }

    pub fn controls(&self) -> Controls {
        Controls {
            voice: match self.voice.value() {
                VoiceParam::Saw => Voice::Saw,
                VoiceParam::Muff => Voice::Muff,
            },
            bite: self.bite.value() as f64,
            octave: self.octave.value() as f64,
            fuzz: self.fuzz.value() as f64,
            tone: self.tone.value() as f64,
            level_db: self.level.value() as f64,
            blend: self.blend.value() as f64,
            stomp: self.stomp.value(),
        }
    }

    pub fn settings(&self) -> crate::engine::Settings {
        self.controls().settings()
    }
}
