//! Fuzzes the driver with an arbitrary script of port operations, mirrored in a plain model.
//!
//! Each step is an opcode and a mask or level byte. The driver must never panic, and after
//! every step the registers of the chip model must equal the registers that the script
//! implies: `make_outputs` writes the latch before the direction, and every operation
//! touches only the masked pins.

#![no_main]

use core::cell::RefCell;
use libfuzzer_sys::fuzz_target;
use tca6408a::Tca6408a;
use tca6408a::registers::RegisterAddress as Reg;
use tca6408a_sim::{FakeI2c, Tca6408aModel};

/// The registers that the script implies.
struct Expected {
    /// The Output register.
    output: u8,
    /// The Configuration register.
    config: u8,
}

/// Runs one scripted operation on the driver and on the expectation.
fn step(io: &mut Tca6408a<FakeI2c<'_>>, expected: &mut Expected, opcode: u8, mask: u8, levels: u8) {
    match opcode % 5 {
        0 => {
            io.set_high(mask).unwrap();
            expected.output |= mask;
        }
        1 => {
            io.set_low(mask).unwrap();
            expected.output &= !mask;
        }
        2 => {
            io.make_inputs(mask).unwrap();
            expected.config |= mask;
        }
        3 => {
            io.make_outputs(mask, levels).unwrap();
            expected.output = expected.output & !mask | levels & mask;
            expected.config &= !mask;
        }
        _ => {
            io.write_outputs(levels).unwrap();
            expected.output = levels;
        }
    }
}

fuzz_target!(|bytes: &[u8]| {
    let model = RefCell::new(Tca6408aModel::new());
    let mut io = Tca6408a::new(FakeI2c::new(&model));
    let mut expected = Expected {
        output: 0xFF,
        config: 0xFF,
    };

    for &[opcode, mask, levels] in bytes.as_chunks::<3>().0 {
        step(&mut io, &mut expected, opcode, mask, levels);

        let model = model.borrow();
        assert_eq!(model.register(Reg::OUTPUT_PORT), expected.output);
        assert_eq!(model.register(Reg::CONFIGURATION), expected.config);
    }

    assert_eq!(io.read_outputs().unwrap(), expected.output);
});
