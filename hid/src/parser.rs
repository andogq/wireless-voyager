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

#[derive(Clone, Copy, Debug, Default)]
struct ReportCursor {
    bytes: u32,
    bits: u8,
}
impl ReportCursor {
    fn next_byte(&mut self) {
        self.bytes += 1;
        self.bits = 0;
    }

    fn advance_bits(&mut self, bits: u32) {
        let bits = self.bits as u32 + bits;
        self.bytes += bits / 8;
        self.bits = bits as u8 % 8;
    }

    fn read_bit(&mut self, report: &[u8]) -> bool {
        let byte = report[self.bytes as usize];
        let bit = (byte >> self.bits as usize) & 1 == 1;

        self.advance_bits(1);

        bit
    }

    fn read_value(&mut self, report: &[u8], bit_width: u32) -> u32 {
        // HACK: Assume alignment for easy reading.
        assert_eq!(self.bits, 0);
        assert!(bit_width.is_multiple_of(8));

        let value = (0..(bit_width as usize / 8)).fold(0, |value, byte| {
            (value << 8) | report[self.bytes as usize + byte] as u32
        });

        self.advance_bits(bit_width);

        value
    }
}

#[derive(Clone, Debug, Default)]
struct ExecutionState {
    usage_cursor: u32,
    report_cursor: ReportCursor,
}

impl Instruction {
    fn execute(
        &self,
        report: &[u8],
        state: &mut ExecutionState,
        storage: &mut impl InstructionStorage,
    ) {
        match self {
            Instruction::Nop => {}
            Instruction::Eof => {
                assert_eq!(
                    state.report_cursor.bytes as usize,
                    report.len(),
                    "must be at end of report"
                );
                assert_eq!(state.report_cursor.bits, 0);
            }
            Instruction::ResetRange(usage_range) => {
                storage.clear(*usage_range.start(), *usage_range.end());
                state.usage_cursor = *usage_range.start();
            }
            Instruction::SkipBits(bits) => {
                state.report_cursor.advance_bits(*bits);
            }
            Instruction::SetBitBool => {
                let value = state.report_cursor.read_bit(report);
                storage.set(state.usage_cursor, value);

                state.usage_cursor += 1;
            }
            Instruction::SetStoredUsage(width) => {
                let usage = state.report_cursor.read_value(report, *width);
                // TODO: Is it always possible to just add the read usage to the minimum value?
                storage.set(state.usage_cursor + usage, true);
            }
        }
    }
}

#[derive(Debug)]
pub struct InstructionGenerator<'r, 'i> {
    descriptor: &'r [u8],
    instructions: &'i mut [Instruction],
    next_instruction: usize,
}

impl<'r, 'i> InstructionGenerator<'r, 'i> {
    pub fn new(descriptor: &'r [u8], instructions: &'i mut [Instruction]) -> Self {
        Self {
            descriptor,
            instructions,
            next_instruction: 0,
        }
    }

    fn push_instruction(&mut self, instruction: Instruction) {
        assert!(self.next_instruction < self.instructions.len());
        self.instructions[self.next_instruction] = instruction;
        self.next_instruction += 1;
    }

    fn finish(mut self) {
        self.push_instruction(Instruction::Eof);
    }
}

impl<'r, 'i> DescriptorVisitor for InstructionGenerator<'r, 'i> {
    fn visit_field(&mut self, field: HidField, parts: MainItemParts) {
        let report_size = field.report_size.unwrap();
        let report_count = field.report_count.unwrap();

        if parts.is_constant() {
            // Field has no usage, so skip over it.
            self.push_instruction(Instruction::SkipBits(report_size * report_count));
            return;
        };

        assert!(parts.is_data() && parts.is_absolute());

        let usage = field.usage.iter(self.descriptor);

        if parts.is_variable() {
            for value in usage {
                match value {
                    FieldUsageValue::Value(value) => {
                        unimplemented!("non-contiguous variable usages are not supported");
                    }
                    FieldUsageValue::Range(min, max) => {
                        self.push_instruction(Instruction::ResetRange(min..=max));
                        assert_eq!(
                            field.report_size.unwrap(),
                            1,
                            "only bit values are currently supported"
                        );
                        for _ in 0..field.report_count.unwrap() {
                            self.push_instruction(Instruction::SetBitBool);
                        }
                    }
                }
            }
        } else {
            for value in usage {
                match value {
                    FieldUsageValue::Value(value) => {
                        unimplemented!("non-contiguous array usage ranges are not supported");
                    }
                    FieldUsageValue::Range(min, max) => {
                        self.push_instruction(Instruction::ResetRange(min..=max));
                        for _ in 0..field.report_count.unwrap() {
                            self.push_instruction(Instruction::SetStoredUsage(
                                field.report_size.unwrap(),
                            ));
                        }
                    }
                }
            }
        }
    }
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

#[cfg(test)]
mod test {
    use mockall::{predicate::*, *};

    use crate::FieldUsages;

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
                HidField {
                    report_size: Some(1),
                    report_count: Some(8),
                    usage: FieldUsages {
                        offset: 4,
                        size_hint: 2,
                    },
                    ..Default::default()
                },
                MainItemParts::new(0x02),
            ),
            // Padding
            (
                HidField {
                    report_size: Some(8),
                    report_count: Some(1),
                    usage: FieldUsages::default(),
                    ..Default::default()
                },
                MainItemParts::new(0x01),
            ),
            // Key presses
            (
                HidField {
                    report_size: Some(8),
                    report_count: Some(6),
                    usage: FieldUsages {
                        offset: 19,
                        size_hint: 2,
                    },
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
        let mut storage = MockInstructionStorage::default();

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
