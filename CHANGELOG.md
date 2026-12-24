# Changelog

All notable changes to the Music Player are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/2.0.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). All workspace crates share one
version and release together.

## [Unreleased]

### Changed

- Updated the `README.md` quick start to the Linux x86-64, macOS Apple Silicon and Windows x86-64
  archives that releases now ship, and removed the links to the private workspace and its remaster
  toolkit from the project header.

## [0.1.7] - 2026-12-23

### Added

- Multi-platform release builds for Linux (`x86_64`), Windows (`x86_64`), and macOS (`arm64`) in
  `.github/workflows/release.yml`, with `SHA256SUMS.txt` verification across all three archives.

### Fixed

- Added `[licenses.private] ignore = true` in `deny.toml` so `cargo-deny` ignores the non-SPDX
  `LicenseRef-MITNC-1.0` identifier on first-party `publish = false` workspace crates while
  continuing to check third-party dependencies.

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
