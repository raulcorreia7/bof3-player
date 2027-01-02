# bof3-player

[![Release](https://github.com/raulcorreia7/bof3-player/actions/workflows/release.yml/badge.svg)](https://github.com/raulcorreia7/bof3-player/actions/workflows/release.yml)
[![License: MITNC-1.0](https://img.shields.io/badge/license-MITNC--1.0-blue.svg)](LICENSE)

**BOF3 projects:** [Decompilation](https://github.com/raulcorreia7/bof3-decomp) · [Classic](https://github.com/raulcorreia7/bof3-classic) · [Enhanced](https://github.com/raulcorreia7/bof3-enhanced) · [Downloads](https://github.com/raulcorreia7/bof3-downloads) · [Tools](https://github.com/raulcorreia7/bof3-tools) · [Player](https://github.com/raulcorreia7/bof3-player) · [Mod packs](https://github.com/raulcorreia7/bof3-modpacks) · [Mod releases](https://github.com/raulcorreia7/bof3-mods) · [Previews](https://raulcorreia7.github.io/bof3-previews/) · [Wiki](https://github.com/raulcorreia7/bof3-wiki) · [Status](https://github.com/raulcorreia7/bof3-status)

Listen to the music, sound effects, XA streams and CD audio of *Breath of Fire III* (US,
PlayStation) straight from your own disc, and export any track to WAV, FLAC or Ogg Vorbis. The
sound comes from a model of the PlayStation SPU sound chip.

**No game data is included.** Dump your own US disc (a Redump-verified CUE sheet and its two BIN
tracks), or use a folder extracted from it. This is a fan project, not affiliated with or endorsed
by Capcom. *Breath of Fire* is Capcom's trademark.

## Quick start

1. Download the archive for your system from
   [Releases](https://github.com/raulcorreia7/bof3-player/releases/latest):
   `bof3player-linux-x86_64.tar.gz`, `bof3player-macos-arm64.tar.gz` or
   `bof3player-windows-x86_64.zip`. To verify it, run
   `sha256sum --check --ignore-missing SHA256SUMS.txt` or check the adjacent `.sha256` file.
2. Extract it. Each archive holds all three tools and the track names file.
3. Open the desktop player and pick your disc (use `bin/bof3player*` when building from source
   with `make build`):

   ```sh
   ./bof3player-gui
   ```

Pick the tool you like:

- `bof3player-gui`: a window with a track tree, search, seek, loop, level meters, a spectrum
  analyzer and export.
- `bof3player-tui`: a keyboard-driven terminal browser with search, playback and export.
- `bof3player`: the command line, for scripts and batch export.

```sh
./bof3player -i "Breath of Fire III (USA).cue" doctor
./bof3player -i "Breath of Fire III (USA).cue" list --media-type music
./bof3player -i "Breath of Fire III (USA).cue" render --format flac -o song.flac "music:BGMOPN#0"
```

`-i` takes a `.cue` sheet, a raw `.bin` or `.iso`, or a folder extracted with `bof3 disc extract`
([bof3-tools](https://github.com/raulcorreia7/bof3-tools)). Without `-i`, the TUI and GUI open a
file chooser. In either browser, press `m` to mute, `r` to repeat and `?` for help. Next: [commands, switches and shortcuts](docs/player.md).

## Previews

Live before/after previews for the BOF3 ports, tools, and assets are on the
[BOF3 Previews workbench](https://raulcorreia7.github.io/bof3-previews/). No preview image is
committed in this repository.

## Developers

```sh
git clone https://github.com/raulcorreia7/bof3-player.git
cd bof3-player
make setup   # fetch locked dependencies and install cargo-deny when missing
make build   # links bof3player, bof3player-tui and bof3player-gui into bin/
make check   # format, Clippy, cargo deny, layer check, tests
```

Tests use synthetic fixtures and need no disc. The repository also holds reusable PlayStation
crates (`psx-audio`, `psx-cd`, `psx-formats`, `psx-machine` and `emi`) that
[bof3-tools](https://github.com/raulcorreia7/bof3-tools) builds on. Next:
[build and test](docs/build.md), [crates](docs/crates.md), [Rust API](docs/rust-api.md),
[CONTRIBUTING.md](CONTRIBUTING.md).

## Requirements

Rust 1.100 or later, GNU make, a C compiler and `pkg-config`. Live playback needs ALSA on Linux;
the GUI also needs the display libraries and a Vulkan driver. [Build and test](docs/build.md#requirements)
lists the packages per distribution; `make doctor` shows what is missing.

## Docs

- [Player](docs/player.md): every command, switch and keyboard shortcut, the render formats, and the
  track names file.
- [Build and test](docs/build.md): requirements, build options and checks.
- [CI runners](docs/ci.md): self-hosted runners, fork fallback and release targets.
- [Crates](docs/crates.md): the PlayStation and EMI library crates.
- [Rust API](docs/rust-api.md): how to embed the player in a Rust program.
- [SPU model](docs/spu-model.md): how the sound chip model decodes, interpolates and shapes each voice.
- [Provenance](docs/PROVENANCE.md): the hardware references behind the SPU model.
- [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md): how to send a change and report a
  vulnerability.

Related projects: [bof3-tools](https://github.com/raulcorreia7/bof3-tools) extracts discs and
assets, [bof3-wiki](https://raulcorreia7.github.io/bof3-wiki/) documents the file formats,
[bof3-decomp](https://github.com/raulcorreia7/bof3-decomp) is the matching decompilation,
[bof3-classic](https://github.com/raulcorreia7/bof3-classic) is the classic PC port, and
[bof3-enhanced](https://github.com/raulcorreia7/bof3-enhanced) is the enhanced PC port.

## Provenance

This project and the underlying [bof3-decomp](https://github.com/raulcorreia7/bof3-decomp)
decompilation started over from a clean slate and contain no code from `loopyd`. Earlier work by
`loopyd` prior to that restart was limited in scope, consisting mainly of an EMI extractor
(`emi-ex`) alongside early code that required continuous cleanup and removal rather than being
carried forward.

Separately, [loopyd/bof3-decompilation](https://github.com/loopyd/bof3-decompilation) is an
unauthorized external project published from a snapshot of private `rebof3-simple` work (its
earliest 324 commits from April to July 2026 are authored by `raulcorreia7`) without permission. A
pull request to remove that private infrastructure
([loopyd/bof3-decompilation#2](https://github.com/loopyd/bof3-decompilation/pull/2)) was closed
without being merged. That repository is unaffiliated with this project.

## License

MITNC-1.0. See [LICENSE](LICENSE). The SPU model's hardware references are listed in
[docs/PROVENANCE.md](docs/PROVENANCE.md).
