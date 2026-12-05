# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/sunsided/tca6408a/compare/tca6408a-registers-v0.1.1...tca6408a-registers-v0.2.0) - 2026-12-05

### Changed

- [**breaking**] Updated `hardware-registers` to 0.5. Every register now implements
  `hardware_registers::Register` (`REGISTER_ADDRESS`, `Backing`) separately from
  `I2CRegister`, which keeps only `DEFAULT_DEVICE_ADDRESS`. Code that names
  `REGISTER_ADDRESS` or `Backing` through the register types needs
  `hardware_registers::Register` in scope.
- `RegisterAddress::addr` and `from_addr` are `#[must_use]`.

## [0.1.1] - 2026-11-15

[0.1.1]: https://github.com/sunsided/tca6408a/releases/tag/v0.1.1

### Changed

- Dropped `#![deny(warnings)]`, so a warning added by a newer compiler can no longer
  fail the docs.rs build.

## [0.1.0] - 2026-11-15

[0.1.0]: https://github.com/sunsided/tca6408a/releases/tag/v0.1.0

### Added

- Register map following the TCA6408A datasheet (SCPS192E): Input, Output, Polarity
  Inversion and Configuration registers with their power-up defaults.
