# Agent guide

bof3-player plays *Breath of Fire III* (PlayStation) audio from the user's own disc image. It is a
Cargo workspace with three binaries in `app/` (`bof3player`, `bof3player-tui`, `bof3player-gui`),
the `bof3player` library in `core/`, the `emi` container reader, and four game-agnostic PlayStation
crates (`psx-audio`, `psx-cd`, `psx-formats`, `psx-machine`) that
[bof3-tools](https://github.com/raulcorreia7/bof3-tools) also depends on. Read
[README.md](README.md) first, then [CONTRIBUTING.md](CONTRIBUTING.md).

## Build and check

Run from this folder. `make build` links `bin/bof3player`, `bin/bof3player-tui`, and
`bin/bof3player-gui` (`make build-cli` and `make build-gui` build subsets); run those binaries, not
`cargo run`. Run the gate before every report; CI runs the same checks:

```sh
make check
```

`make check` verifies `cargo fmt --all --check`, Clippy with warnings denied, `cargo deny check`,
`python3 tools/check-layers.py`, workspace tests (`--all-features`), and a `--no-default-features`
check on the `no_std` crates (`psx-formats`, `emi`, `psx-audio`, `bof3player`). All tests use
synthetic fixtures and require no retail disc.

## Rules

- Commit no game data, disc images, extracted assets, or game text. Tests use constants, generated
  fixtures, or `target/tmp/<test>`. Only `data/bof3-names.json` carries sourced track names.
- Keep `psx-*` crates game-agnostic (`tools/check-layers.py` enforces layer boundaries) and follow
  the clean-room rule in [docs/PROVENANCE.md](docs/PROVENANCE.md): implement hardware behavior from
  `psx-spx` and independent tests, never emulator source.
- Never amend, force-push, or rewrite history.

## Writing

Docs, comments, commit messages, and pull requests use present tense, describe what and why instead
of how, and keep prose direct.

## Workspace and engineering rules

- Work in your own topic branch and worktree; never edit a shared `main` or `enhanced` checkout
  as a workspace.
- Retail game fixes go to `bof3-decomp` `main` as a pull request first, then sync through
  `enhanced` into Enhanced and Classic. Mods target Enhanced; pack sources live in
  `bof3-modpacks` and releases in `bof3-mods`.
- Keep boundaries explicit, interfaces shallow, and modules small and cohesive; make
  subsystems composable and replaceable at named seams. Use explicit state machines/data
  tables for lifecycle, validate extension points, use simple domain names without
  unnecessary `Bof3`/`BOF3_` prefixes, and test observable behavior deterministically.
