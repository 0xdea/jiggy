# Changelog for jiggy

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Publish pre-built binaries for Linux, macOS, and Windows with each release.

### Changed

- Update copyright notice.
- Update dependencies.

### Fixed

- Report a missing X display on Linux as an error instead of crashing.

## [2.0.1] - 2026-11-30

### Added

- Enable semver-checks in CI.

### Changed

- Enable Cargo lints and fail CI on their warnings.
- Allow `unwrap`, `expect`, `panic!`, and indexing in tests via `clippy.toml`.
- Add a docs.rs documentation link to `Cargo.toml` and a doc badge to the README.
- Update dependencies.

## [2.0.0] - 2026-11-15

### Changed

- **Breaking:** Return `Result<!, _>` from `run`, since it only returns on error.
- Require Rust 1.100 or later.
- Update dependencies.

### Fixed

- Fall back to uncached builds in CI when sccache fails to start.

## [1.0.9] - 2026-10-09

### Added

- Add unit tests for the mouse position check.

### Changed

- Use `CARGO_BIN_NAME` instead of `CARGO_PKG_NAME` for the program name.
- Use the `--locked` flag for all suitable `cargo` commands.
- Improve code style.
- Update dependencies.

## [1.0.8] - 2026-08-13

Current stable release. Not planning any major changes.

### Changed

- Enable all clippy restriction lints and fix any resulting issues.
- Improve comments.
- Improve CI.
- Update dependencies.

## [1.0.7] - 2026-06-14

### Changed

- Use workspace lints and add some lints in the `clippy::restriction` category.
- Improve comments.
- Update dependencies.
- Fix some zizmor lints and update CI accordingly.
- Update `mozilla-actions/sccache-action` in CI.

## [1.0.6] - 2026-04-26

### Changed

- Improve documentation.
- Update dependencies.

### Fixed

- Fix CHANGELOG link in README.

### Security

- Pin action references to hashes and disable credential persistence in GitHub workflows.

## [1.0.5] - 2026-03-24

### Changed

- Improve documentation.
- Update dependencies.
- Small stylistic changes.

## [1.0.4] - 2026-03-02

### Added

- Enable some lints in the `clippy::restriction` category.

### Changed

- Optimize release profile options.
- Improve output.
- Improve doc comments.
- Update dependencies.

## [1.0.3] - 2026-02-03

### Added

- Introduce the `AUTHORS` constant.

### Changed

- Improve argument parsing.
- Update OS compatibility information.
- Update dependencies.

### Removed

- Remove the `Void` workaround that was there to emulate the never type `!`.

## [1.0.2] - 2026-01-24

### Changed

- Improve command line parsing, error handling, and usage messages.
- Improve code style.
- Improve tests and documentation.
- Update copyright notice.
- Update dependencies.

## [1.0.1] - 2025-12-06

### Changed

- Improve tests.
- Include `README.md` as the crate documentation to avoid writing it twice.
- Update dependencies.

## [1.0.0] - 2025-08-11

### Changed

- Mark as the first stable release.
- Update dependencies.

## [0.1.9] - 2025-06-13

### Changed

- Disable debug info to improve compile time.
- Update dependencies.

## [0.1.8] - 2025-05-23

### Added

- Add contents read permission to build CI.

### Changed

- Improve documentation.
- Update dependencies.

### Fixed

- Update `sccache-action` version.

## [0.1.7] - 2025-03-29

### Changed

- Improve documentation.
- Update dependencies.

## [0.1.6] - 2025-03-20

### Changed

- Improve documentation.
- Update dependencies.

## [0.1.5] - 2025-03-10

### Changed

- Update dependencies.
- Add an error section in public function documentation.
- Avoid generating documentation for private items.
- Improve CI effectiveness and performance.

## [0.1.4] - 2025-03-07

### Changed

- Update dependencies.
- Add `missing_docs` lint and improve documentation.

## [0.1.3] - 2025-02-26

### Changed

- Bump Rust edition to 2024 and update dependencies and CI.
- Improve documentation.
- Improve CI speed by removing redundant tasks.

## [0.1.2] - 2025-02-06

### Fixed

- Get rid of annoying side effects by scrolling the mouse wheel with a zero delta, which is apparently enough to
  keep the computer awake.

## [0.1.1] - 2025-02-04

### Changed

- Improve the welcome and goodbye messages.

## [0.1.0] - 2025-02-03

First release to be published to [crates.io](https://crates.io/).

[unreleased]: https://github.com/0xdea/jiggy/compare/v2.0.1...HEAD
[2.0.1]: https://github.com/0xdea/jiggy/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/0xdea/jiggy/compare/v1.0.9...v2.0.0
[1.0.9]: https://github.com/0xdea/jiggy/compare/v1.0.8...v1.0.9
[1.0.8]: https://github.com/0xdea/jiggy/compare/v1.0.7...v1.0.8
[1.0.7]: https://github.com/0xdea/jiggy/compare/v1.0.6...v1.0.7
[1.0.6]: https://github.com/0xdea/jiggy/compare/v1.0.5...v1.0.6
[1.0.5]: https://github.com/0xdea/jiggy/compare/v1.0.4...v1.0.5
[1.0.4]: https://github.com/0xdea/jiggy/compare/v1.0.3...v1.0.4
[1.0.3]: https://github.com/0xdea/jiggy/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/0xdea/jiggy/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/0xdea/jiggy/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/0xdea/jiggy/compare/v0.1.9...v1.0.0
[0.1.9]: https://github.com/0xdea/jiggy/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/0xdea/jiggy/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/0xdea/jiggy/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/0xdea/jiggy/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/0xdea/jiggy/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/0xdea/jiggy/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/0xdea/jiggy/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/0xdea/jiggy/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/0xdea/jiggy/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/0xdea/jiggy/releases/tag/v0.1.0
