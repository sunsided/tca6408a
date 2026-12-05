//! Integration tests of the driver against the behavioral model in `tca6408a-sim`.

mod driver;
#[cfg(feature = "pins")]
mod pins;
mod properties;
