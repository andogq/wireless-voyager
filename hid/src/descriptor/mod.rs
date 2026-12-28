//! Report descriptors is made up of [`item`]s which provide information about the device. Items can
//! be grouped using a [`Collection`] in a meaningful way, such as to represent a mouse or
//! a keyboard. One or more main items are used to define each field, to make up the entire control.
//!
//! For more information see 6.2.2.
//!
//! [`Collection`]: ReportDescriptorItem::Collection

mod item;
mod parse;
mod state;
mod visitor;

use self::{item::*, parse::*, state::*};

pub use self::{
    item::MainItemParts,
    visitor::{DescriptorField, DescriptorVisitor, FieldUsage, FieldUsageValue, visit_descriptor},
};

/// A usage value, which is comprised of a usage page, and a usage ID. Access the usage value with
/// [`Self::value`].
///
/// To save space, the usage page can be omitted and provided contextually with the [`UsagePage`]
/// item.
///
/// [`UsagePage`]: ReportDescriptorItem::UsagePage
#[derive(Clone, Copy, Debug)]
pub enum UsageValue {
    /// A usage value without the usage page.
    Id(u16),
    /// A usage value encoding the usage ID, and the usage page.
    Extended(u32),
}
