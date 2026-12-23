//! Descriptor parsing implementations.

use std::ops::RangeInclusive;

use derive_more::Deref;
use strum::FromRepr;
use thiserror::Error;

use super::*;

/// Parse a report descriptor, producing an iterator over each item in the report and its position
/// in the descriptor.
pub fn parse_report_descriptor_with_offsets(
    report_descriptor: &[u8],
) -> impl Iterator<Item = (ReportDescriptorItem, RangeInclusive<usize>)> {
    use ReportDescriptorItem::*;

    let mut remaining = report_descriptor;
    let mut offset = 0;

    std::iter::from_fn(move || {
        let item_tag_byte = *remaining.first()?;
        let item_tag = ItemPrefix::try_from(item_tag_byte).unwrap();

        let bit_width = item_tag.size();
        let data;
        (data, remaining) = remaining[1..].split_at(bit_width);
        assert_eq!(data.len(), item_tag.size());

        let end_offset = offset + data.len() + 1;
        let range = offset..=end_offset;
        offset = end_offset;

        // `data` may be 0-4 bytes. Turn whatever we do have from LE bytes into a u32.
        let data = data
            .iter()
            .rev()
            .fold(0, |data, &byte| (data << 8) | byte as u32);

        Some((
            match *item_tag {
                ReportDescriptorItemTag::Input => Input(MainItemParts::new(data)),
                ReportDescriptorItemTag::Output => Output(MainItemParts::new(data)),
                ReportDescriptorItemTag::Feature => Feature(MainItemParts::new(data)),
                ReportDescriptorItemTag::Collection => {
                    Collection(CollectionItemParts::from(data as u8))
                }
                ReportDescriptorItemTag::EndCollection => EndCollection,

                ReportDescriptorItemTag::UsagePage => UsagePage(data as u16),
                ReportDescriptorItemTag::LogicalMinimum => LogicalMinimum(data),
                ReportDescriptorItemTag::LogicalMaximum => LogicalMaximum(data),
                ReportDescriptorItemTag::PhysicalMinimum => PhysicalMinimum(data),
                ReportDescriptorItemTag::PhysicalMaximum => PhysicalMaximum(data),
                ReportDescriptorItemTag::UnitExponent => UnitExponent(data),
                ReportDescriptorItemTag::Unit => Unit(data),
                ReportDescriptorItemTag::ReportSize => ReportSize(data),
                ReportDescriptorItemTag::ReportId => ReportId(data as u8),
                ReportDescriptorItemTag::ReportCount => ReportCount(data),
                ReportDescriptorItemTag::Push => Push,
                ReportDescriptorItemTag::Pop => Pop,

                ReportDescriptorItemTag::Usage => Usage(UsageValue::new(data, item_tag.size)),
                ReportDescriptorItemTag::UsageMinimum => {
                    UsageMinimum(UsageValue::new(data, item_tag.size))
                }
                ReportDescriptorItemTag::UsageMaximum => {
                    UsageMaximum(UsageValue::new(data, item_tag.size))
                }
                ReportDescriptorItemTag::DesignatorIndex => DesignatorIndex(data),
                ReportDescriptorItemTag::DesignatorMinimum => DesignatorMinimum(data),
                ReportDescriptorItemTag::DesignatorMaximum => DesignatorMaximum(data),
                ReportDescriptorItemTag::StringIndex => StringIndex(data),
                ReportDescriptorItemTag::StringMinimum => StringMinimum(data),
                ReportDescriptorItemTag::StringMaximum => StringMaximum(data),
                ReportDescriptorItemTag::Delimiter => Delimiter(data),
            },
            range,
        ))
    })
}

/// Parse a report descriptor, producing an iterator over each item in the report.
pub fn parse_report_descriptor(
    report_descriptor: &[u8],
) -> impl Iterator<Item = ReportDescriptorItem> {
    parse_report_descriptor_with_offsets(report_descriptor).map(|(item, _)| item)
}

/// Tag encoding the function of an item.
///
/// Combination of `bTag` and `bType` components of 'Short Item' as per 6.2.2.2.
#[derive(Clone, Copy, Debug, FromRepr, PartialEq)]
#[repr(u8)]
enum ReportDescriptorItemTag {
    // Main items
    Input = 0x80,
    Output = 0x90,
    Feature = 0xB0,
    Collection = 0xA0,
    EndCollection = 0xC0,

    // Global items
    UsagePage = 0x04,
    LogicalMinimum = 0x14,
    LogicalMaximum = 0x24,
    PhysicalMinimum = 0x34,
    PhysicalMaximum = 0x44,
    UnitExponent = 0x54,
    Unit = 0x64,
    ReportSize = 0x74,
    ReportId = 0x84,
    ReportCount = 0x94,
    Push = 0xA4,
    Pop = 0xB4,

    // Local items
    Usage = 0x08,
    UsageMinimum = 0x18,
    UsageMaximum = 0x28,
    DesignatorIndex = 0x38,
    DesignatorMinimum = 0x48,
    DesignatorMaximum = 0x58,
    StringIndex = 0x78,
    StringMinimum = 0x88,
    StringMaximum = 0x98,
    Delimiter = 0xA8,
}

/// The size of an item encoded into a prefix.
///
/// `bSize` component of 'Short Item' as per 6.2.2.2.
#[derive(Clone, Copy, Debug, FromRepr, PartialEq)]
#[repr(u8)]
enum ItemSize {
    S0 = 0x00,
    S1 = 0x01,
    S2 = 0x02,
    S4 = 0x03,
}

impl UsageValue {
    /// Create a new usage value, selecting the appropriate representation based on the encoded
    /// size.
    fn new(value: u32, size: ItemSize) -> Self {
        match size {
            ItemSize::S4 => Self::Extended(value),
            _ => Self::Id(value as u16),
        }
    }
}

/// An item prefix contains the [`ReportDescriptorItemTag`], and its [`ItemSize`].
#[derive(Clone, Copy, Debug, Deref, PartialEq)]
struct ItemPrefix {
    #[deref]
    tag: ReportDescriptorItemTag,
    size: ItemSize,
}

impl ItemPrefix {
    /// Mask for [`ReportDescriptorItemTag`].
    const TAG_MASK: u8 = 0b1111_1100;
    /// Mask for [`ItemSize`].
    const SIZE_MASK: u8 = 0b11;

    /// The size of the data associated with this item.
    pub fn size(&self) -> usize {
        match self.size {
            ItemSize::S0 => 0,
            ItemSize::S1 => 1,
            ItemSize::S2 => 2,
            ItemSize::S4 => 4,
        }
    }
}

#[derive(Clone, Debug, Error, PartialEq)]
enum ItemTagError {
    #[error("invalid item mask: {0:#X}")]
    InvalidMask(u8),
}

impl TryFrom<u8> for ItemPrefix {
    type Error = ItemTagError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(Self {
            tag: {
                let value_mask = value & Self::TAG_MASK;
                ReportDescriptorItemTag::from_repr(value_mask)
                    .ok_or(ItemTagError::InvalidMask(value_mask))?
            },
            size: ItemSize::from_repr(value & Self::SIZE_MASK)
                .expect("all 2-bit patterns are valid"),
        })
    }
}
