use std::ops::RangeInclusive;

use crate::{DescriptorVisitor, FieldUsageValue, HidField, descriptor::*, visit_descriptor};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Instruction {
    /// Do nothing.
    #[default]
    Nop,
    /// Assert that the end of file has been reached.
    Eof,
    /// Reset the provided usage range.
    ///
    /// Usage cursor: Set to first usage.
    ResetRange(RangeInclusive<u32>),

    /// Advance some number of bits.
    ///
    /// Data cursor: Moved `n` bits.
    SkipBits(u32),

    /// Use the current bit as the value for the current usage. Then, advance the usage value and
    /// bit offset.
    ///
    /// Usage cursor: Set to next usage.
    /// Data cursor: Moved to next bit in byte.
    SetBitBool,

    /// Read a usage value from the report, and set its value to `true`. This will add the read
    /// value to the usage cursor, and write to that location.
    ///
    /// Data cursor: Moved `n` bits.
    SetStoredUsage(u32),
}

#[cfg_attr(test, mockall::automock)]
pub trait InstructionStorage {
    /// Set the provided address to a value.
    fn set(&mut self, address: u32, value: bool);
    /// Clear an (inclusive) range of addresses.
    fn clear(&mut self, start: u32, end: u32);
}

pub fn generate_instructions(descriptor: &[u8], instructions: &mut [Instruction]) {
    let mut generator = InstructionGenerator::new(descriptor, instructions);
    visit_descriptor(descriptor, &mut generator);
    generator.finish();
}

pub fn parse(instructions: &[Instruction], report: &[u8], storage: &mut impl InstructionStorage) {
    let mut state = ExecutionState::default();
    for instruction in instructions {
        instruction.execute(report, &mut state, storage);
    }
}
