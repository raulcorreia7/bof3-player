# Agent guide

bof3-player plays *Breath of Fire III* (PlayStation) audio from the user's own disc image. Read [README.md](README.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

- Run `make build` and invoke `bin/bof3player*` (not `cargo run`). Run `make check` before committing.
- Never add game data, extracted assets, or game text. Tests use constants, generated fixtures, or `target/tmp/<test>`.
- Follow the [project standard](https://github.com/raulcorreia7/bof3/blob/main/docs/standard.md) for commits, writing, and comments.
