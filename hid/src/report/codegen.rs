use crate::descriptor::*;

use super::*;

#[derive(Debug)]
pub(super) struct InstructionGenerator<'r, 'i> {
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

    pub fn finish(mut self) {
        self.push_instruction(Instruction::Eof);
    }

    fn push_instruction(&mut self, instruction: Instruction) {
        assert!(self.next_instruction < self.instructions.len());
        self.instructions[self.next_instruction] = instruction;
        self.next_instruction += 1;
    }
}

impl<'r, 'i> DescriptorVisitor for InstructionGenerator<'r, 'i> {
    fn visit_field(&mut self, field: DescriptorField, parts: MainItemParts) {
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
