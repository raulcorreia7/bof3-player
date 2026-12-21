# bof3-player

[![Release](https://github.com/raulcorreia7/bof3-player/actions/workflows/release.yml/badge.svg)](https://github.com/raulcorreia7/bof3-player/actions/workflows/release.yml)
[![License: MITNC-1.0](https://img.shields.io/badge/license-MITNC--1.0-blue.svg)](LICENSE)

**BOF3 projects:** [Workspace](https://github.com/raulcorreia7/bof3) · [Decompilation](https://github.com/raulcorreia7/bof3-decomp) · [Classic](https://github.com/raulcorreia7/bof3-classic) · [Enhanced](https://github.com/raulcorreia7/bof3-enhanced) · [Downloads](https://github.com/raulcorreia7/bof3-downloads)
[Tools](https://github.com/raulcorreia7/bof3-tools) · [Player](https://github.com/raulcorreia7/bof3-player) · [Studio](https://github.com/raulcorreia7/bof3-studio) · [Mod packs](https://github.com/raulcorreia7/bof3-modpacks) · [Mod releases](https://github.com/raulcorreia7/bof3-mods) · [OpenBOF](https://github.com/raulcorreia7/openbof3) · [Wiki](https://github.com/raulcorreia7/bof3-wiki) · [Status](https://github.com/raulcorreia7/bof3-status) · [Remaster toolkit](https://github.com/raulcorreia7/bof3/tree/main/remaster-assets)

Listen to the music, sound effects, XA streams and CD audio of *Breath of Fire III* (US,
PlayStation) straight from your own disc, and export any track to WAV, FLAC or Ogg Vorbis. The
sound comes from a model of the PlayStation SPU sound chip.

**No game data is included.** Dump your own US disc (a Redump-verified CUE sheet and its two BIN
tracks), or use a folder extracted from it. This is a fan project, not affiliated with or endorsed
by Capcom. *Breath of Fire* is Capcom's trademark.

## Gamers

1. Download `bof3player-linux-x86_64.tar.gz` or `bof3player-linux-aarch64.tar.gz` from
   [Releases](https://github.com/raulcorreia7/bof3-player/releases) and verify it with
   `sha256sum --check --ignore-missing SHA256SUMS.txt` or the adjacent `.sha256` file. Each
   archive holds all three tools and the track names file.
2. Open the desktop player and pick your disc (use `bin/bof3player*` when building from source with
   `make build`):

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
file chooser. Next: [commands, switches and shortcuts](docs/player.md).

## Developers

```sh
git clone https://github.com/raulcorreia7/bof3-player.git
cd bof3-player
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

## License

MITNC-1.0. See [LICENSE](LICENSE). The SPU model's hardware references are listed in
[docs/PROVENANCE.md](docs/PROVENANCE.md).
