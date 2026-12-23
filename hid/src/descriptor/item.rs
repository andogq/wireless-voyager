//! A descriptor contains a collection of items, which are used to build state to describe the
//! controls.
//!
//! There are three kinds of items:
//!
//! - **Main items:** are used to define or group data fields within a descriptor, with two
//!   variations:
//!   - **Data:** create a field within a report ([`Input`], [`Output`], and [`Feature`])
//!   - **Non-data:** do not create a field ([`Collection`], [`EndCollection`])
//!
//! - **Global items:** are used to describe data from a control. These items mutate a global state
//!   table, and any main item assumes the characteristics of this state table.
//!
//! - **Local items:** are used to define characteristics of a control, and do not carry over to the
//!   next main item. A given local item may be present in the same main item, such as if an input
//!   contains multiple controls.
//!
//! [`Input`]: ReportDescriptorItem::Input
//! [`Output`]: ReportDescriptorItem::Output
//! [`Feature`]: ReportDescriptorItem::Feature
//! [`Collection`]: ReportDescriptorItem::Collection
//! [`EndCollection`]: ReportDescriptorItem::EndCollection

use strum::FromRepr;

use super::*;

/// An item that may appear within a report descriptor.
#[derive(Clone, Copy, Debug)]
pub enum ReportDescriptorItem {
    // Main items.
    Input(MainItemParts),
    Output(MainItemParts),
    Feature(MainItemParts),
    Collection(CollectionItemParts),
    EndCollection,

    // Global items.
    UsagePage(u16),
    LogicalMinimum(u32),
    LogicalMaximum(u32),
    PhysicalMinimum(u32),
    PhysicalMaximum(u32),
    UnitExponent(u32),
    Unit(u32),
    ReportSize(u32),
    ReportId(u8),
    ReportCount(u32),
    Push,
    Pop,

    // Local items.
    Usage(UsageValue),
    UsageMinimum(UsageValue),
    UsageMaximum(UsageValue),
    DesignatorIndex(u32),
    DesignatorMinimum(u32),
    DesignatorMaximum(u32),
    StringIndex(u32),
    StringMinimum(u32),
    StringMaximum(u32),
    Delimiter(u32),
}

/// Bitset for main items.
///
/// See pg. 30 'Parts' table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MainItemParts(u32);

/// The data associated with [`ItemTag::Collection`]
#[derive(Clone, Copy, Debug, FromRepr, PartialEq, Eq)]
#[repr(u8)]
pub enum CollectionItemParts {
    Physical = 0x00,
    Application = 0x01,
    Logical = 0x02,
    Report = 0x03,
    NamedArray = 0x04,
    UsageSwitch = 0x05,
    UsageModifier = 0x06,
    /// `0x07..=0x7F`
    Reserved(u8),
    /// `0x80..=0xFF`
    Vendor(u8),
}

impl ReportDescriptorItem {
    /// As per 6.2.2.4.
    pub fn is_main_item(&self) -> bool {
        use ReportDescriptorItem::*;
        matches!(
            self,
            Input(_) | Output(_) | Feature(_) | Collection(_) | EndCollection
        )
    }

    /// As per 6.2.2.7.
    pub fn is_global_item(&self) -> bool {
        use ReportDescriptorItem::*;
        matches!(
            self,
            UsagePage(_)
                | LogicalMinimum(_)
                | LogicalMaximum(_)
                | PhysicalMinimum(_)
                | PhysicalMaximum(_)
                | UnitExponent(_)
                | Unit(_)
                | ReportSize(_)
                | ReportId(_)
                | ReportCount(_)
                | Push
                | Pop
        )
    }

    /// As per 6.2.2.8
    pub fn is_local_item(&self) -> bool {
        use ReportDescriptorItem::*;
        matches!(
            self,
            Usage(_)
                | UsageMinimum(_)
                | UsageMaximum(_)
                | DesignatorIndex(_)
                | DesignatorMinimum(_)
                | DesignatorMaximum(_)
                | StringIndex(_)
                | StringMinimum(_)
                | StringMaximum(_)
                | Delimiter(_)
        )
    }
}

impl UsageValue {
    /// Retrieve the value, using the provided usage page as context.
    pub fn value(&self, usage_page: u16) -> u32 {
        match self {
            Self::Id(value) => ((usage_page as u32) << 16) | *value as u32,
            Self::Extended(value) => *value,
        }
    }
}

impl MainItemParts {
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    /// Item is a static read-only field, and cannot be modified by the host.
    pub fn is_constant(&self) -> bool {
        self.get_bit(0)
    }

    /// Item is defining report fields that contain modifiable device data.
    pub fn is_data(&self) -> bool {
        !self.get_bit(0)
    }

    /// Each field represents data from a physical control.
    ///
    /// - Report size: number of bits for each control value.
    /// - Report count: number of fields in the report.
    pub fn is_variable(&self) -> bool {
        self.get_bit(1)
    }

    /// Each field contains an index which corresponds to a pressed button, allowing simultaneous
    /// presses to be represented across multiple fields.
    ///
    /// - Report size: number of bits for each index.
    /// - Report count: number of fields in the report.
    pub fn is_array(&self) -> bool {
        !self.get_bit(1)
    }

    /// Data is a change in value from the previous report.
    pub fn is_relative(&self) -> bool {
        self.get_bit(2)
    }

    /// Data is based on a fixed origin.
    pub fn is_absolute(&self) -> bool {
        !self.get_bit(2)
    }

    /// Data may roll over after reaching an extreme value.
    pub fn is_wrap(&self) -> bool {
        self.get_bit(3)
    }

    /// Data will not roll over after reaching an extreme value.
    pub fn is_no_wrap(&self) -> bool {
        !self.get_bit(3)
    }

    /// Data has been processed in some way, and no longer represents a linear relationship between
    /// what is measured and reported.
    pub fn is_nonlinear(&self) -> bool {
        self.get_bit(4)
    }

    /// Data has not been processed, and represents a linear relationship between what is measured
    /// and reported.
    pub fn is_linear(&self) -> bool {
        !self.get_bit(4)
    }

    /// Control does not have a preferred state when the user is not physically interacting with it.
    /// For example, a toggle button.
    pub fn is_no_preferred_state(&self) -> bool {
        self.get_bit(5)
    }

    /// Control has a preferred state when the user is not physically interacting with it. For
    /// example, a push button or self-centering joystick.
    pub fn is_preferred_state(&self) -> bool {
        !self.get_bit(5)
    }

    /// The control has a state in which it is not sending meaningful data. When in this state, the
    /// control will report a value outisde of the specified logical minimum and logical maximum.
    pub fn is_null_state(&self) -> bool {
        self.get_bit(6)
    }

    /// Every state of the control will send meaningful data.
    pub fn is_no_null_position(&self) -> bool {
        !self.get_bit(6)
    }

    /// The control's value should be changed by the host.
    ///
    /// Only valid for Feature or Output items.
    pub fn is_volatile(&self) -> bool {
        self.get_bit(7)
    }

    /// The control's value should not be changed by the host.
    pub fn is_non_volatile(&self) -> bool {
        !self.get_bit(7)
    }

    /// The control emits a fixed-size stream of bytes, the contents of which are determined by the
    /// application. Report data must be aligned on an 8-bit boundary. For example, a bar code
    /// reader.
    pub fn is_buffered_bytes(&self) -> bool {
        self.get_bit(8)
    }

    /// Data is a bit field.
    pub fn is_bit_field(&self) -> bool {
        !self.get_bit(8)
    }

    /// Read a bit.
    fn get_bit(&self, bit: usize) -> bool {
        (self.0 >> bit) & 1 == 1
    }
}

impl From<u8> for CollectionItemParts {
    fn from(value: u8) -> Self {
        if let Some(data) = Self::from_repr(value) {
            return data;
        }

        match value {
            0x07..=0x7F => Self::Reserved(value),
            0x80..=0xFF => Self::Vendor(value),
            _ => unreachable!("should be handled with `from_repr`"),
        }
    }
}
