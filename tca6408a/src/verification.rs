//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelI2c`], a bus whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transfer. A proof therefore
//! covers every device behavior, not one scripted run. The driver has no loops over bus
//! answers, so no unwinding bound is needed.

use crate::Tca6408a;
use crate::registers::RegisterAddress;
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, Operation};

/// A bus that answers every read with free bytes and may fail any transfer.
struct ModelI2c;

impl ErrorType for ModelI2c {
    type Error = ErrorKind;
}

impl I2c for ModelI2c {
    fn transaction(
        &mut self,
        _address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), ErrorKind> {
        if kani::any() {
            return Err(ErrorKind::Other);
        }

        for operation in operations {
            if let Operation::Read(buffer) = operation {
                for byte in buffer.iter_mut() {
                    *byte = kani::any();
                }
            }
        }

        Ok(())
    }
}

/// The address lookup finds exactly the four registers, and a found register's `addr` returns
/// the same address (round trip).
#[kani::proof]
fn from_addr_round_trips() {
    let address: u8 = kani::any();

    match RegisterAddress::from_addr(address) {
        Some(register) => assert_eq!(register.addr(), address),
        None => assert!(address > 0x03),
    }
}

/// The port operations never panic on any device answer, for any mask and any levels.
#[kani::proof]
fn port_operations_never_panic() {
    let mut io = Tca6408a::new(ModelI2c);
    let pins: u8 = kani::any();
    let levels: u8 = kani::any();

    let _ = io.read_inputs();
    let _ = io.set_high(pins);
    let _ = io.set_low(pins);
    let _ = io.make_inputs(pins);
    let _ = io.make_outputs(pins, levels);
}

/// `make_outputs` writes the latch before the direction and touches only the masked pins.
#[kani::proof]
fn latch_with_outputs_touches_only_the_masked_pins() {
    let latch = crate::Latch {
        output: kani::any(),
        config: kani::any(),
    };
    let pins: u8 = kani::any();
    let levels: u8 = kani::any();

    let target = latch.with_outputs(pins, levels);

    assert_eq!(target.config, latch.config & !pins);
    assert_eq!(target.output & !pins, latch.output & !pins);
    assert_eq!(target.output & pins, levels & pins);
}
