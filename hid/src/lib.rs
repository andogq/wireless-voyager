use std::ops::Range;

use derive_more::{Deref, DerefMut};
use strum::FromRepr;
use thiserror::Error;

mod parser;
mod storage;

#[derive(Clone, Copy, Debug, FromRepr, PartialEq)]
#[repr(u8)]
enum ItemTagMask {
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

impl ItemTagMask {
    pub const MASK: u8 = 0b1111_1100;
}

#[derive(Clone, Copy, Debug, FromRepr, PartialEq)]
#[repr(u8)]
enum ItemSize {
    S0 = 0x00,
    S1 = 0x01,
    S2 = 0x02,
    S4 = 0x03,
}
impl ItemSize {
    pub const MASK: u8 = 0b11;
}
impl From<ItemSize> for usize {
    fn from(item_size: ItemSize) -> Self {
        match item_size {
            ItemSize::S0 => 0,
            ItemSize::S1 => 1,
            ItemSize::S2 => 2,
            ItemSize::S4 => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Deref, PartialEq)]
struct ItemTag {
    #[deref]
    mask: ItemTagMask,
    size: ItemSize,
}

impl ItemTag {
    pub fn size(&self) -> usize {
        self.size as usize
    }
}

#[derive(Clone, Debug, Error, PartialEq)]
enum ItemTagError {
    #[error("invalid item mask: {0:#X}")]
    InvalidMask(u8),
}

impl TryFrom<u8> for ItemTag {
    type Error = ItemTagError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let value_mask = value & ItemTagMask::MASK;
        let mask =
            ItemTagMask::from_repr(value_mask).ok_or(ItemTagError::InvalidMask(value_mask))?;
        let size =
            ItemSize::from_repr(value & ItemSize::MASK).expect("all 2-bit patterns are valid");
        Ok(Self { mask, size })
    }
}

macro_rules! data_parts {
    ($name:ident($repr:ty) { $($bit:literal: { $($getter:ident = $value:literal;)* })* }) => {
        #[derive(Clone, Copy, Debug)]
        struct $name($repr);

        impl $name {
            #[allow(unused)]
            fn new(value: $repr) -> Self {
                Self(value)
            }

            $($(
                #[allow(unused)]
                fn $getter(&self) -> bool {
                    (self.0 & (1 << $bit)) == ($value << $bit)
                }
            )*)*
        }
    };
}

data_parts!(ItemParts(u32) {
    0: {
        data = 0;
        constant = 1;
    }
    1: {
        array = 0;
        variable = 1;
    }
    2: {
        absolute = 0;
        relative = 1;
    }
    3: {
        no_wrap = 0;
        wrap = 1;
    }
    4: {
        linear = 0;
        nonlinear = 1;
    }
    5: {
        preferred_state = 0;
        no_preferred_state = 1;
    }
    6: {
        no_null_position = 0;
        null_state = 1;
    }
    7: {
        non_volatile = 0;
        volatile = 1;
    }
    8: {
        bit_field = 0;
        buffered_bytes = 1;
    }
});

#[derive(Clone, Copy, Debug, FromRepr, PartialEq, Eq)]
#[repr(u8)]
enum CollectionType {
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
impl From<u8> for CollectionType {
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

trait ItemVisitor<'r> {
    fn visit_item(&mut self, item_tag: ItemTag, item_size: usize) {
        let _ = item_tag;
        let _ = item_size;
    }

    fn visit_input(&mut self, parts: ItemParts) {
        let _ = parts;
    }
    fn visit_output(&mut self, parts: ItemParts) {
        let _ = parts;
    }
    fn visit_feature(&mut self, parts: ItemParts) {
        let _ = parts;
    }
    fn visit_collection(&mut self, collection_type: CollectionType) {
        let _ = collection_type;
    }
    fn visit_end_collection(&mut self) {}

    fn visit_usage_page(&mut self, usage_page: u16) {
        let _ = usage_page;
    }
    fn visit_logical_minimum(&mut self, logical_minimum: u32) {
        let _ = logical_minimum;
    }
    fn visit_logical_maximum(&mut self, logical_maximum: u32) {
        let _ = logical_maximum;
    }
    fn visit_physical_minimum(&mut self, physical_minimum: u32) {
        let _ = physical_minimum;
    }
    fn visit_physical_maximum(&mut self, physical_maximum: u32) {
        let _ = physical_maximum;
    }
    fn visit_unit_exponent(&mut self, unit_exponent: u32) {
        let _ = unit_exponent;
    }
    fn visit_unit(&mut self, unit: u32) {
        let _ = unit;
    }
    fn visit_report_size(&mut self, report_size: u32) {
        let _ = report_size;
    }
    fn visit_report_id(&mut self, report_id: u8) {
        let _ = report_id;
    }
    fn visit_report_count(&mut self, report_count: u32) {
        let _ = report_count;
    }
    fn visit_push(&mut self) {}
    fn visit_pop(&mut self) {}

    fn visit_usage(&mut self, usage: u32, bit_width: usize) {
        let _ = usage;
        let _ = bit_width;
    }
    fn visit_usage_minimum(&mut self, usage_minimum: u32, bit_width: usize) {
        let _ = usage_minimum;
        let _ = bit_width;
    }
    fn visit_usage_maximum(&mut self, usage_maximum: u32, bit_width: usize) {
        let _ = usage_maximum;
        let _ = bit_width;
    }
    fn visit_designator_index(&mut self, designator_index: u32) {
        let _ = designator_index;
    }
    fn visit_designator_minimum(&mut self, designator_minimum: u32) {
        let _ = designator_minimum;
    }
    fn visit_designator_maximum(&mut self, designator_maximum: u32) {
        let _ = designator_maximum;
    }
    fn visit_string_index(&mut self, string_index: u32) {
        let _ = string_index;
    }
    fn visit_string_minimum(&mut self, string_minimum: u32) {
        let _ = string_minimum;
    }
    fn visit_string_maximum(&mut self, string_maximum: u32) {
        let _ = string_maximum;
    }
    fn visit_delimiter(&mut self, delimiter: u32) {
        let _ = delimiter;
    }
}

fn visit_next_report_item<'r>(
    report_descriptor: &'r [u8],
    visitor: &mut impl ItemVisitor<'r>,
) -> Option<&'r [u8]> {
    let item_tag_byte = *report_descriptor.first()?;
    let item_tag = ItemTag::try_from(item_tag_byte).unwrap();

    visitor.visit_item(item_tag, item_tag.size() + 1);

    let bit_width = item_tag.size();
    let (data, remaining) = report_descriptor[1..].split_at(bit_width);
    assert_eq!(data.len(), item_tag.size());

    // `data` may be 0-4 bytes. Turn whatever we do have from LE bytes into a u32.
    let data = data
        .iter()
        .rev()
        .fold(0, |data, &byte| (data << 8) | byte as u32);

    match *item_tag {
        ItemTagMask::Input => visitor.visit_input(ItemParts::new(data)),
        ItemTagMask::Output => visitor.visit_output(ItemParts::new(data)),
        ItemTagMask::Feature => visitor.visit_feature(ItemParts::new(data)),
        ItemTagMask::Collection => visitor.visit_collection(CollectionType::from(data as u8)),
        ItemTagMask::EndCollection => visitor.visit_end_collection(),

        ItemTagMask::UsagePage => visitor.visit_usage_page(data as u16),
        ItemTagMask::LogicalMinimum => visitor.visit_logical_minimum(data),
        ItemTagMask::LogicalMaximum => visitor.visit_logical_maximum(data),
        ItemTagMask::PhysicalMinimum => visitor.visit_physical_minimum(data),
        ItemTagMask::PhysicalMaximum => visitor.visit_physical_maximum(data),
        ItemTagMask::UnitExponent => visitor.visit_unit_exponent(data),
        ItemTagMask::Unit => visitor.visit_unit(data),
        ItemTagMask::ReportSize => visitor.visit_report_size(data),
        ItemTagMask::ReportId => visitor.visit_report_id(data as u8),
        ItemTagMask::ReportCount => visitor.visit_report_count(data),
        ItemTagMask::Push => visitor.visit_push(),
        ItemTagMask::Pop => visitor.visit_pop(),

        ItemTagMask::Usage => visitor.visit_usage(data, bit_width),
        ItemTagMask::UsageMinimum => visitor.visit_usage_minimum(data, bit_width),
        ItemTagMask::UsageMaximum => visitor.visit_usage_maximum(data, bit_width),
        ItemTagMask::DesignatorIndex => visitor.visit_designator_index(data),
        ItemTagMask::DesignatorMinimum => visitor.visit_designator_minimum(data),
        ItemTagMask::DesignatorMaximum => visitor.visit_designator_maximum(data),
        ItemTagMask::StringIndex => visitor.visit_string_index(data),
        ItemTagMask::StringMinimum => visitor.visit_string_minimum(data),
        ItemTagMask::StringMaximum => visitor.visit_string_maximum(data),
        ItemTagMask::Delimiter => visitor.visit_delimiter(data),
    }

    Some(remaining)
}

fn parse_report_items<'r>(mut report_descriptor: &'r [u8], visitor: &mut impl ItemVisitor<'r>) {
    while let Some(remaining) = visit_next_report_item(report_descriptor, visitor) {
        assert_ne!(
            report_descriptor, remaining,
            "parsing must advance descriptor"
        );
        report_descriptor = remaining;
    }
}

macro_rules! state_table_fields {
    (#getter $getter:ident, $field:ident, $mask:expr, $ty:ty) => {
        #[doc = concat!("Get the value of [`Self::", stringify!($field), "`]. If it has not been set, [`None`] will be returned.")]
        #[allow(unused)]
        fn $getter(&self) -> Option<$ty> {
            ((self.fieldset & $mask) != 0)
                .then_some(self.$field)
        }
    };

    (#setter $setter:ident, $field:ident, $mask:expr, $ty:ty) => {
        #[doc = concat!("Set the value of [`Self::", stringify!($field), "`].")]
        #[allow(unused)]
        fn $setter(&mut self, value: $ty) {
            self.fieldset |= $mask;
            self.$field = value;
        }
    };

    ($(#[$($item_attrs:tt)*])* struct $name:ident $(<$($generics:tt),+>)? { $($(#[$($attrs:tt)*])* $field:ident, $setter:ident [$bitpos:literal]: $ty:ty),* $(,)? }) => {
        $(#[$($item_attrs)*])*
        struct $name $(<$($generics),+>)? {
            /// Bitset of fields which have been set, using [`StateTableFieldMask`].
            fieldset: u16,

            $($(#[$($attrs)*])* $field: $ty,)*
        }

        impl $(<$($generics),+>)? $name $(<$($generics),+>)? {
            $(
                state_table_fields!(#getter $field, $field, 1 << $bitpos, $ty);
                state_table_fields!(#setter $setter, $field, 1 << $bitpos, $ty);
            )*
        }
    };
}

state_table_fields! {
    #[derive(Clone, Debug, Default)]
    struct GlobalState {
        /// Specifies the current usage page.
        ///
        /// Any usage which is 16 bits or less is interpreted as an usage ID and is concatenated with
        /// the usage page, to form a 32 bit usage.
        ///
        /// Assumption: Usage page is at most 16-bits, as it can be concatenated with a usage ID of up
        /// to 16-bits. This means that a 24-bit usage page with an 8-bit usage ID is not possible.
        usage_page, set_usage_page [0]: u16,
        /// The minimum value that a variable or array item will report.
        logical_minimum, set_logical_minimum [1]: u32,
        /// The maximum value that a variable or array item will report.
        logical_maximum, set_logical_maximum [2]: u32,
        /// Minimum value for the physical extent of a variable item.
        physical_minimum, set_physical_minimum [3]: u32,
        /// Maximum value for the physical extent of a variable item.
        physical_maximum, set_physical_maximum [4]: u32,
        /// Value of the exponent in base 10.
        unit_exponent, set_unit_exponent [5]: u32,
        /// Unit values.
        ///
        /// A collection of 8 nibbles, used to compose a unit.
        unit, set_unit [6]: u32,
        /// Number of bits in report fields.
        report_size, set_report_size [7]: u32,
        /// If provided, all device reports will be prefixed with this report ID. Report ID 0 is
        /// reserved and cannot be used.
        ///
        /// Assumption: Report ID can only be one byte, "all data reports for the device are preceded by
        /// a single byte ID field."
        report_id, set_report_id [8]: u8,
        /// Number of data fields for the item.
        report_count, set_report_count [9]: u32,
    }
}

state_table_fields! {
    /// State which will be cleared after each `Main` item.
    #[derive(Clone, Debug, Default)]
    struct LocalState {
        usage, set_usage [0]: u32,
        usage_minimum, set_usage_minimum [1]: u32,
        usage_maximum, set_usage_maximum [2]: u32,
        designator_index, set_designator_index [3]: u32,
        designator_minimum, set_designator_minimum [4]: u32,
        designator_maximum, set_designator_maximum [5]: u32,
        string_index, set_string_index [6]: u32,
        string_minimum, set_string_minimum [7]: u32,
        string_maximum, set_string_maximum [8]: u32,
        delimiter, set_delimiter [9]: u32,

        usage_start, set_usage_start [10]: usize,
        usage_size_hint, set_usage_size_hint [11]: usize,

        last_usage_value, set_last_usage_value [12]: u32,
    }
}

impl LocalState {
    fn create_field(self, state: &GlobalState, offset: usize) -> HidField {
        HidField {
            report_size: state.report_size(),
            report_count: state.report_count(),
            logical: if let (Some(min), Some(max)) =
                (state.logical_minimum(), state.logical_maximum())
            {
                Some(MinMax::new(min, max))
            } else {
                None
            },
            physical: if let (Some(min), Some(max)) =
                (state.physical_minimum(), state.physical_maximum())
            {
                Some(MinMax::new(min, max))
            } else {
                None
            },
            unit_exponent: state.unit_exponent(),
            unit: state.unit(),
            usage: self
                .usage_start()
                .map(|start| {
                    FieldUsages::new(
                        state.usage_page().unwrap_or(0),
                        start..offset,
                        self.usage_size_hint().unwrap_or(0),
                    )
                })
                .unwrap_or_default(),

            // TODO: These need to be modelled properly.
            designator: MinMaxIndex::default(),
            string: MinMaxIndex::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReportType {
    Input,
    Output,
    Feature,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MinMax<T> {
    pub min: T,
    pub max: T,
}
impl<T> MinMax<T> {
    pub fn new(min: T, max: T) -> Self {
        Self { min, max }
    }
}

#[derive(Clone, Copy, Debug, Default, Deref, DerefMut)]
struct MinMaxIndex<T> {
    #[deref]
    #[deref_mut]
    min_max: MinMax<T>,
    pub index: T,
}
impl<T> MinMaxIndex<T> {
    pub fn new(min: T, max: T, index: T) -> Self {
        Self {
            min_max: MinMax::new(min, max),
            index,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct HidField {
    /// Size of this field in bits.
    pub report_size: Option<u32>,
    /// Number of times this field appears in the report.
    pub report_count: Option<u32>,

    pub logical: Option<MinMax<u32>>,
    pub physical: Option<MinMax<u32>>,
    pub unit_exponent: Option<u32>,
    pub unit: Option<u32>,

    pub usage: FieldUsages,
    pub designator: MinMaxIndex<u32>,
    pub string: MinMaxIndex<u32>,
}

#[derive(Clone, Debug, Default)]
struct FieldUsages {
    usage_page: u16,
    descriptor_range: Range<usize>,
    size_hint: usize,
}
impl FieldUsages {
    pub fn new(usage_page: u16, descriptor_range: Range<usize>, size_hint: usize) -> Self {
        Self {
            usage_page,
            descriptor_range,
            size_hint,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.size_hint == 0
    }

    pub fn iter<'r>(&self, descriptor: &'r [u8]) -> FieldUsagesIter<'r> {
        FieldUsagesIter {
            partial_descriptor: &descriptor[self.descriptor_range.clone()],
            state: FieldUsagesIterState::new(self.usage_page),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldUsageValue {
    Value(u32),
    Range(u32, u32),
}

struct FieldUsagesIterState {
    usage_page: u16,
    usage_min: Option<u32>,
    usage_max: Option<u32>,
}
impl FieldUsagesIterState {
    fn new(usage_page: u16) -> Self {
        Self {
            usage_page,
            usage_min: None,
            usage_max: None,
        }
    }

    fn process_usage_value(&self, mut usage: u32, bit_width: usize) -> u32 {
        if bit_width <= 16 {
            usage |= (self.usage_page as u32) << 16;
        }

        usage
    }
}
struct FieldUsagesIter<'r> {
    partial_descriptor: &'r [u8],
    state: FieldUsagesIterState,
}
impl<'r> Iterator for FieldUsagesIter<'r> {
    type Item = FieldUsageValue;

    fn next(&mut self) -> Option<Self::Item> {
        struct Visitor<'s> {
            item: Option<FieldUsageValue>,
            state: &'s mut FieldUsagesIterState,
        }
        impl<'s> ItemVisitor<'_> for Visitor<'s> {
            fn visit_usage(&mut self, usage: u32, bit_width: usize) {
                self.item = Some(FieldUsageValue::Value(
                    self.state.process_usage_value(usage, bit_width),
                ));
            }

            fn visit_usage_minimum(&mut self, usage_minimum: u32, bit_width: usize) {
                self.state.usage_min =
                    Some(self.state.process_usage_value(usage_minimum, bit_width));
            }

            fn visit_usage_maximum(&mut self, usage_maximum: u32, bit_width: usize) {
                self.state.usage_max =
                    Some(self.state.process_usage_value(usage_maximum, bit_width));
            }

            fn visit_usage_page(&mut self, usage_page: u16) {
                self.state.usage_page = usage_page;
            }
        }

        let mut visitor = Visitor {
            item: None,
            state: &mut self.state,
        };
        loop {
            self.partial_descriptor =
                visit_next_report_item(self.partial_descriptor, &mut visitor).unwrap_or_default();

            if let Some(item) = visitor.item.take() {
                return Some(item);
            }

            if self.partial_descriptor.is_empty() {
                break;
            }
        }

        // Only the last min/max combo wins, after all other items have been emitted.
        if let (Some(min), Some(max)) = (
            visitor.state.usage_min.take(),
            visitor.state.usage_max.take(),
        ) {
            return Some(FieldUsageValue::Range(min, max));
        }

        None
    }
}

#[cfg_attr(test, mockall::automock)]
trait DescriptorVisitor {
    fn visit_report_start(&mut self, report_id: Option<u8>, report_type: ReportType) {
        let _ = report_id;
        let _ = report_type;
    }

    fn visit_field(&mut self, field: HidField, parts: ItemParts) {
        let _ = field;
        let _ = parts;
    }

    fn visit_collection_start(
        &mut self,
        collection_type: CollectionType,
        usage_page: Option<u16>,
        usage: Option<u32>,
    ) {
        let _ = collection_type;
        let _ = usage_page;
        let _ = usage;
    }

    fn visit_collection_end(&mut self) {}
}

#[derive(Debug)]
struct DescriptorParser<'v, V> {
    visitor: &'v mut V,
    offset: usize,
    global_state: [Option<GlobalState>; 4],
    local_state: LocalState,
    last_field_type: Option<(Option<u8>, ReportType)>,
}

impl<'v, V> DescriptorParser<'v, V>
where
    V: DescriptorVisitor,
{
    pub fn new(visitor: &'v mut V) -> Self {
        Self {
            visitor,
            offset: 0,
            global_state: [const { None }; 4],
            local_state: LocalState::default(),
            last_field_type: None,
        }
    }

    fn global_state_index(&self) -> usize {
        self.global_state
            .iter()
            .enumerate()
            .rev()
            .find(|(_, state)| state.is_some())
            .map(|(index, _)| index)
            .unwrap_or(0)
    }

    fn global_state(&mut self) -> &mut GlobalState {
        self.global_state[self.global_state_index()].get_or_insert_default()
    }

    /// If this is the first encounter of this report type (or report ID), call
    /// [`DescriptorVisitor::visit_report_start`].
    fn try_visit_report_start(&mut self, report_type: ReportType) {
        let state = self.global_state();
        let report_id = state.report_id();

        if let Some(last_field_type) = self.last_field_type
            && last_field_type == (report_id, report_type)
        {
            return;
        }

        self.last_field_type = Some((report_id, report_type));
        self.visitor.visit_report_start(report_id, report_type);
    }

    fn build_field(&mut self) -> HidField {
        let local_state = std::mem::take(&mut self.local_state);
        let offset = self.offset;
        let global_state = &*self.global_state();
        local_state.create_field(global_state, offset)
    }
}

impl<'v, V> ItemVisitor<'_> for DescriptorParser<'v, V>
where
    V: DescriptorVisitor,
{
    fn visit_item(&mut self, item_tag: ItemTag, item_size: usize) {
        if self.local_state.usage_start().is_none()
            && matches!(
                *item_tag,
                ItemTagMask::Usage | ItemTagMask::UsageMinimum | ItemTagMask::UsageMaximum
            )
        {
            self.local_state.set_usage_start(self.offset);
        }

        self.offset += item_size;
    }

    fn visit_input(&mut self, parts: ItemParts) {
        self.try_visit_report_start(ReportType::Input);
        let field = self.build_field();
        self.visitor.visit_field(field, parts);
    }
    fn visit_output(&mut self, parts: ItemParts) {
        self.try_visit_report_start(ReportType::Output);
        let field = self.build_field();
        self.visitor.visit_field(field, parts);
    }
    fn visit_feature(&mut self, parts: ItemParts) {
        self.try_visit_report_start(ReportType::Feature);
        let field = self.build_field();
        self.visitor.visit_field(field, parts);
    }
    fn visit_collection(&mut self, collection_type: CollectionType) {
        let state = self.global_state();
        let usage_page = state.usage_page();
        self.visitor.visit_collection_start(
            collection_type,
            usage_page,
            self.local_state.last_usage_value(),
        );
        self.build_field();
    }
    fn visit_end_collection(&mut self) {
        self.visitor.visit_collection_end();
        self.build_field();
    }

    fn visit_usage_page(&mut self, usage_page: u16) {
        self.global_state().set_usage_page(usage_page);
    }
    fn visit_logical_minimum(&mut self, logical_minimum: u32) {
        self.global_state().set_logical_minimum(logical_minimum);
    }
    fn visit_logical_maximum(&mut self, logical_maximum: u32) {
        self.global_state().set_logical_maximum(logical_maximum);
    }
    fn visit_physical_minimum(&mut self, physical_minimum: u32) {
        self.global_state().set_physical_minimum(physical_minimum);
    }
    fn visit_physical_maximum(&mut self, physical_maximum: u32) {
        self.global_state().set_physical_maximum(physical_maximum);
    }
    fn visit_unit_exponent(&mut self, unit_exponent: u32) {
        self.global_state().set_unit_exponent(unit_exponent);
    }
    fn visit_unit(&mut self, unit: u32) {
        self.global_state().set_unit(unit);
    }
    fn visit_report_size(&mut self, report_size: u32) {
        self.global_state().set_report_size(report_size);
    }
    fn visit_report_id(&mut self, report_id: u8) {
        self.global_state().set_report_id(report_id);
    }
    fn visit_report_count(&mut self, report_count: u32) {
        self.global_state().set_report_count(report_count);
    }
    fn visit_push(&mut self) {
        let index = self.global_state_index();
        assert!(
            index + 1 < self.global_state.len(),
            "stack must fit new state"
        );
        self.global_state[index + 1] = self.global_state[index].clone();
    }
    fn visit_pop(&mut self) {
        self.global_state[self.global_state_index()] = None;
    }

    fn visit_usage(&mut self, usage: u32, _bit_width: usize) {
        self.local_state.set_last_usage_value(usage);
    }
    fn visit_designator_index(&mut self, designator_index: u32) {
        self.local_state.set_designator_index(designator_index);
    }
    fn visit_designator_minimum(&mut self, designator_minimum: u32) {
        self.local_state.set_designator_minimum(designator_minimum);
    }
    fn visit_designator_maximum(&mut self, designator_maximum: u32) {
        self.local_state.set_designator_maximum(designator_maximum);
    }
    fn visit_string_index(&mut self, string_index: u32) {
        self.local_state.set_string_index(string_index);
    }
    fn visit_string_minimum(&mut self, string_minimum: u32) {
        self.local_state.set_string_minimum(string_minimum);
    }
    fn visit_string_maximum(&mut self, string_maximum: u32) {
        self.local_state.set_string_maximum(string_maximum);
    }
    fn visit_delimiter(&mut self, delimiter: u32) {
        let _ = delimiter;
        unimplemented!("delimiters not handled");
    }
}

fn parse_report_descriptor(descriptor: &[u8], visitor: &mut impl DescriptorVisitor) {
    parse_report_items(descriptor, &mut DescriptorParser::new(visitor));
}

#[cfg(test)]
mod test {
    use super::*;

    use mockall::{predicate::*, *};
    use rstest::rstest;

    #[rstest]
    #[case::physical(CollectionType::Physical, 0x00)]
    #[case::application(CollectionType::Application, 0x01)]
    #[case::logical(CollectionType::Logical, 0x02)]
    #[case::report(CollectionType::Report, 0x03)]
    #[case::named_array(CollectionType::NamedArray, 0x04)]
    #[case::usage_switch(CollectionType::UsageSwitch, 0x05)]
    #[case::usage_modifier(CollectionType::UsageModifier, 0x06)]
    #[case::reserved(CollectionType::Reserved(0x5B), 0x5B)]
    #[case::vendor(CollectionType::Vendor(0xDE), 0xDE)]
    fn simple_collection(#[case] collection_type: CollectionType, #[case] value: u8) {
        let mut visitor = MockDescriptorVisitor::new();

        let mut seq = Sequence::new();
        visitor
            .expect_visit_collection_start()
            .once()
            .with(eq(collection_type), eq(None), eq(None))
            .return_const(())
            .in_sequence(&mut seq);
        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        #[rustfmt::skip]
        parse_report_descriptor(
            &[
                0xA1, value, // Collection start
                0xC0,        // Collection end
            ],
            &mut visitor,
        );
    }

    #[test]
    fn field_usages() {
        #[rustfmt::skip]
        let descriptor = &[
            0x09, 0xAB,       // Usage
            0x09, 0xCD,       // Usage
            0x0A, 0xAD, 0xDE, // Usage (two-byte)
        ];

        let usages = FieldUsages {
            usage_page: 0,
            descriptor_range: 0..descriptor.len(),
            size_hint: 3,
        };

        let mut iter = usages.iter(descriptor);
        assert_eq!(iter.next().unwrap(), FieldUsageValue::Value(0xAB));
        assert_eq!(iter.next().unwrap(), FieldUsageValue::Value(0xCD));
        assert_eq!(iter.next().unwrap(), FieldUsageValue::Value(0xDEAD));
        assert!(iter.next().is_none());
    }

    #[test]
    fn field_usages_min_max() {
        let descriptor = &[
            // First min/max will be overwritten by later occurances.
            0x19, 0x99, // Usage min
            0x29, 0xAA, // Usage max
            0x19, 0xBE, // Usage min
            0x29, 0xEF, // Usage max
        ];

        let usages = FieldUsages {
            usage_page: 0,
            descriptor_range: 0..descriptor.len(),
            size_hint: 3,
        };

        let mut iter = usages.iter(descriptor);
        assert_eq!(iter.next().unwrap(), FieldUsageValue::Range(0xBE, 0xEF));
        assert!(iter.next().is_none());
    }

    #[test]
    fn descriptor_6kro() {
        let mut visitor = MockDescriptorVisitor::new();

        let descriptor: &[u8] = &[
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

        let mut seq = Sequence::new();
        visitor
            .expect_visit_collection_start()
            .once()
            .with(
                eq(CollectionType::Application),
                eq(Some(0x01)),
                eq(Some(0x06)),
            )
            .return_const(())
            .in_sequence(&mut seq);
        visitor
            .expect_visit_report_start()
            .with(eq(None), eq(ReportType::Input))
            .return_const(())
            .in_sequence(&mut seq);

        // Field 1 (modifier keys)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.logical.unwrap() == MinMax { min: 0, max: 1 }
                    && field.usage.iter(descriptor).collect::<Vec<_>>()
                        == [FieldUsageValue::Range(0x0700E0, 0x0700E7)]
                    && field.report_size.unwrap() == 1
                    && field.report_count.unwrap() == 8
                    && parts.data()
                    && parts.variable()
                    && parts.absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);
        // Field 2 (padding)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.usage.is_empty()
                    && field.report_size.unwrap() == 8
                    && field.report_count.unwrap() == 1
                    && parts.constant()
            })
            .return_const(())
            .in_sequence(&mut seq);
        // Field 3 (key presses)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.logical.unwrap() == MinMax { min: 0, max: 0x65 }
                    && field.usage.iter(descriptor).collect::<Vec<_>>()
                        == [FieldUsageValue::Range(0x070000, 0x070065)]
                    && field.report_size.unwrap() == 8
                    && field.report_count.unwrap() == 6
                    && parts.data()
                    && parts.array()
                    && parts.absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);

        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        parse_report_descriptor(descriptor, &mut visitor);
    }

    #[test]
    fn descriptor_nkro() {
        let mut visitor = MockDescriptorVisitor::new();

        let descriptor: &[u8] = &[
            0x05, 0x01, // Usage page (generic desktop)
            0x09, 0x06, // Usage (keyboard)
            0xA1, 0x01, // Collection (application)
            // Field 1 (modifiers):
            0x05, 0x07, // Usage Page (Keyboard/Keypad)
            0x19, 0xE0, // Usage Minimum (Left Control)
            0x29, 0xE7, // Usage Maximum (Right GUI)
            0x15, 0x00, // Logical Minimum (0)
            0x25, 0x01, // Logical Maximum (1)
            0x75, 0x01, // Report Size (1)
            0x95, 0x08, // Report Count (8)
            0x81, 0x02, // Input (Data, Variable, Absolute) ; 8 modifier bits
            // Field 2 (key mask):
            0x05, 0x07, // Usage Page (Keyboard/Keypad)
            0x19, 0x00, // Usage Minimum (0x00)
            0x29, 0xEF, // Usage Maximum (0xEF)
            0x15, 0x00, // Logical Minimum (0)
            0x25, 0x01, // Logical Maximum (1)
            0x75, 0x01, // Report Size (1)
            0x95, 0xF0, // Report Count (240)
            0x81, 0x02, // Input (Data, Variable, Absolute)
            0xC0, // End collection
        ];

        let mut seq = Sequence::new();
        visitor
            .expect_visit_collection_start()
            .once()
            .with(
                eq(CollectionType::Application),
                eq(Some(0x01)),
                eq(Some(0x06)),
            )
            .return_const(())
            .in_sequence(&mut seq);
        visitor
            .expect_visit_report_start()
            .with(eq(None), eq(ReportType::Input))
            .return_const(())
            .in_sequence(&mut seq);

        // Field 1 (modifier keys)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.logical.unwrap() == MinMax { min: 0, max: 1 }
                    && field.usage.iter(descriptor).collect::<Vec<_>>()
                        == [FieldUsageValue::Range(0x0700E0, 0x0700E7)]
                    && field.report_size.unwrap() == 1
                    && field.report_count.unwrap() == 8
                    && parts.data()
                    && parts.variable()
                    && parts.absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);
        // Field 2 (key mask)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.logical.unwrap() == MinMax { min: 0, max: 1 }
                    && field.usage.iter(descriptor).collect::<Vec<_>>()
                        == [FieldUsageValue::Range(0x070000, 0x0700EF)]
                    && field.report_size.unwrap() == 1
                    && field.report_count.unwrap() == 240
                    && parts.data()
                    && parts.variable()
                    && parts.absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);

        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        parse_report_descriptor(descriptor, &mut visitor);
    }
}
