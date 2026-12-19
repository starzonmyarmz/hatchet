# Design

How Hatchet looks and feels. When this file and your instincts disagree, this file wins. Change it on purpose, in the same commit as the code.

## The look in one line

A cream pedal screen-printed like a hardcore tour shirt: rough black ink, one red, and a big hand-inked hatchet.

## Principles

Every plugin gets its own look, but they share an approach.

- **Skeuomorphic.** The editor is a physical object (Patina an OP-1-style synth, Halfwit a stompbox, Ghosted a vintage radio), with real materials like powder coat, bakelite, walnut, brass and grille cloth, built in CSS gradients and shadows rather than images.
- **One theme.** Pick the object from the plugin's vibe and name, and let it run through everything: the wordmark, the art and the control labels. Names should be playful and capture the vibe.
- **Restrained.** One knob style and colour family per plugin, and few controls. Fold many settings into a handful of knobs with evocative names rather than exposing every one.
- **Colour and art mean something.** If two waves or knobs differ in colour, it's because they differ in function; otherwise make them the same. Art can follow parameters (Ghosted's ghosts fade with Blend, the dial needle follows Distance), but don't fake audio metering.
- **Plain labels.** Words a guitarist understands, not DSP terms or fieldset jargon. Numbers go in a tooltip readout.
- **Type with character.** Embed a display face for the wordmark (Futura-like Jost, pillowy Modak), never a system or "commercial" font, and centre it optically on its badge.
- **Drawn, not vector-perfect.** Vary repeated elements (size, tilt, expression), and give outlines weight that swells on the shadow side, like inked comic art.
- **A footswitch on effects.** Pedals and other effects get an on/off toggle (`stomp`, on by default). Off fades the effect out and passes the dry signal; a lamp or LED shows the state, and the art reacts (Ghosted's dial dims and its ghosts leave).
- **A Blend knob.** Every plugin gets a Blend knob (`blend`, 100% by default) that mixes the effect in with the dry signal, unless the user says otherwise. Call it Blend in every plugin, whatever the object's other knobs are called, and keep it out of presets. A wet/dry knob that already has another name becomes Blend and keeps its ID, so saved projects still load (Ghosted's `haunt`).
- **The version on the panel.** Print it small and quiet as part of the object, like a model number on a pedal's base plate or a serial plate on a radio's back (`v1.2.0`), so anyone can tell which build they're running. Local installs show `X.Y.Z-dev+<sha>`.
- **Physical details behave physically.** Shadows stay put while a knob turns, pressed keys sink, lit things glow.
- **The object casts a shadow.** It sits inside a slightly larger window and casts an outer drop shadow (Ghosted's radio: `0 30px 44px` and `0 6px 10px`, 560px wide in a 600px window). The README screenshot keeps that shadow on transparency, so an object that fills its window edge to edge, with only inset shadows, looks pasted on.

## This plugin

Settled with the user; keep to it.

- **Object:** a cream powder-coated pedal face, 600 × 372 in a 640 × 420 window, with chrome corner screws, black knurled knobs, a chrome footswitch and a red LED. Everything else is printed on it.
- **Palette:** see Tokens. Black ink for everything printed, and red as the only other ink (the hatchet's edge and its splatter). The LED is the only other red.
- **Ink:** hand-inked screen print, like a tour shirt. **No SVG strokes**: every line is a filled shape whose width swells and thins (ticks are tapered wedges, highlights and wood grain are filled slivers). `#rough` bleeds the art's edges, `#rough-fine` the type's, and the `#worn` mask knocks out blotches and scratches. Keep the fine speckle sparse: dense, even speckle (like Rubik Distressed's built-in wear) looks fake.
- **Wordmark font:** Rubik Black (instanced at weight 900 and subset in `ui/fonts`), with each letter of HATCHET jittered in size, tilt and baseline from a seeded wobble. Chosen over Rubik Distressed, Metal Mania, Permanent Marker and New Rocker, and after a rejected stencil-on-rusted-steel direction. Labels, the voice words and the preset tape use it too.
- **Art:** a huge hatchet, tilted 14°, that is both the main feature and the background: it bleeds off the top, right and bottom of the face, and controls may sit over it. HATCHET prints over it, with the letters dilated, roughened unevenly and masked out of the axe, so they read over the black with a messy paper edge. The axe is static: it never fades, moves or changes with any setting or preset, a deliberate exception to "art can follow parameters".
- **Controls:** every control is a physical part and sits square, never at an angle. A simple slide switch between printed SAW and MUFF: a dark recessed slot with a black slider in the knobs' colours. Two detailed chrome mini toggles were tried and rejected as fake-looking: keep this switch simple; BITE, OCTAVE and FUZZ over TONE, LEVEL and BLEND as 56 px black knurled knobs with inked scales; presets in a recessed chrome-bezel window with a paper label, wide enough that every name fits on one line, between two chrome push buttons that sink when pressed; the footswitch and LED bottom right. Printed labels sit square too. Values show in a small black tooltip over the knob.
- **Version placement:** printed small under the wordmark (`V1.2.0`).

## Tokens

Every color, size and space comes from a token. If nothing fits, add a token here before using a new value.

| Token | Value | Used for |
|---|---|---|
| `--board` | `#1b1a19` | the page behind the pedal |
| `--coat`, `--coat-hi`, `--coat-lo` | `#ece3cf`, `#f6efdf`, `#d4c8ad` | the cream powder coat, its light and shade, and the paper showing through the ink |
| `--ink` | `#17130f` | everything printed in black, and the value tooltip |
| `--red` | `#b3161b` | the one red ink |
| `--knob`, `--knob-hi` | `#1d1a18`, `#4a4540` | knob caps and knurls |
| `--chrome-hi`, `--chrome`, `--chrome-lo` | `#fbfbf9`, `#c4c6c8`, `#6d7074` | screws, the voice toggle, the preset bezel and buttons, and the footswitch |
| `--led`, `--led-off` | `#ff3b30`, `#5a1a1f` | the LED |
| `--tape` | `#e9d9a6` | the paper label in the preset window |
| `--display` | Rubik Black | all type |

## Components

## Patterns

## Adding something new

1. Look for an existing component or pattern that already does it.
2. Build it from tokens only.
3. Check Reduce Motion if it moves.
4. Retake the screenshot if it shows in one.
5. Record it above.

## Known drift

Existing debt to clean up, not to copy.
