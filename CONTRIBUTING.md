# Contributing

Issues and pull requests are welcome. All contributions follow the
[code of conduct](CODE_OF_CONDUCT.md). Ask questions in
[Discussions](https://github.com/raulcorreia7/bof3-player/discussions).

## Set up

Install the tools in the [requirements](docs/build.md#requirements): Rust 1.100 or later (edition
2024), GNU make, `cargo-deny` and the Linux libraries. Then:

```sh
git clone https://github.com/raulcorreia7/bof3-player.git
cd bof3-player
git switch -c fix/short-name
```

## Checks

Run before every push:

```sh
make check
```

`make check` runs the format check, clippy, the tests, `cargo deny check`, `tools/check-layers.py` and a
`--no-default-features` build of the `no_std` crates.

Install `cargo-deny` once with `cargo install cargo-deny --locked`. CI also checks the minimum
supported Rust version (`rust-version` in `Cargo.toml`) and runs the checks without default
features. A pull request that changes only docs runs the format checks only.

## Test data

Tests build their inputs from constants, generated fixtures (the `fixtures` feature of
`psx-formats`) or files written to a temporary folder. A test that writes files for you to inspect
puts them in `target/tmp/<test>`.

Do not add game data, extracted assets, game text, build output (`target/`, `bin/`) or paths outside the repository. The only titles
are in `data/bof3-names.json`, each with a published source; library callers can also provide names
through a `Naming` implementation.

## Submit a change

1. Branch from `main` and keep each change focused.
2. Commit as `type(scope): subject`, imperative and lowercase, for example
   `fix(spu): clamp the reverb sum` or `docs(player): add a render example`.
3. Run `make check`, then push and open a pull request that describes the behavior and the checks.

Keep docs, comments and commit messages direct, in present tense, explaining what and why.

## Release cadence

Accumulate user-visible changes and cut substantial releases when a meaningful batch is ready.
Avoid one-change minor or patch releases unless urgent (security, data loss, or a critical
regression). Keep versions and changelogs coherent per repository.

## License

Contributions are under the repository's [MITNC-1.0 license](LICENSE). Do not submit code you
did not write or cannot license.

## Worktrees, branches, and engineering rules

- Work in your own topic branch and Git worktree (`git worktree add ../bof3-player-<topic> -b <topic>`),
  not in a shared checkout of `main` or `enhanced`.
- Retail game fixes belong in `bof3-decomp` `main` via pull request first, then sync through
  `enhanced` into the ports. Mods target Enhanced; pack sources are in `bof3-modpacks` and
  releases in `bof3-mods`.
- Keep boundaries explicit, interfaces shallow, modules small and cohesive, and subsystems
  composable and replaceable at named seams. Use explicit state machines/data tables, validate
  extension points, use simple domain-facing names without unnecessary `Bof3`/`BOF3_` prefixes,
  and test observable behavior with small deterministic tests.
