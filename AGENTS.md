# Agent guide

## Repo scope, ownership, and entry points

- `bof3-player` plays *Breath of Fire III* (PlayStation) audio from the user's own disc
  image. It is a Cargo workspace with binaries in `app/` (`bof3player`, `bof3player-tui`,
  `bof3player-gui`), the `bof3player` library in `core/`, the `emi` reader, and
  game-agnostic `psx-*` crates shared with
  [bof3-tools](https://github.com/raulcorreia7/bof3-tools).
- Read [README.md](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), and
  [docs/PROVENANCE.md](docs/PROVENANCE.md) first. Keep `psx-*` crates game-agnostic and
  clean-room.
- Entry points: `blaze check`, `blaze test`, `blaze build`, `make build` (`make
  build-cli` and `make build-gui` for subsets), `make format-check`, `make test`,
  `make lint`, and `make check`.
- `make build` links `bin/bof3player`, `bin/bof3player-tui`, and `bin/bof3player-gui`;
  run those binaries rather than `cargo run`.
- Pull requests run CI only when labeled `ci` or `full-ci`.

## Engineering and craft rules

- Fix root causes instead of layering workarounds, shims, or compatibility code; leave
  zero debt, slop, or duplication in touched areas.
- Design shallow interfaces over deep implementations. Keep functions cohesive and
  small, target CCN `<= 15`, and never exceed 25.
- Ablate aggressively: delete dead code, redundant scripts or wrappers, duplicate
  checks, and low-value or tautological tests. Keep tests lean, deterministic,
  behavioral, and tied to real gates.
- Prefer Rust standard-library and existing workspace crates, then library-first
  solutions and native tools (`rg`, `fd`, `ast-grep`, `cargo`, `blaze`, `mold`/`lld`).
  Avoid standalone wrapper scripts when `Makefile` or Cargo targets suffice.
- Follow BurntSushi/Oxide Rust idioms: clear ownership, minimal `unsafe`, `clippy`,
  `cargo deny`, and `cargo nextest` where available.
- Prefer explicit CLI flags and subcommands over new environment variables when adding
  configuration.
- Commit no game data, disc images, extracted assets, or game text. Tests use synthetic
  fixtures or `target/tmp/<test>`; only `data/bof3-names.json` carries sourced track
  names.
- Keep hardware behavior grounded in `psx-spx` and independent tests, never emulator
  source. Keep prose present tense with sentence-case headings and one fact per home.

## Previewing changes and PR previews

- Player UI, overlay, screenshot, or other visual changes use the shared
  [bof3-previews](https://github.com/raulcorreia7/bof3-previews) workbench, never
  `bof3-status`.
- Add media under `public/previews/` and declare tracks in `public/previews/site.json`
  and `public/previews/catalog.json` (`schema: 1`, `share.summary`, `share.og`, and
  declarative `repro` steps). Preview changes are pure data with zero code edits to the
  workbench.
- In `bof3-previews`, run `make preview` for the local gallery and
  `make preview-pr PR=<N>` to inspect a pull request bundle. Link the live track and
  reproduction steps in the pull request.
- Preview MP4s are 6-12 second full-arc clips at `>= 1280x720`: Before lead-in, During
  effect and impact, then After with reaction and settle, `<= 8 MB`, `+faststart`
  H.264/AAC with real `--audio-out` audio. Pair them with lossless WebP stills and 2x
  crops and zero redundant GIFs.

## Worktrees, gates, privacy, and commits

- Work in a topic branch and worktree outside `/tmp` (`git worktree add
  ../bof3-player-<topic> -b <topic>`), set `core.fsmonitor=false`, and never edit shared
  `main` or `enhanced` checkouts as a workspace.
- Shift left with the narrowest local gates: iterate with `blaze check`/`blaze test`,
  then run `make check` (`cargo fmt --all --check`, Clippy `-D warnings`,
  `cargo deny --locked check`, `python3 tools/check-layers.py`, workspace tests with
  `--all-features` plus doctests, and `--no-default-features` for `psx-formats`, `emi`,
  `psx-audio`, and `bof3player`), `dprint check`, `ripwire --quality-delta`, and
  `cargo build --release` + `cargo test --release --locked`.
- Group related edits into one consolidated pull request. Use independent visual and adversarial QA.
- Public privacy boundary: never commit or name retail game data, disc images, local
  filesystem paths, home directories, or private repositories and runner names.
- Author commits naturally as the repository owner. Use no AI co-author trailers, no em
  or en dashes, and no spaced double-hyphen separators. Never amend, force-push, or
  rewrite history.
