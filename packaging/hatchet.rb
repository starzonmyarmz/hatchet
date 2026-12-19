cask "hatchet" do
  version "@VERSION@"
  sha256 "@SHA256:hatchet-@VERSION@.zip@"

  url "https://github.com/starzonmyarmz/hatchet/releases/download/v#{version}/hatchet-#{version}.zip"
  name "Hatchet"
  desc "Hardcore fuzz built to hit an amp, from buzzsaw to splat: a VST3 and CLAP plugin"
  homepage "https://github.com/starzonmyarmz/hatchet"

  vst3_plugin "macOS/Hatchet.vst3"
  artifact "macOS/Hatchet.clap", target: "~/Library/Audio/Plug-Ins/CLAP/Hatchet.clap"

  preflight_steps do
    run "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "{{staged_path}}"]
  end
end
