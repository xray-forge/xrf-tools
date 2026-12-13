#![doc = include_str!("../README.md")]

mod setting_bounds;
mod setting_field;
mod setting_kind;
mod setting_node;
mod setting_number;
mod setting_schema;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_setting_schema`, which this crate's own tests derive under too.
#[cfg(test)]
extern crate self as xrf_setting_schema;

#[doc(hidden)]
pub use setting_bounds::SettingBounds;
pub use setting_field::SettingField;
pub use setting_kind::SettingKind;
pub use setting_node::SettingNode;
pub use setting_number::SettingNumber;
pub use setting_schema::SettingSchema;
pub use xrf_setting_schema_derive::SettingSchema;
