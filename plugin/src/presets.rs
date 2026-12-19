use crate::engine::{Settings, Voice};
use serde_json::{json, Value};

pub struct Preset {
    pub name: &'static str,
    pub settings: Settings,
}

const BASE: Settings = Settings {
    voice: Voice::Saw,
    tight_hz: 160.0,
    push_db: 6.0,
    octave: 0.0,
    fuzz: 0.65,
    tone: 0.5,
    gate: 0.3,
    level_db: 0.0,
    blend: 1.0,
    stomp: true,
};

/// The factory presets, in the order the editor steps through them. Names
/// are what the panel shows, so keep them short.
pub const PRESETS: &[Preset] = &[
    Preset { name: "Init", settings: BASE },
    Preset {
        name: "Amp Kicker",
        settings: Settings { fuzz: 0.2, tight_hz: 220.0, push_db: 10.0, tone: 0.6, gate: 0.1, ..BASE },
    },
    Preset {
        name: "Chainsaw",
        settings: Settings { fuzz: 0.85, tight_hz: 200.0, push_db: 8.0, tone: 0.6, gate: 0.4, ..BASE },
    },
    Preset {
        name: "Basement Show",
        settings: Settings { fuzz: 0.5, tight_hz: 120.0, push_db: 4.0, tone: 0.45, gate: 0.2, ..BASE },
    },
    Preset {
        name: "Wall of Muff",
        settings: Settings {
            voice: Voice::Muff,
            fuzz: 0.8,
            tight_hz: 90.0,
            push_db: 3.0,
            tone: 0.4,
            gate: 0.2,
            ..BASE
        },
    },
    Preset {
        name: "Splat",
        settings: Settings {
            voice: Voice::Muff,
            octave: 0.7,
            fuzz: 0.9,
            tight_hz: 140.0,
            tone: 0.55,
            gate: 0.35,
            ..BASE
        },
    },
    Preset {
        name: "Ring Mod Riot",
        settings: Settings { octave: 1.0, fuzz: 0.85, tight_hz: 180.0, gate: 0.4, ..BASE },
    },
];

/// The presets as the page wants them: names and normalized values keyed by
/// parameter ID, from `normalize`.
pub fn describe(normalize: impl Fn(&Settings) -> Vec<(&'static str, f32)>) -> Value {
    PRESETS
        .iter()
        .map(|p| {
            let values: serde_json::Map<String, Value> =
                normalize(&p.settings).into_iter().map(|(id, v)| (id.to_string(), json!(v))).collect();
            json!({ "name": p.name, "values": values })
        })
        .collect()
}
