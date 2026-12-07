# bof3-player

[![CI](https://github.com/raulcorreia7/bof3-player/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/raulcorreia7/bof3-player/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A player for the music and sound of *Breath of Fire III* (PlayStation). It reads the game's sound
banks, sequences, XA streams and CD audio from your own disc image and renders them through a model
of the PlayStation sound chip (the SPU).

**No game data is included.** Dump your own US disc (Redump-verified CUE sheet and BIN tracks), or
use a folder extracted from it. This is a fan project, not affiliated with or endorsed by Capcom.
*Breath of Fire* is Capcom's trademark.

## Requirements

| Need | Version | Get it |
| --- | --- | --- |
| Rust (`rustup`, `cargo`) | 1.100 or later | [rustup.rs](https://rustup.rs); `rust-toolchain.toml` selects stable, and `rustup update stable` updates it |
| Git, GNU make, a C compiler, `pkg-config` | any recent | the distribution's packages (Ogg export builds a bundled libvorbis) |
| `cargo-deny` | any | `cargo install cargo-deny --locked` (the check gate only) |
| System libraries | Linux only | below |
| The disc | US release, serial SLUS-00422 | your own dump: a Redump-verified CUE sheet and its two BIN tracks in one folder, or a folder extracted with `bof3 disc extract` ([bof3-tools](https://github.com/raulcorreia7/bof3-tools)) |

| Distribution | Packages |
| --- | --- |
| Debian, Ubuntu | `build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev` |
| Arch | `base-devel alsa-lib fontconfig wayland libxkbcommon libxkbcommon-x11 libxcb vulkan-icd-loader` |

Audio output needs ALSA (`libasound2-dev`) for all three tools. `bof3player-gui` also needs the other
libraries and a Vulkan driver at run time; `make build-cli` needs only ALSA and the compiler.

Linux release archives are on [Releases](https://github.com/raulcorreia7/bof3-player/releases):
`bof3player-linux-x86_64.tar.gz` and `bof3player-linux-aarch64.tar.gz`. Each holds all three tools and
`data/bof3-names.json`, with a `.sha256` file to check with `sha256sum -c`.

Keep the disc dump outside Git.

## Build

```sh
git clone https://github.com/raulcorreia7/bof3-player.git
cd bof3-player
make build
```

`make build` builds all three tools in release mode and links them into `bin/`. `make build-cli` builds
`bof3player` and `bof3player-tui`; `make build-gui` builds `bof3player-gui`. Without make, run the
cargo lines in `Makefile`.

## Run

Run from the repository root. `Breath of Fire III (USA).cue` stands for your CUE sheet; its BIN tracks sit
next to it.

```sh
bin/bof3player -i "Breath of Fire III (USA).cue" doctor
bin/bof3player -i "Breath of Fire III (USA).cue" list --type music
bin/bof3player -i "Breath of Fire III (USA).cue" render --format flac -o song.flac "music:BGMOPN#0"
bin/bof3player-tui -i "Breath of Fire III (USA).cue"
bin/bof3player-gui -i "Breath of Fire III (USA).cue"
```

`bof3player` is the command line, `bof3player-tui` the terminal browser and `bof3player-gui` the
window. `-i` takes a `.cue` sheet, a raw `.bin` or `.iso`, or a folder extracted with `bof3 disc extract`
([bof3-tools](https://github.com/raulcorreia7/bof3-tools)). Commands, switches and game-data lookup:
[docs/player.md](docs/player.md).

More: [docs/](docs/), [CONTRIBUTING.md](CONTRIBUTING.md),
[SECURITY.md](SECURITY.md) and the [bof3 workspace](https://github.com/raulcorreia7/bof3).

## License

MIT. See [LICENSE](LICENSE). The SPU model's sources are in [docs/PROVENANCE.md](docs/PROVENANCE.md).
