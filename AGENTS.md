# bof3-player agent guide

Plays audio from the user's own Breath of Fire III (US PlayStation) disc: SPU model, XA streams,
and CD audio. Cargo workspace with binaries in `app/` (`bof3player`, `bof3player-tui`,
`bof3player-gui`), the `bof3player` library in `core/`, the `emi` reader, and game-agnostic
`psx-*` crates shared with `bof3-tools`. Read [README.md](README.md),
[CONTRIBUTING.md](CONTRIBUTING.md), and [docs/PROVENANCE.md](docs/PROVENANCE.md).

## Verification

- `blaze check`, `blaze test`, `blaze build`.
- `make setup`, `make build` (links `bin/bof3player*`; run those, not `cargo run`),
  `make format-check`, `make lint`, `make test`, and `make check`.
- CI runs on PRs labeled `ci` or `full-ci`.
- Hardware behavior follows `psx-spx` and independent tests, never emulator source.

## Boundaries

- Keep `psx-*` crates game-agnostic and clean-room.
- Never commit game data, disc images, extracted assets, or game text. Tests use synthetic
  fixtures or `target/tmp/<test>`; only `data/bof3-names.json` carries sourced track names.
- Visual changes use the `bof3-previews` pure-data workbench (never `bof3-status`). Clips are
  6-12s, `>= 1280x720`, `<= 8 MB`, H.264/AAC with `+faststart` and real `--audio-out` audio.
- Work in a topic branch and worktree outside `/tmp` with `core.fsmonitor=false`; never edit
  shared `main` or `enhanced`. No AI co-author trailers, em/en dashes, or spaced `--` in prose.
- Never publish local paths, home directories, private repositories, or runner names.

## Style

- Write plain, concise text in docs, comments, and PRs. Skip filler and unnecessary jargon; use exact domain terms when they add precision.
