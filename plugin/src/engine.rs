use std::f64::consts::{LN_2, PI};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Voice {
    /// Hard-clipped, with big low and upper-mid humps after the clipper: a
    /// buzzsaw.
    Saw,
    /// Two soft-clipping stages and a scooped tone stack: thick and
    /// sustaining.
    Muff,
}

/// The knobs, which [`Controls::settings`] maps onto the engine's values.
/// The plugin builds them from its params once per block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Controls {
    pub voice: Voice,
    /// 0 to 1: Tight and Push together, so the pedal bites harder into the
    /// amp.
    pub bite: f64,
    /// 0 to 1.
    pub octave: f64,
    /// 0 to 1. Also closes the gate harder, since more fuzz means more hiss.
    pub fuzz: f64,
    /// 0 to 1, dark to bright.
    pub tone: f64,
    pub level_db: f64,
    /// 0 to 1: how much of the effect is heard over the dry signal.
    pub blend: f64,
    /// The footswitch.
    pub stomp: bool,
}

const BITE_LOOSE_HZ: f64 = 60.0;
const BITE_TIGHT_HZ: f64 = 350.0;
const BITE_PUSH_DB: f64 = 12.0;
const GATE_PER_FUZZ: f64 = 0.45;

impl Default for Controls {
    fn default() -> Self {
        Self {
            voice: Voice::Saw,
            bite: 0.5,
            octave: 0.0,
            fuzz: 0.65,
            tone: 0.5,
            level_db: 0.0,
            blend: 1.0,
            stomp: true,
        }
    }
}

impl Controls {
    pub fn settings(&self) -> Settings {
        Settings {
            voice: self.voice,
            tight_hz: lerp(BITE_LOOSE_HZ.ln(), BITE_TIGHT_HZ.ln(), self.bite).exp(),
            push_db: BITE_PUSH_DB * self.bite,
            octave: self.octave,
            fuzz: self.fuzz,
            tone: self.tone,
            gate: GATE_PER_FUZZ * self.fuzz,
            level_db: self.level_db,
            blend: self.blend,
            stomp: self.stomp,
        }
    }
}

/// The engine's raw values, which [`Controls`] maps the knobs onto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub voice: Voice,
    /// The low cut before the clipper.
    pub tight_hz: f64,
    /// The mid boost before the clipper.
    pub push_db: f64,
    /// 0 to 1: how much of the rectified octave-up signal feeds the clipper.
    pub octave: f64,
    /// 0 to 1.
    pub fuzz: f64,
    /// 0 to 1, dark to bright.
    pub tone: f64,
    /// 0 to 1, where 0 never closes.
    pub gate: f64,
    pub level_db: f64,
    /// 0 to 1: how much of the effect is heard over the dry signal.
    pub blend: f64,
    /// The footswitch. Off fades the effect out and passes the input.
    pub stomp: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Controls::default().settings()
    }
}

/// Output at 0 dB Level: hot, so it pushes an amp's input like a boost.
const WET_GAIN: f64 = 0.5;
const PUSH_HZ: f64 = 900.0;
const PUSH_Q: f64 = 0.8;
/// Above this the clippers only make fizz.
const PRE_CLIP_HZ: f64 = 6000.0;
const SAW_LOW_HZ: f64 = 110.0;
const SAW_LOW_DB: f64 = 7.0;
const SAW_HIGH_HZ: f64 = 1600.0;
const SAW_HIGH_DB: f64 = 9.0;
const SAW_TRIM: f64 = 0.45;
const MUFF_INTER_HZ: f64 = 3000.0;
const MUFF_SCOOP_HZ: f64 = 900.0;
const MUFF_SCOOP_DB: f64 = -7.0;
const MUFF_TRIM: f64 = 0.85;
const TONE_DARK_HZ: f64 = 1500.0;
const TONE_BRIGHT_HZ: f64 = 12000.0;
const GATE_FLOOR_DB: f64 = -75.0;
const GATE_RANGE_DB: f64 = 45.0;
const BUTTERWORTH_K: f64 = std::f64::consts::SQRT_2;

struct Smoothed {
    value: f64,
    target: f64,
}

impl Smoothed {
    fn new(value: f64) -> Self {
        Self { value, target: value }
    }

    fn next(&mut self, a: f64) -> f64 {
        self.value += (self.target - self.value) * a;
        if (self.target - self.value).abs() < 1e-12 {
            self.value = self.target;
        }
        self.value
    }

    fn snap(&mut self) {
        self.value = self.target;
    }
}

/// Topology-preserving state-variable filter: low-pass, band-pass and
/// high-pass at once.
#[derive(Clone, Copy, Default)]
struct Svf {
    ic1: f64,
    ic2: f64,
}

impl Svf {
    fn tick(&mut self, x: f64, g: f64, k: f64) -> (f64, f64, f64) {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1, x - k * v1 - v2)
    }

    /// A peaking filter with `gain` (linear) at the centre.
    fn bell(&mut self, x: f64, g: f64, k: f64, gain: f64) -> f64 {
        let (_, bp, _) = self.tick(x, g, k);
        x + (gain - 1.0) * k * bp
    }

    fn flush(&mut self) {
        self.ic1 = flush(self.ic1);
        self.ic2 = flush(self.ic2);
    }
}

/// The plugin's DSP, apart from the host plumbing so tests can run it
/// offline.
pub struct Engine {
    sample_rate: f64,
    settings: Settings,

    param_a: f64,
    stomp_a: f64,
    gate_att: f64,
    gate_rel: f64,
    env_rel: f64,
    octave_hp: f64,
    pre_clip_a: f64,
    muff_inter_a: f64,
    dc_r: f64,
    g_push: f64,
    g_saw_low: f64,
    g_saw_high: f64,
    g_muff_scoop: f64,
    saw_low_gain: f64,
    saw_high_gain: f64,
    muff_scoop_gain: f64,

    tight_log: Smoothed,
    push: Smoothed,
    octave: Smoothed,
    fuzz: Smoothed,
    tone_log: Smoothed,
    gate_db: Smoothed,
    gate_on: Smoothed,
    level: Smoothed,
    muff: Smoothed,
    blend: Smoothed,
    stomp: Smoothed,

    tight: Svf,
    push_eq: Svf,
    saw_low: Svf,
    saw_high: Svf,
    muff_scoop: Svf,
    tone_lp: Svf,
    oct_x1: f64,
    oct_y1: f64,
    pre_clip: f64,
    saw_x1: f64,
    muff1_x1: f64,
    muff_inter: f64,
    muff2_x1: f64,
    env: f64,
    gate_open: f64,
    dc_x1: f64,
    dc_y1: f64,
}

impl Engine {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate as f64;
        let coef = |seconds: f64| 1.0 - (-1.0 / (sr * seconds)).exp();
        let one_pole = |hz: f64| 1.0 - (-2.0 * PI * hz.min(sr * 0.45) / sr).exp();
        let g = |hz: f64| (PI * hz.min(sr * 0.45) / sr).tan();
        let s = Settings::default();
        let mut engine = Self {
            sample_rate: sr,
            settings: s,
            param_a: coef(0.01),
            stomp_a: coef(0.02),
            gate_att: coef(0.0005),
            gate_rel: coef(0.06),
            env_rel: (-1.0 / (sr * 0.03)).exp(),
            octave_hp: (-2.0 * PI * 60.0 / sr).exp(),
            pre_clip_a: one_pole(PRE_CLIP_HZ),
            muff_inter_a: one_pole(MUFF_INTER_HZ),
            dc_r: (-2.0 * PI * 10.0 / sr).exp(),
            g_push: g(PUSH_HZ),
            g_saw_low: g(SAW_LOW_HZ),
            g_saw_high: g(SAW_HIGH_HZ),
            g_muff_scoop: g(MUFF_SCOOP_HZ),
            saw_low_gain: db(SAW_LOW_DB),
            saw_high_gain: db(SAW_HIGH_DB),
            muff_scoop_gain: db(MUFF_SCOOP_DB),
            tight_log: Smoothed::new(0.0),
            push: Smoothed::new(1.0),
            octave: Smoothed::new(0.0),
            fuzz: Smoothed::new(0.0),
            tone_log: Smoothed::new(0.0),
            gate_db: Smoothed::new(GATE_FLOOR_DB),
            gate_on: Smoothed::new(0.0),
            level: Smoothed::new(1.0),
            muff: Smoothed::new(0.0),
            blend: Smoothed::new(1.0),
            stomp: Smoothed::new(1.0),
            tight: Svf::default(),
            push_eq: Svf::default(),
            saw_low: Svf::default(),
            saw_high: Svf::default(),
            muff_scoop: Svf::default(),
            tone_lp: Svf::default(),
            oct_x1: 0.0,
            oct_y1: 0.0,
            pre_clip: 0.0,
            saw_x1: 0.0,
            muff1_x1: 0.0,
            muff_inter: 0.0,
            muff2_x1: 0.0,
            env: 0.0,
            gate_open: 1.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
        };
        engine.set(s);
        engine.reset();
        engine
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate as f32
    }

    /// Clears the signal state and jumps every control to its setting.
    pub fn reset(&mut self) {
        for p in [
            &mut self.tight_log,
            &mut self.push,
            &mut self.octave,
            &mut self.fuzz,
            &mut self.tone_log,
            &mut self.gate_db,
            &mut self.gate_on,
            &mut self.level,
            &mut self.muff,
            &mut self.blend,
            &mut self.stomp,
        ] {
            p.snap();
        }
        for f in [
            &mut self.tight,
            &mut self.push_eq,
            &mut self.saw_low,
            &mut self.saw_high,
            &mut self.muff_scoop,
            &mut self.tone_lp,
        ] {
            *f = Svf::default();
        }
        self.oct_x1 = 0.0;
        self.oct_y1 = 0.0;
        self.pre_clip = 0.0;
        self.saw_x1 = 0.0;
        self.muff1_x1 = 0.0;
        self.muff_inter = 0.0;
        self.muff2_x1 = 0.0;
        self.env = 0.0;
        self.gate_open = 1.0;
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    pub fn set(&mut self, s: Settings) {
        let nyquist = self.sample_rate * 0.45;
        self.tight_log.target = s.tight_hz.clamp(10.0, nyquist).ln();
        self.push.target = db(s.push_db);
        self.octave.target = s.octave;
        self.fuzz.target = s.fuzz;
        self.tone_log.target = lerp(TONE_DARK_HZ.ln(), TONE_BRIGHT_HZ.ln(), s.tone).min(nyquist.ln());
        self.gate_db.target = GATE_FLOOR_DB + GATE_RANGE_DB * s.gate;
        self.gate_on.target = if s.gate > 0.0 { 1.0 } else { 0.0 };
        self.level.target = db(s.level_db);
        self.muff.target = if s.voice == Voice::Muff { 1.0 } else { 0.0 };
        self.blend.target = s.blend;
        self.stomp.target = if s.stomp { 1.0 } else { 0.0 };
        self.settings = s;
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let (out_l, out_r) = self.tick(*l as f64, *r as f64);
            *l = out_l as f32;
            *r = out_r as f32;
        }
    }

    fn tick(&mut self, in_l: f64, in_r: f64) -> (f64, f64) {
        let a = self.param_a;
        let tight_g = (PI * self.tight_log.next(a).exp() / self.sample_rate).tan();
        let push = self.push.next(a);
        let octave = self.octave.next(a);
        let fuzz = self.fuzz.next(a);
        let tone_g = (PI * self.tone_log.next(a).exp() / self.sample_rate).tan();
        let gate_db = self.gate_db.next(a);
        let gate_on = self.gate_on.next(a);
        let level = self.level.next(a);
        let muff = self.muff.next(a);
        let amount = self.stomp.next(self.stomp_a) * self.blend.next(a);

        let mono = (in_l + in_r) * 0.5;
        let (_, _, tightened) = self.tight.tick(mono, tight_g, BUTTERWORTH_K);
        let pushed = self.push_eq.bell(tightened, self.g_push, 1.0 / PUSH_Q, push);

        // Full-wave rectifying folds each cycle in two: an octave up, with
        // the ring-mod splat of an analog octave fuzz.
        let rectified = pushed.abs();
        let oct = self.octave_hp * (self.oct_y1 + rectified - self.oct_x1);
        self.oct_x1 = rectified;
        self.oct_y1 = oct;
        let pre = lerp(pushed, oct * 2.0, octave);

        self.pre_clip += (pre - self.pre_clip) * self.pre_clip_a;
        let x = self.pre_clip * 10f64.powf((6.0 + 48.0 * fuzz) / 20.0);

        let saw = adaa_hard(x, self.saw_x1);
        self.saw_x1 = x;
        let saw = self.saw_low.bell(saw, self.g_saw_low, 1.0, self.saw_low_gain);
        let saw = self.saw_high.bell(saw, self.g_saw_high, 1.0 / 1.2, self.saw_high_gain) * SAW_TRIM;

        let m1_in = x * 0.25;
        let m1 = adaa_tanh(m1_in, self.muff1_x1);
        self.muff1_x1 = m1_in;
        self.muff_inter += (m1 - self.muff_inter) * self.muff_inter_a;
        let m2_in = self.muff_inter * 6.0;
        let m2 = adaa_tanh(m2_in, self.muff2_x1);
        self.muff2_x1 = m2_in;
        let muffed = self.muff_scoop.bell(m2, self.g_muff_scoop, 1.0, self.muff_scoop_gain) * MUFF_TRIM;

        let voiced = lerp(saw, muffed, muff);
        let (toned, _, _) = self.tone_lp.tick(voiced, tone_g, BUTTERWORTH_K);

        // The gate listens to the input, not the fuzz, so hiss and hum
        // after the clipper can't hold it open.
        self.env = tightened.abs().max(self.env * self.env_rel);
        let threshold = db(gate_db);
        let open = if self.env > threshold {
            1.0
        } else if self.env < threshold * 0.5 {
            0.0
        } else {
            self.gate_open.round()
        };
        let gate_coef = if open > self.gate_open { self.gate_att } else { self.gate_rel };
        self.gate_open += (open - self.gate_open) * gate_coef;
        let gated = toned * lerp(1.0, self.gate_open, gate_on);

        let blocked = gated - self.dc_x1 + self.dc_r * self.dc_y1;
        self.dc_x1 = gated;
        self.dc_y1 = blocked;

        let wet = blocked * WET_GAIN * level;
        self.flush();
        (lerp(in_l, wet, amount), lerp(in_r, wet, amount))
    }

    fn flush(&mut self) {
        for f in [
            &mut self.tight,
            &mut self.push_eq,
            &mut self.saw_low,
            &mut self.saw_high,
            &mut self.muff_scoop,
            &mut self.tone_lp,
        ] {
            f.flush();
        }
        for v in [
            &mut self.oct_x1,
            &mut self.oct_y1,
            &mut self.pre_clip,
            &mut self.saw_x1,
            &mut self.muff1_x1,
            &mut self.muff_inter,
            &mut self.muff2_x1,
            &mut self.env,
            &mut self.gate_open,
            &mut self.dc_x1,
            &mut self.dc_y1,
        ] {
            *v = flush(*v);
        }
    }
}

fn db(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Zeroes values too small to hear, so anything decaying toward zero never
/// reaches subnormals, which are slow on x86 and which hosts reject in
/// output.
fn flush(x: f64) -> f64 {
    if x.abs() < 1e-30 {
        0.0
    } else {
        x
    }
}

fn ln_cosh(x: f64) -> f64 {
    let a = x.abs();
    a + (-2.0 * a).exp().ln_1p() - LN_2
}

/// First-order antiderivative antialiasing of tanh, so the fuzz doesn't fold
/// its harmonics back down.
fn adaa_tanh(x: f64, x1: f64) -> f64 {
    let d = x - x1;
    if d.abs() < 1e-5 {
        ((x + x1) * 0.5).tanh()
    } else {
        (ln_cosh(x) - ln_cosh(x1)) / d
    }
}

fn hard_antiderivative(x: f64) -> f64 {
    if x.abs() <= 1.0 {
        x * x * 0.5
    } else {
        x.abs() - 0.5
    }
}

/// First-order antiderivative antialiasing of a hard clip at ±1.
fn adaa_hard(x: f64, x1: f64) -> f64 {
    let d = x - x1;
    if d.abs() < 1e-5 {
        ((x + x1) * 0.5).clamp(-1.0, 1.0)
    } else {
        (hard_antiderivative(x) - hard_antiderivative(x1)) / d
    }
}
