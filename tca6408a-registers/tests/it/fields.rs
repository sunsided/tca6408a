//! Exhaustive checks of the register address table and of the bit order of the port registers.

use tca6408a_registers::{
    Configuration, InputPort, OutputPort, PolarityInversion, RegisterAddress,
};

/// Checks that every command byte maps to a register or to none, and that a found register's
/// `addr` returns the same byte (round trip).
#[test]
fn addresses_round_trip() {
    for byte in u8::MIN..=u8::MAX {
        match RegisterAddress::from_addr(byte) {
            Some(register) => assert_eq!(register.addr(), byte),
            None => assert!(byte > 0x03, "command byte {byte:#04x} names a register"),
        }
    }
}

/// Checks that `P0` is bit 0 and `P7` is bit 7 in every port register.
#[test]
fn pins_map_to_bits_in_order() {
    assert_eq!(u8::from(OutputPort::new().with_p0(false)), 0xFE);
    assert_eq!(u8::from(OutputPort::new().with_p7(false)), 0x7F);
    assert_eq!(u8::from(Configuration::new().with_p3(false)), 0xF7);
    assert_eq!(u8::from(PolarityInversion::new().with_p5(true)), 0x20);
    assert!(InputPort::from(0b0000_0100).p2());
    assert!(!InputPort::from(0b0000_0100).p3());
}

/// Checks that every byte survives a trip through each port register.
#[test]
fn every_byte_round_trips() {
    for byte in u8::MIN..=u8::MAX {
        assert_eq!(u8::from(OutputPort::from(byte)), byte);
        assert_eq!(u8::from(Configuration::from(byte)), byte);
        assert_eq!(u8::from(PolarityInversion::from(byte)), byte);
        assert_eq!(u8::from(InputPort::from(byte)), byte);
    }
}
