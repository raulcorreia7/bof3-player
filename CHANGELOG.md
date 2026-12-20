# Changelog

All notable changes to `bof3-player` are recorded here. The project adheres to
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/). All workspace crates share one version and release
together.

## [Unreleased]

## [0.1.6] - 2026-12-20

### Added

- Self-hosted Linux CI and release runners selected by repository variables, with GitHub-hosted
  runners kept for fork pull requests.
- A rolling `nightly` prerelease, draft releases for version tags, Renovate dependency updates and
  git-cliff changelog configuration.
- [CI runner documentation](docs/ci.md).

### Changed

- Updated CLI help and documentation examples to `--media-type`, corrected archive paths and the
  crate layer list, and refreshed the README release badge and project links.

### Notes

- No player, library or audio changes: the binaries and APIs are unchanged from 0.1.5. All
  workspace crates are versioned 0.1.6 in lockstep.
