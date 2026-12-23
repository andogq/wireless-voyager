//! Utilities to operate on HID descriptors and reports.
//!
//! # Terminology
//!
//! - **Collection:** identifies a relationship between two or more data (`Input`, `Output`,
//!   `Feature`).
//!
//! - **Report descriptor:** provides a description of the data provided by each control in
//!   a device.
//! - **Item:** A component of a report descriptor, which will at least contain the type, tag, and
//!   size.

use derive_more::{Deref, DerefMut};

use crate::descriptor::*;

mod descriptor;

mod parser;
mod storage;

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
    fn create_field(&self, state: &GlobalState, main_item_start: usize) -> HidField {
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
            usage: FieldUsages::new(main_item_start, self.usage_size_hint().unwrap_or(0)),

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
    /// Number of items after which these usages begin.
    offset: usize,
    /// Number of usage items which will be encountered.
    ///
    /// Note: This will not necessarily be the total number of `Usage` items, as min/max are
    /// individually counted.
    size_hint: usize,
}
impl FieldUsages {
    pub fn new(offset: usize, size_hint: usize) -> Self {
        Self { offset, size_hint }
    }

    pub fn is_empty(&self) -> bool {
        self.size_hint == 0
    }

    pub fn iter(&self, descriptor: &[u8]) -> impl Iterator<Item = FieldUsageValue> {
        use ReportDescriptorItem::*;

        enum Output {
            /// Nothing to output.
            None,
            /// A usage item.
            Usage(u32),
            /// A main item.
            Main(Option<(u32, u32)>),
        }

        parse_report_descriptor(descriptor)
            .map({
                let mut usage_page = 0;
                let mut usage_min = None::<UsageValue>;
                let mut usage_max = None::<UsageValue>;

                move |item| {
                    // Emit min/max range.
                    if item.is_main_item() {
                        return Output::Main(
                            if let (Some(min), Some(max)) = (usage_min.take(), usage_max.take()) {
                                Some((min.value(usage_page), max.value(usage_page)))
                            } else {
                                None
                            },
                        );
                    }

                    match item {
                        // Capture state.
                        UsagePage(page) => usage_page = page,
                        UsageMinimum(minimum) => usage_min = Some(minimum),
                        UsageMaximum(maximum) => usage_max = Some(maximum),
                        // Emit usage value.
                        Usage(usage) => {
                            return Output::Usage(usage.value(usage_page));
                        }
                        _ => {}
                    }

                    Output::None
                }
            })
            // Skip over preceeding items.
            .skip(self.offset)
            .take_while({
                let mut main_encountered = false;
                move |item| {
                    if main_encountered {
                        return false;
                    }

                    if matches!(item, Output::Main(_)) {
                        main_encountered = true;
                    }

                    true
                }
            })
            .filter_map(|item| match item {
                Output::Usage(usage) => Some(FieldUsageValue::Value(usage)),
                Output::Main(Some((min, max))) => Some(FieldUsageValue::Range(min, max)),
                _ => None,
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldUsageValue {
    Value(u32),
    Range(u32, u32),
}

#[cfg_attr(test, mockall::automock)]
trait DescriptorVisitor {
    fn visit_report_start(&mut self, report_id: Option<u8>, report_type: ReportType) {
        let _ = report_id;
        let _ = report_type;
    }

    fn visit_field(&mut self, field: HidField, parts: MainItemParts) {
        let _ = field;
        let _ = parts;
    }

    fn visit_collection_start(&mut self, collection_type: CollectionItemParts, usage: Option<u32>) {
        let _ = collection_type;
        let _ = usage;
    }

    fn visit_collection_end(&mut self) {}
}

pub fn visit_descriptor<V: DescriptorVisitor>(descriptor: &[u8], visitor: &mut V) {
    use ReportDescriptorItem::*;

    let mut global_state = [const { None::<GlobalState> }; 4];
    let mut local_state = LocalState::default();

    // Offset to the start of this current main item.
    let mut main_item_start = 0;
    let mut last_field_type = None;

    let mut try_visit_report_start =
        |state: &GlobalState, visitor: &mut V, report_type: ReportType| {
            let report_id = state.report_id();

            if let Some(last_field_type) = last_field_type
                && last_field_type == (report_id, report_type)
            {
                return;
            }

            last_field_type = Some((report_id, report_type));
            visitor.visit_report_start(report_id, report_type);
        };

    for (i, item) in parse_report_descriptor(descriptor).enumerate() {
        let current_state_index = global_state
            .iter()
            .enumerate()
            .rev()
            .find(|(_, state)| state.is_some())
            .map(|(i, _)| i)
            .unwrap_or(0);
        let current_state = global_state[current_state_index].get_or_insert_default();

        match item {
            Input(parts) => {
                try_visit_report_start(current_state, visitor, ReportType::Input);
                visitor.visit_field(
                    local_state.create_field(current_state, main_item_start),
                    parts,
                );
            }
            Output(parts) => {
                try_visit_report_start(current_state, visitor, ReportType::Output);
                visitor.visit_field(
                    local_state.create_field(current_state, main_item_start),
                    parts,
                );
            }
            Feature(parts) => {
                try_visit_report_start(current_state, visitor, ReportType::Feature);
                visitor.visit_field(
                    local_state.create_field(current_state, main_item_start),
                    parts,
                );
            }
            Collection(collection_type) => {
                visitor.visit_collection_start(collection_type, local_state.last_usage_value());
            }
            EndCollection => {
                visitor.visit_collection_end();
            }

            UsagePage(usage_page) => current_state.set_usage_page(usage_page),
            LogicalMinimum(logical_minimum) => current_state.set_logical_minimum(logical_minimum),
            LogicalMaximum(logical_maximum) => current_state.set_logical_maximum(logical_maximum),
            PhysicalMinimum(physical_minimum) => {
                current_state.set_physical_minimum(physical_minimum)
            }
            PhysicalMaximum(physical_maximum) => {
                current_state.set_physical_maximum(physical_maximum)
            }
            UnitExponent(unit_exponent) => current_state.set_unit_exponent(unit_exponent),
            Unit(unit) => current_state.set_unit(unit),
            ReportSize(report_size) => current_state.set_report_size(report_size),
            ReportId(report_id) => current_state.set_report_id(report_id),
            ReportCount(report_count) => current_state.set_report_count(report_count),
            Push => {
                global_state[current_state_index + 1] = Some(current_state.clone());
            }
            Pop => {
                global_state[current_state_index] = None;
            }

            Usage(usage) => {
                local_state
                    .set_last_usage_value(usage.value(current_state.usage_page().unwrap_or(0)));

                let size_hint = local_state.usage_size_hint().unwrap_or(0);
                local_state.set_usage_size_hint(size_hint + 1);
            }
            UsageMinimum(_) | UsageMaximum(_) => {
                let size_hint = local_state.usage_size_hint().unwrap_or(0);
                local_state.set_usage_size_hint(size_hint + 1);
            }
            DesignatorIndex(designator_index) => local_state.set_designator_index(designator_index),
            DesignatorMinimum(designator_minimum) => {
                local_state.set_designator_minimum(designator_minimum)
            }
            DesignatorMaximum(designator_maximum) => {
                local_state.set_designator_maximum(designator_maximum)
            }
            StringIndex(string_index) => local_state.set_string_index(string_index),
            StringMinimum(string_minimum) => local_state.set_string_minimum(string_minimum),
            StringMaximum(string_maximum) => local_state.set_string_maximum(string_maximum),
            Delimiter(_delimiter) => unimplemented!("delimiters not supported"),
        }

        if item.is_main_item() {
            // Mark the beginning of the next main item.
            main_item_start = i + 1;

            // Ensure local state is reset for next item.
            local_state = LocalState::default();
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use mockall::{predicate::*, *};
    use rstest::rstest;

    #[rstest]
    #[case::physical(CollectionItemParts::Physical, 0x00)]
    #[case::application(CollectionItemParts::Application, 0x01)]
    #[case::logical(CollectionItemParts::Logical, 0x02)]
    #[case::report(CollectionItemParts::Report, 0x03)]
    #[case::named_array(CollectionItemParts::NamedArray, 0x04)]
    #[case::usage_switch(CollectionItemParts::UsageSwitch, 0x05)]
    #[case::usage_modifier(CollectionItemParts::UsageModifier, 0x06)]
    #[case::reserved(CollectionItemParts::Reserved(0x5B), 0x5B)]
    #[case::vendor(CollectionItemParts::Vendor(0xDE), 0xDE)]
    fn simple_collection(#[case] collection_type: CollectionItemParts, #[case] value: u8) {
        let mut visitor = MockDescriptorVisitor::new();

        let mut seq = Sequence::new();
        visitor
            .expect_visit_collection_start()
            .once()
            .with(eq(collection_type), eq(None))
            .return_const(())
            .in_sequence(&mut seq);
        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        #[rustfmt::skip]
        visit_descriptor(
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
            offset: 0,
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
            0x81, 0x00, // Input (Data, Array, Absolute)
        ];

        let usages = FieldUsages {
            offset: 0,
            size_hint: 1,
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
            .with(eq(CollectionItemParts::Application), eq(Some(0x010006)))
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
                    && parts.is_data()
                    && parts.is_variable()
                    && parts.is_absolute()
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
                    && parts.is_constant()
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
                    && parts.is_data()
                    && parts.is_array()
                    && parts.is_absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);

        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        visit_descriptor(descriptor, &mut visitor);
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
            .with(eq(CollectionItemParts::Application), eq(Some(0x010006)))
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
                    && parts.is_data()
                    && parts.is_variable()
                    && parts.is_absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);
        // Field 2 (key mask)
        visitor
            .expect_visit_field()
            .once()
            .withf(|field, parts| {
                field.logical.unwrap() == MinMax { min: 0, max: 1 }
                    && dbg!(field.usage.iter(descriptor).collect::<Vec<_>>())
                        == [FieldUsageValue::Range(0x070000, 0x0700EF)]
                    && field.report_size.unwrap() == 1
                    && field.report_count.unwrap() == 240
                    && parts.is_data()
                    && parts.is_variable()
                    && parts.is_absolute()
            })
            .return_const(())
            .in_sequence(&mut seq);

        visitor
            .expect_visit_collection_end()
            .once()
            .return_const(())
            .in_sequence(&mut seq);

        visit_descriptor(descriptor, &mut visitor);
    }
}
