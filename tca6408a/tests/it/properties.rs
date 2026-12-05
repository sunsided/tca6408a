//! Property tests of the port logic: which pins an operation touches, and which it leaves
//! alone.

use core::cell::RefCell;
use proptest::prelude::*;
use tca6408a::Tca6408a;
use tca6408a::registers::RegisterAddress as Reg;
use tca6408a_sim::{FakeI2c, Tca6408aModel};

proptest! {
    /// `make_outputs` drives the masked pins with the given levels and leaves the others as
    /// they were.
    #[test]
    fn make_outputs_touches_only_the_masked_pins(
        start_output in any::<u8>(),
        start_config in any::<u8>(),
        pins in any::<u8>(),
        levels in any::<u8>(),
    ) {
        let model = RefCell::new(Tca6408aModel::new());
        let mut io = Tca6408a::new(FakeI2c::new(&model));
        io.write_outputs(start_output).unwrap();
        io.write_configuration(start_config).unwrap();

        io.make_outputs(pins, levels).unwrap();

        let model = model.borrow();
        prop_assert_eq!(model.register(Reg::CONFIGURATION), start_config & !pins);
        prop_assert_eq!(
            model.register(Reg::OUTPUT_PORT),
            start_output & !pins | levels & pins
        );
    }

    /// `set_high` and `set_low` change exactly the masked bits of the latch.
    #[test]
    fn set_high_and_low_change_the_masked_bits(start in any::<u8>(), pins in any::<u8>()) {
        let model = RefCell::new(Tca6408aModel::new());
        let mut io = Tca6408a::new(FakeI2c::new(&model));
        io.write_outputs(start).unwrap();

        io.set_high(pins).unwrap();
        prop_assert_eq!(io.read_outputs().unwrap(), start | pins);

        io.set_low(pins).unwrap();
        prop_assert_eq!(io.read_outputs().unwrap(), start & !pins);
    }

    /// `make_inputs` sets the direction bits of the masked pins and keeps the rest.
    #[test]
    fn make_inputs_sets_the_masked_bits(start in any::<u8>(), pins in any::<u8>()) {
        let model = RefCell::new(Tca6408aModel::new());
        let mut io = Tca6408a::new(FakeI2c::new(&model));
        io.write_configuration(start).unwrap();

        io.make_inputs(pins).unwrap();

        prop_assert_eq!(io.read_configuration().unwrap(), start | pins);
    }
}
