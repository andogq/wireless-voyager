//! State used for parsing report descriptors.

macro_rules! state_table_fields {
    (#getter $vis:vis $getter:ident, $field:ident, $mask:expr, $ty:ty) => {
        #[doc = concat!("Get the value of [`Self::", stringify!($field), "`]. If it has not been set, [`None`] will be returned.")]
        #[allow(unused)]
        $vis fn $getter(&self) -> Option<$ty> {
            ((self.fieldset & $mask) != 0)
                .then_some(self.$field)
        }
    };

    (#setter $vis:vis $setter:ident, $field:ident, $mask:expr, $ty:ty) => {
        #[doc = concat!("Set the value of [`Self::", stringify!($field), "`].")]
        #[allow(unused)]
        $vis fn $setter(&mut self, value: $ty) {
            self.fieldset |= $mask;
            self.$field = value;
        }
    };

    ($(#[$($item_attrs:tt)*])* $vis:vis struct $name:ident $(<$($generics:tt),+>)? { $($(#[$($attrs:tt)*])* $field:ident, $setter:ident [$bitpos:literal]: $ty:ty),* $(,)? }) => {
        $(#[$($item_attrs)*])*
        $vis struct $name $(<$($generics),+>)? {
            /// Bitset of fields which have been set, using [`StateTableFieldMask`].
            fieldset: u16,

            $($(#[$($attrs)*])* $field: $ty,)*
        }

        impl $(<$($generics),+>)? $name $(<$($generics),+>)? {
            $(
                state_table_fields!(#getter $vis $field, $field, 1 << $bitpos, $ty);
                state_table_fields!(#setter $vis $setter, $field, 1 << $bitpos, $ty);
            )*
        }
    };
}

state_table_fields! {
    #[derive(Clone, Debug, Default)]
    pub struct GlobalState {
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
    pub struct LocalState {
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
