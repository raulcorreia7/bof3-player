# Changelog

All notable changes to the Music Player are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/2.0.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). All workspace crates share one
version and release together.

## [Unreleased]

### Removed

- Retired the moving `nightly` tag and scheduled nightly release. Versioned releases publish
  from tags with changelog-derived notes and `SHA256SUMS.txt`.

## [0.1.6] - 2026-12-20

### Added

- Self-hosted Linux CI and release runners selected by repository variables, with GitHub-hosted
  runners kept for fork pull requests.
- Draft releases for version tags, Renovate dependency updates and git-cliff changelog
  configuration.
- [CI runner documentation](docs/ci.md).

### Changed

- Updated CLI help and documentation examples to `--media-type`, corrected archive paths and the
  crate layer list, and refreshed the README release badge and project links.

**Note:** No player, library or audio changes: the binaries and APIs are unchanged from 0.1.5.
All workspace crates are versioned 0.1.6 in lockstep.

## [0.1.5] - 2026-12-15

### Changed

- Updated the Cargo dependency group.
