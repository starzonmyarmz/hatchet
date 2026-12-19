# Hatchet

Hardcore fuzz built to hit an amp, from buzzsaw to splat: a VST3 and CLAP plugin

<img src="docs/hatchet.png" width="633" alt="Hatchet, a cream pedal screen-printed in rough black ink: a jittery HATCHET wordmark cut into a huge inked hatchet with a red edge that runs off the top, right and bottom, a chrome toggle between SAW and MUFF, a preset window between two chrome buttons, Bite, Octave, Fuzz, Tone, Level and Blend knobs, a red LED and a chrome footswitch">

A VST3 and CLAP plugin for macOS and Windows: a fuzz to put in front of
an amp sim, cranked like a JCM800, for the tight, nasty hardcore tones of
Kurt Ballou (Converge) and Josh Scogin ('68, The Chariot). Saw is a
buzzsaw, Muff is a wall, and Octave splatters either one.

## How it works

1. Cuts the lows and pushes the mids, so the fuzz and the amp after it
   stay tight instead of flubbing out. Ballou starves the low end going
   into his drive pedals; this does the same.
2. Optionally folds each wave in half for an octave up, the splatty,
   ring-mod sound of an octave pedal into a Big Muff.
3. Clips hard: Saw hard-clips and adds big humps at 110 Hz and 1.6 kHz
   for the buzzsaw; Muff runs two softer stages with a scooped middle.
4. Rolls off the top, gates the hiss between notes (listening to your
   guitar, not the fuzz), and comes out hot enough to push the amp.

## Controls

| Control | Range | What it does |
|---|---|---|
| Saw / Muff | | The voice: a hard-clipped buzzsaw or a thick, sustaining fuzz |
| Bite | 0 to 100% | Cuts the lows (60 to 350 Hz) and pushes the mids (0 to 12 dB at 900 Hz) before the fuzz |
| Octave | 0 to 100% | Blends in an octave up before the fuzz |
| Fuzz | 0 to 100% | How hard it clips. It also gates harder as you turn it up; at 0 it's a clean boost with no gate |
| Tone | 0 to 100% | Dark to bright |
| Level | -24 to +12 dB | Output level. At 0 dB it already sits a few dB over your guitar, to push the amp |
| Blend | 0 to 100% | Mixes in your dry guitar |
| Stomp | On / Off | The footswitch. Off fades the effect out and passes the input untouched |

Drag a knob up or down (hold Shift for fine moves), scroll, or use the
arrow keys. Double-click a knob to reset it.

## Tips

- Put it in front of a cranked amp sim with the amp's own gain down a
  bit: Hatchet supplies the dirt and the tightness.
- **Amp Kicker** is a clean, mid-pushed boost for an amp that's already
  dirty.
- **Chainsaw** and **Mosh Call** are the tight, buzzing Saw sounds;
  **Wall of Muff** and **Sludge** are the thick ones.
- **Splat** and **Ring Mod Riot** use Octave: play above the 7th fret
  for the clearest octave.
- Presets never change Blend or the footswitch.

## Installing

On macOS, with [Homebrew](https://brew.sh):

```sh
brew install --cask starzonmyarmz/tap/hatchet
```

The cask installs the VST3 and CLAP plugins and clears the quarantine
flag, so macOS lets your DAW load them. If you installed Hatchet from
the zip before, delete `Hatchet.vst3` and `Hatchet.clap` from
`~/Library/Audio/Plug-Ins` first: Homebrew won't install over them.

To install all of my plugins at once, trust the tap first, so Homebrew
can load each plugin's cask:

```sh
brew trust --tap starzonmyarmz/tap
brew install --cask starzonmyarmz/tap/audio-plugins
```

On Windows, or without Homebrew, download the zip from
[Releases](https://github.com/starzonmyarmz/hatchet/releases/latest)
and follow `INSTALL.txt` inside it. The plugin isn't signed or
notarized, so macOS may need `xattr -dr com.apple.quarantine` on it
first; `INSTALL.txt` has the exact command.

## Built with

- [nice-plug](https://codeberg.org/RustAudio/nice-plug), pinned to
  [a fork](https://github.com/starzonmyarmz/nice-plug/tree/patina) that
  adds `ActivateContext::gui_context()`.
- Started from
  [project-kit](https://github.com/starzonmyarmz/project-kit).
