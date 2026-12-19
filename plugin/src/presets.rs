use crate::engine::{Controls, Voice};
use serde_json::{json, Value};

pub struct Preset {
    pub name: &'static str,
    pub controls: Controls,
}

const BASE: Controls = Controls {
    voice: Voice::Saw,
    bite: 0.5,
    octave: 0.0,
    fuzz: 0.65,
    tone: 0.5,
    level_db: 0.0,
    blend: 1.0,
    stomp: true,
};

const MUFF: Controls = Controls { voice: Voice::Muff, ..BASE };

/// The factory presets, in the order the editor steps through them. Names
/// are what the panel shows, so keep them short.
pub const PRESETS: &[Preset] = &[
    Preset { name: "Init", controls: BASE },
    Preset { name: "Amp Kicker", controls: Controls { bite: 0.8, fuzz: 0.2, tone: 0.6, level_db: 10.5, ..BASE } },
    Preset { name: "Basement Show", controls: Controls { bite: 0.4, fuzz: 0.5, tone: 0.45, ..BASE } },
    Preset { name: "Chainsaw", controls: Controls { bite: 0.7, fuzz: 0.85, tone: 0.6, ..BASE } },
    Preset { name: "Mosh Call", controls: Controls { bite: 1.0, fuzz: 0.7, ..BASE } },
    Preset { name: "Rusty Blade", controls: Controls { bite: 0.9, fuzz: 0.35, tone: 0.3, level_db: 5.0, ..BASE } },
    Preset { name: "Ring Mod Riot", controls: Controls { octave: 1.0, bite: 0.6, fuzz: 0.85, ..BASE } },
    Preset { name: "Wall of Muff", controls: Controls { bite: 0.2, fuzz: 0.8, tone: 0.4, ..MUFF } },
    Preset { name: "Splat", controls: Controls { octave: 0.7, bite: 0.45, fuzz: 0.9, tone: 0.55, ..MUFF } },
    Preset { name: "Feedback Hymn", controls: Controls { bite: 0.3, fuzz: 1.0, tone: 0.65, ..MUFF } },
    Preset { name: "Sludge", controls: Controls { bite: 0.0, fuzz: 0.75, tone: 0.3, ..MUFF } },
];

/// The presets as the page wants them: names and normalized values keyed by
/// parameter ID, from `normalize`.
pub fn describe(normalize: impl Fn(&Controls) -> Vec<(&'static str, f32)>) -> Value {
    PRESETS
        .iter()
        .map(|p| {
            let values: serde_json::Map<String, Value> =
                normalize(&p.controls).into_iter().map(|(id, v)| (id.to_string(), json!(v))).collect();
            json!({ "name": p.name, "values": values })
        })
        .collect()
}
