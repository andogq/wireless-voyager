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

mod descriptor;
mod report;

mod storage;
