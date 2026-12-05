# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/sunsided/tca6408a/compare/v0.1.1...v0.1.2) - 2026-12-05

### Changed

- [**breaking**] The re-exported `registers` module follows `tca6408a-registers`, which now
  builds on `hardware-registers` 0.5 (see its changelog).
- `Pin::mask` and `Pin::is_output` are `#[must_use]`. The fallible methods document their
  errors. The `Parts` fields are documented.

## [0.1.1] - 2026-11-15

[0.1.1]: https://github.com/sunsided/tca6408a/releases/tag/v0.1.1

### Changed

- Dropped `#![deny(warnings)]`, so a warning added by a newer compiler can no longer
  fail the docs.rs build.

## [0.1.0] - 2026-11-15

[0.1.0]: https://github.com/sunsided/tca6408a/releases/tag/v0.1.0

### Added

- Blocking driver on `embedded-hal` 1.0 and async driver on `embedded-hal-async` 1.0
  (`async` feature): port reads and writes, polarity inversion, pin direction,
  glitch-free switching to outputs, and hardware reset.
- Per-pin handles implementing the `embedded-hal` 1.0 `InputPin`, `OutputPin` and
  `StatefulOutputPin` traits (`pins` feature), sharing the driver and a cached latch through
  a `PortMutex`: `RefCell`, and `critical_section::Mutex` with the `critical-section`
  feature.
