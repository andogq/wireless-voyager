use super::*;

#[cfg_attr(test, mockall::automock)]
pub trait InterpreterStorage {
    /// Set the provided address to a value.
    fn set(&mut self, address: u32, value: bool);
    /// Clear an (inclusive) range of addresses.
    fn clear(&mut self, start: u32, end: u32);
}

/// A cursor to a specific bit within a report.
#[derive(Clone, Copy, Debug)]
struct ReportCursor<'r> {
    /// Byte offset into the report.
    bytes: u32,
    /// Bit of the current byte.
    bits: u8,
    /// Data to cursor into.
    report: &'r [u8],
}

impl<'r> ReportCursor<'r> {
    /// Create a new cursor over the provided report.
    fn new(report: &'r [u8]) -> Self {
        Self {
            bytes: 0,
            bits: 0,
            report,
        }
    }

    /// Returns `true` if cursor points to or past the end of the report.
    fn at_end(&self) -> bool {
        self.bytes as usize >= self.report.len()
    }

    /// Advance to the next byte.
    fn next_byte(&mut self) {
        self.bytes += 1;
        self.bits = 0;
    }

    /// Advance some number of bits.
    fn advance_bits(&mut self, bits: u32) {
        let bits = self.bits as u32 + bits;
        self.bytes += bits / 8;
        self.bits = bits as u8 % 8;
    }

    /// Read the current bit, and advance the cursor to the next bit.
    fn read_bit(&mut self) -> bool {
        let byte = self.report[self.bytes as usize];
        let bit = (byte >> self.bits as usize) & 1 == 1;

        self.advance_bits(1);

        bit
    }

    /// Read an arbitrarily wide value, and advance the cursor beyond it.
    fn read_value(&mut self, bit_width: u32) -> u32 {
        // HACK: Assume alignment for easy reading.
        assert_eq!(self.bits, 0);
        assert!(bit_width.is_multiple_of(8));

        let value = (0..(bit_width as usize / 8)).fold(0, |value, byte| {
            (value << 8) | self.report[self.bytes as usize + byte] as u32
        });

        self.advance_bits(bit_width);

        value
    }
}

/// An interpreter to hold state and execute a sequence of [`Instruction`]s.
#[derive(Debug)]
pub(super) struct Interpreter<'r, 'i, 's, S> {
    /// Instructions to interpret.
    instructions: &'i [Instruction],
    /// Underlying storage to store output of report parsing.
    storage: &'s mut S,
    /// Cursor into current location of the storage.
    storage_cursor: u32,
    /// Cursor into the report.
    report_cursor: ReportCursor<'r>,
}

impl<'r, 'i, 's, S> Interpreter<'r, 'i, 's, S>
where
    S: InterpreterStorage,
{
    pub fn new(report: &'r [u8], instructions: &'i [Instruction], storage: &'s mut S) -> Self {
        Self {
            instructions,
            storage,
            storage_cursor: 0,
            report_cursor: ReportCursor::new(report),
        }
    }

    pub fn run(mut self) {
        for instruction in self.instructions {
            match instruction {
                Instruction::Nop => {}
                Instruction::Eof => {
                    assert!(self.report_cursor.at_end(), "must be at end of report");
                    assert_eq!(self.report_cursor.bits, 0);
                }
                Instruction::ResetRange(usage_range) => {
                    self.storage.clear(*usage_range.start(), *usage_range.end());
                    self.storage_cursor = *usage_range.start();
                }
                Instruction::SkipBits(bits) => {
                    self.report_cursor.advance_bits(*bits);
                }
                Instruction::SetBitBool => {
                    let value = self.report_cursor.read_bit();
                    self.storage.set(self.storage_cursor, value);

                    self.storage_cursor += 1;
                }
                Instruction::SetStoredUsage(width) => {
                    let usage = self.report_cursor.read_value(*width);
                    // TODO: Is it always possible to just add the read usage to the minimum value?
                    self.storage.set(self.storage_cursor + usage, true);
                }
            }
        }
    }
}
