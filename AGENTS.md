# Agent guide

bof3-player plays the music and sound of *Breath of Fire III* (PlayStation) from the user's own disc image.
It is a Cargo workspace (`app`, `capi`, `core`, `emi`, `psx-audio`, `psx-capi`, `psx-cd`, `psx-formats`, `psx-machine`) with three tools (`bof3player`, `bof3player-tui`, `bof3player-gui`), two C interfaces (`capi`, `psx-capi`) and a Rust library. Read [README.md](README.md) first, then [CONTRIBUTING.md](CONTRIBUTING.md),
then the doc for the area you change.

## Build and test

Rust 1.88 or later, edition 2024. Run from this folder. `make build` links `bin/bof3player`,
`bin/bof3player-tui` and `bin/bof3player-gui`; run those, not `cargo run`. `make help` lists the targets.

```sh
make build
cargo test --workspace --all-features
```

## Gate

Run before every report; CI runs the same checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
cargo check -p psx-formats -p emi -p psx-audio -p bof3player --no-default-features
cargo deny check
python3 scripts/check-layers.py
```

## Rules

- The repository holds no game data, extracted assets or game text. The only titles are in
  `data/bof3-names.json`, each with a source. Tests use constants, generated fixtures or a
  temporary folder (`target/tmp/<test>`).
- Change only what the task names; report anything else it needs.
- Never amend, force-push or rewrite history. CI rejects a pull request title or body that breaks the [template](.github/PULL_REQUEST_TEMPLATE.md) or names a tool.

## Writing

Docs, comments, commit messages and pull requests follow the [project standard](https://github.com/raulcorreia7/bof3/blob/main/docs/standard.md#writing): present tense, what and why instead of how, in the game developer's own terms, and Orwell's six rules.
Comments say what, never how: one line, only where a name cannot say it ([standard](https://github.com/raulcorreia7/bof3/blob/main/docs/standard.md#comments)).
