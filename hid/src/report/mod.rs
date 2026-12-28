//! Reports contain the control state.
//!
//! [Report descriptors] are used to generate a sequence of [`Instruction`]s, to perform the actual
//! parsing of the reports.
//!
//! [Report descriptors]: crate::descriptor

use std::ops::RangeInclusive;

use crate::descriptor::visit_descriptor;

use self::codegen::*;
pub use self::interpreter::*;

mod codegen;
mod interpreter;

/// Report parsing instructions, interpreted with [`interpreter`].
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

/// Use the provided report descriptor to generate instructions to parse reports.
pub fn generate_instructions(descriptor: &[u8], instructions: &mut [Instruction]) {
    let mut generator = InstructionGenerator::new(descriptor, instructions);
    visit_descriptor(descriptor, &mut generator);
    generator.finish();
}

/// Parse a report with a given set of instructions.
pub fn parse(instructions: &[Instruction], report: &[u8], storage: &mut impl InterpreterStorage) {
    Interpreter::new(report, instructions, storage).run()
}

#[cfg(test)]
mod test {
    use mockall::{predicate::*, *};

    use crate::descriptor::*;

    use super::*;

    const DESCRIPTOR: &[u8] = &[
        0x05, 0x01, // Usage page (generic desktop)
        0x09, 0x06, // Usage (keyboard)
        0xA1, 0x01, // Collection (application)
        // Field 1 (modifier keys):
        0x05, 0x07, // Usage Page (Keyboard/Keypad)
        0x19, 0xE0, // Usage Minimum (Left Control)
        0x29, 0xE7, // Usage Maximum (Right GUI)
        0x15, 0x00, // Logical Minimum (0)
        0x25, 0x01, // Logical Maximum (1)
        0x75, 0x01, // Report Size (1)
        0x95, 0x08, // Report Count (8)
        0x81, 0x02, // Input (Data, Variable, Absolute)
        // Field 2 (padding):
        0x95, 0x01, // Report Count (1)
        0x75, 0x08, // Report Size (8)
        0x81, 0x01, // Input (Constant)
        // Field 3 (key presses):
        0x95, 0x06, // Report Count (6)
        0x75, 0x08, // Report Size (8)
        0x15, 0x00, // Logical Minimum (0)
        0x25, 0x65, // Logical Maximum (101)
        0x05, 0x07, // Usage Page (Keyboard/Keypad)
        0x19, 0x00, // Usage Minimum (0)
        0x29, 0x65, // Usage Maximum (101)
        0x81, 0x00, // Input (Data, Array, Absolute)
        0xC0, // End collection
    ];
    const PARSING_PROGRAM: &[Instruction] = &[
        // Modifier keys
        Instruction::ResetRange(0x0700E0..=0x0700E7),
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        Instruction::SetBitBool,
        // Padding
        Instruction::SkipBits(8),
        // Key presses
        Instruction::ResetRange(0x070000..=0x070065),
        Instruction::SetStoredUsage(8),
        Instruction::SetStoredUsage(8),
        Instruction::SetStoredUsage(8),
        Instruction::SetStoredUsage(8),
        Instruction::SetStoredUsage(8),
        Instruction::SetStoredUsage(8),
        Instruction::Eof,
    ];
    const REPORT: &[u8] = &[0x02, 0x00, 0x04, 0x05, 0x00, 0x00, 0x00, 0x00];

    #[test]
    fn instruction_generation() {
        let fields = [
            // Modifier keys
            (
                DescriptorField {
                    report_size: Some(1),
                    report_count: Some(8),
                    usage: FieldUsage::new(4, 2),
                    ..Default::default()
                },
                MainItemParts::new(0x02),
            ),
            // Padding
            (
                DescriptorField {
                    report_size: Some(8),
                    report_count: Some(1),
                    usage: FieldUsage::default(),
                    ..Default::default()
                },
                MainItemParts::new(0x01),
            ),
            // Key presses
            (
                DescriptorField {
                    report_size: Some(8),
                    report_count: Some(6),
                    usage: FieldUsage::new(19, 2),
                    ..Default::default()
                },
                MainItemParts::new(0x00),
            ),
        ];

        let mut instructions = [const { Instruction::Nop }; 32];
        let mut parser = InstructionGenerator::new(DESCRIPTOR, &mut instructions);
        for (field, parts) in fields {
            parser.visit_field(field, parts);
        }
        parser.finish();

        assert_eq!(PARSING_PROGRAM, &instructions[0..PARSING_PROGRAM.len()]);
    }

    #[test]
    fn report_parsing() {
        let mut storage = MockInterpreterStorage::default();

        let mut seq = Sequence::new();

        // Clear modifier keys.
        storage
            .expect_clear()
            .with(eq(0x0700E0), eq(0x0700E7))
            .return_const(())
            .once()
            .in_sequence(&mut seq);

        // Modifier keys.
        storage
            .expect_set()
            .with(eq(0x0700E0), eq(false))
            .return_const(())
            .once()
            .in_sequence(&mut seq);
        storage
            .expect_set()
            .with(eq(0x0700E1), eq(true))
            .return_const(())
            .once()
            .in_sequence(&mut seq);
        storage
            .expect_set()
            .with(ge(0x0700E2).and(le(0x0700E7)), eq(false))
            .return_const(())
            .times(6)
            .in_sequence(&mut seq);

        // Clear keyboard keys.
        storage
            .expect_clear()
            .with(eq(0x070000), eq(0x070065))
            .return_const(())
            .once()
            .in_sequence(&mut seq);

        storage
            .expect_set()
            .with(eq(0x070004), eq(true))
            .return_const(())
            .once()
            .in_sequence(&mut seq);
        storage
            .expect_set()
            .with(eq(0x070005), eq(true))
            .return_const(())
            .once()
            .in_sequence(&mut seq);
        // TODO: Should 'zero' values actually be set, or are these meant to be skipped in some way?
        storage
            .expect_set()
            .with(eq(0x070000), eq(true))
            .return_const(())
            .times(4)
            .in_sequence(&mut seq);

        parse(PARSING_PROGRAM, REPORT, &mut storage);
    }
}
