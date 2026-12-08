# bof3-player

[![CI](https://github.com/raulcorreia7/bof3-player/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raulcorreia7/bof3-player/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

`bof3-player` plays and exports the music, sound effects, XA streams, and CD audio of *Breath of
Fire III* (US, PlayStation) directly from your own disc image or extracted folder. It renders sound
banks and sequences through a model of the PlayStation SPU sound chip (24 ADPCM voices, ADSR
envelopes, Gaussian interpolation, and hardware reverb at 44.1 kHz).

**No game data is included.** Dump your own US disc (a Redump-verified CUE sheet and its two BIN
tracks), or use a folder extracted from it. This is a fan project, not affiliated with or endorsed
by Capcom. *Breath of Fire* is Capcom's trademark.

## Three ways to listen

- `bof3player`: command-line tool to check your setup, list and search tracks, play audio, and
  render tracks to WAV, FLAC, or Ogg Vorbis.
- `bof3player-tui`: keyboard-driven terminal browser with ranked search, playback, and export.
- `bof3player-gui`: desktop window with a track tree, search, seek, loop controls, level meters, a
  spectrum analyzer, and audio export.

## How it fits in the Breath of Fire III ecosystem

```mermaid
flowchart LR
  disc["Your US PS1 disc (CUE + BIN or extracted folder)"] --> player["bof3-player (CLI, TUI, GUI)"]
  names["data/bof3-names.json (track titles)"] --> player
  player --> speakers["Live playback (ALSA / OS audio)"]
  player --> audio["Exported audio (WAV, FLAC, Ogg Vorbis)"]
  player -. "shared PSX & EMI crates" .-> tools["bof3-tools (disc & asset tools)"]
```

Alongside the three player apps, this repository holds reusable PlayStation crates (`psx-audio`,
`psx-cd`, `psx-formats`, `psx-machine`, and `emi`) with Rust and C APIs. [bof3-tools](https://github.com/raulcorreia7/bof3-tools)
depends on these crates for disc reading, audio decoding, and emulation.

## Requirements

| Need | Version | Get it |
| --- | --- | --- |
| Rust (`rustup`, `cargo`) | 1.100 or later | [rustup.rs](https://rustup.rs); `rust-toolchain.toml` selects stable, and `rustup update stable` updates it |
| Git, GNU make, a C compiler, `pkg-config` | any recent | your distribution's packages (Ogg export compiles a bundled libvorbis) |
| `cargo-deny` | any | `cargo install cargo-deny --locked` (needed for `make check` only) |
| System libraries | Linux only | listed below |
| The disc | US release, serial SLUS-00422 | your own dump: a Redump-verified CUE sheet and its two BIN tracks in one folder, or a folder extracted with `bof3 disc extract` ([bof3-tools](https://github.com/raulcorreia7/bof3-tools)) |

| Distribution | Packages |
| --- | --- |
| Debian, Ubuntu | `build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev` |
| Arch | `base-devel alsa-lib fontconfig wayland libxkbcommon libxkbcommon-x11 libxcb vulkan-icd-loader` |

Live audio output needs ALSA (`libasound2-dev`) for all three tools. `bof3player-gui` also needs
the remaining display libraries and a Vulkan driver at run time; `make build-cli` needs only ALSA
and a C compiler.

Prebuilt Linux release archives are on [Releases](https://github.com/raulcorreia7/bof3-player/releases):
`bof3player-linux-x86_64.tar.gz` and `bof3player-linux-aarch64.tar.gz`. Each archive contains all
three tools and `data/bof3-names.json`, paired with a `.sha256` file to verify with `sha256sum -c`.

Keep your disc dump outside Git.

## Build

```sh
git clone https://github.com/raulcorreia7/bof3-player.git
cd bof3-player
make build
```

`make build` builds all three tools in release mode and links them into `bin/`. To build a subset:

- `make build-cli` builds `bof3player` and `bof3player-tui`.
- `make build-gui` builds `bof3player-gui`.

Without GNU make, run the `cargo build` commands listed in `Makefile`. Run `make doctor` to check
for missing host tools.

## Quick start

Run these commands from the repository root. Replace `Breath of Fire III (USA).cue` with the path
to your CUE sheet (with its BIN tracks in the same folder):

```sh
bin/bof3player -i "Breath of Fire III (USA).cue" doctor
bin/bof3player -i "Breath of Fire III (USA).cue" list --type music
bin/bof3player -i "Breath of Fire III (USA).cue" render --format flac -o song.flac "music:BGMOPN#0"
bin/bof3player-tui -i "Breath of Fire III (USA).cue"
bin/bof3player-gui -i "Breath of Fire III (USA).cue"
```

`-i` accepts a `.cue` sheet, a raw `.bin` or `.iso`, or a folder extracted with `bof3 disc extract`
([bof3-tools](https://github.com/raulcorreia7/bof3-tools)). If you launch `bof3player-tui` or
`bof3player-gui` without `-i`, it opens a file chooser so you can browse to your disc or folder.

## Test and check

```sh
make check
```

`make check` runs `cargo fmt --all --check`, `cargo clippy` with warnings denied, `cargo deny check`,
`python3 tools/check-layers.py`, all workspace tests (`--all-features`), and a
`--no-default-features` check on the `no_std` crates (`psx-formats`, `emi`, `psx-audio`, and
`bof3player`). All tests run with synthetic fixtures and need no retail disc. Run `make help` to
list all Makefile targets.

## Documentation and related projects

- [docs/player.md](docs/player.md): commands, switches, keyboard shortcuts, and `bof3-names.json`.
- [docs/crates.md](docs/crates.md): PlayStation and EMI library crates.
- [docs/rust-api.md](docs/rust-api.md) and [docs/c-api.md](docs/c-api.md): embedding the player in
  Rust or C.
- [docs/spu-model.md](docs/spu-model.md) and [docs/PROVENANCE.md](docs/PROVENANCE.md): SPU audio
  model and hardware references.
- [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md): contribution checks and
  security reporting.
- Related: [bof3-tools](https://github.com/raulcorreia7/bof3-tools) extracts discs and assets, and
  the [bof3 workspace](https://github.com/raulcorreia7/bof3) ties all projects together.

## License

MIT. See [LICENSE](LICENSE). The SPU model's hardware references are listed in
[docs/PROVENANCE.md](docs/PROVENANCE.md).
