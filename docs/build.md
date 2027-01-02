# Build and test

How to build the three player tools from source and run the checks. For ready-made binaries, use a
[release archive](https://github.com/raulcorreia7/bof3-player/releases) instead.

## Requirements

| Need                                      | Version                       | Get it                                                                                                                                                                                     |
| ----------------------------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Rust (`rustup`, `cargo`)                  | 1.100 or later                | [rustup.rs](https://rustup.rs); `rust-toolchain.toml` selects stable, and `rustup update stable` updates it                                                                                |
| Git, GNU make, a C compiler, `pkg-config` | any recent                    | your distribution's packages (Ogg export compiles a bundled libvorbis)                                                                                                                     |
| `cargo-deny`                              | any                           | `cargo install cargo-deny --locked` (needed for `make check` only)                                                                                                                         |
| System libraries                          | Linux only                    | listed below                                                                                                                                                                               |
| The disc                                  | US release, serial SLUS-00422 | your own dump: a Redump-verified CUE sheet and its two BIN tracks in one folder, or a folder extracted with `bof3 disc extract` ([bof3-tools](https://github.com/raulcorreia7/bof3-tools)) |

| Distribution   | Packages                                                                                                                                                                                              |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Debian, Ubuntu | `build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev` |
| Arch           | `base-devel alsa-lib fontconfig wayland libxkbcommon libxkbcommon-x11 libxcb vulkan-icd-loader`                                                                                                       |

Live audio output needs ALSA (`libasound2-dev`) for all three tools. `bof3player-gui` also needs
the remaining display libraries and a Vulkan driver at run time; `make build-cli` needs only ALSA
and a C compiler. Run `make doctor` to check for missing host tools.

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

Without GNU make, run the `cargo build` commands listed in `Makefile`.

## Test and check

```sh
make check
```

`make check` runs `cargo fmt --all --check`, `cargo clippy` with warnings denied, `cargo deny check`,
`python3 tools/check-layers.py`, all workspace tests (`--all-features`), and a
`--no-default-features` check on the `no_std` crates (`psx-formats`, `emi`, `psx-audio`, and
`bof3player`). All tests run with synthetic fixtures and need no retail disc. Run `make help` to
list all Makefile targets.
