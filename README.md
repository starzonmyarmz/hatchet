# Hatchet

Hardcore fuzz built to hit an amp, from buzzsaw to splat: a VST3 and CLAP plugin

<img src="docs/hatchet.png" width="400" alt="Hatchet">

A VST3 and CLAP plugin for macOS and Windows.
<!-- Then a sentence or two on what it does to the sound and who it's for. -->

## How it works

<!-- A numbered list of what the engine does to the signal, in plain words. -->

## Controls

| Control | Range | What it does |
|---|---|---|
| Gain | -30 to +30 dB | Output level |
| Stomp | On / Off | The footswitch. Off fades the effect out and passes the input untouched |

Drag a knob up or down (hold Shift for fine moves), scroll, or use the
arrow keys. Double-click a knob to reset it.

## Tips

<!-- A few settings for particular sounds. -->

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
