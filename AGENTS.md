# Agent guide

`bof3-player` plays *Breath of Fire III* (PlayStation) audio from the user's own disc image. It is
a Cargo workspace with three binaries in `app/` (`bof3player`, `bof3player-tui`,
`bof3player-gui`), the `bof3player` library in `core/`, the `emi` container reader, and four
game-agnostic PlayStation crates (`psx-audio`, `psx-cd`, `psx-formats`, `psx-machine`) shared with
`bof3-tools`. Read [README.md](README.md) and [CONTRIBUTING.md](CONTRIBUTING.md) first.

## Build and check gates

- Iterate fast with `blaze check`, `blaze test`, and `blaze build`.
- `make build` links `bin/bof3player`, `bin/bof3player-tui`, and `bin/bof3player-gui`
  (`make build-cli` and `make build-gui` build subsets); run those binaries rather than `cargo run`.
- Before finishing, run `make check` (`cargo fmt --all --check`, `cargo clippy` with `-D warnings`,
  `cargo deny check`, `python3 tools/check-layers.py`, workspace tests with `--all-features`, and
  `--no-default-features` on `no_std` crates `psx-formats`, `emi`, `psx-audio`, `bof3player`) plus
  `cargo build --release` and `cargo test --release`.
- Pull requests run CI only when labeled `ci` or `full-ci`.

## Rules

- Work in a dedicated topic branch and worktree under `../bof3-player-<topic>` (never under `/tmp`,
  which is RAM-backed `tmpfs` on Linux); run `git config --local core.fsmonitor false` in each
  worktree and never edit a shared `main` checkout directly.
- Commit no game data, disc images, extracted assets, or game text. Tests use synthetic fixtures or
  `target/tmp/<test>`. Only `data/bof3-names.json` carries sourced track names.
- Keep `psx-*` crates game-agnostic (`python3 tools/check-layers.py` enforces layer boundaries) and
  follow the clean-room rule in [docs/PROVENANCE.md](docs/PROVENANCE.md): implement hardware
  behavior from `psx-spx` and independent tests, never emulator source.
- UI or rendering changes in `bof3player-gui` require matched proofs in `bof3-previews`: compact
  `>= 1280x720` `+faststart` H.264/AAC MP4 (`<= 3.5 MB`) with original engine `--audio-out` audio
  only (never synthetic audio; `-an` only when genuinely silent) plus lossless WebP stills and 2x
  crops, zero redundant GIFs, and never `bof3-status`.
- Apply Boy Scout cleanup: delete dead or redundant files, tests, and scripts; avoid standalone
  wrapper scripts when existing `Makefile` or Cargo targets suffice.
- Retail game fixes go to `bof3-decomp` `main` via pull request first, then sync through `enhanced`
  into Enhanced and Classic. Mods target Enhanced; pack sources live in `bof3-modpacks` and
  releases in `bof3-mods`.
- Keep docs, comments, commits, and PRs in present tense with sentence-case headings and one fact
  per home. Use zero em dashes, zero en dashes, zero spaced double-hyphens, and zero AI co-author
  trailers. Never amend, force-push, or rewrite history.

## Previewing changes and PR previews

Player UI, overlay, screenshot, or other visual changes use the shared
[bof3-previews](https://github.com/raulcorreia7/bof3-previews) workbench. Add media under
`public/previews/` and describe the track in `public/previews/site.json` and
`public/previews/catalog.json` (`schema: 1`, `share.summary`, `share.og`, and declarative `repro`
steps). Preview changes stay pure data with zero code edits to the workbench. Link the live
preview track and reproduction steps in the pull request, and keep tests synthetic with no retail
game data, local paths, or private repository or runner names.
