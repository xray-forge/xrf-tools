#![doc = include_str!("../README.md")]

mod access;
mod setting_bounds;
mod setting_choice;
mod setting_field;
mod setting_kind;
mod setting_node;
mod setting_number;
mod setting_schema;
mod setting_section;
mod setting_words;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_setting_schema`, and this crate's tests use the derive.
#[cfg(test)]
extern crate self as xrf_setting_schema;

#[doc(hidden)]
pub use access::setting_access::SettingAccess;
pub use access::setting_entry::SettingEntry;
pub use access::setting_refusal::SettingRefusal;
pub use access::setting_scalar::SettingScalar;
pub use access::setting_value::SettingValue;
#[doc(hidden)]
pub use setting_bounds::SettingBounds;
pub use setting_choice::SettingChoice;
pub use setting_field::SettingField;
pub use setting_kind::SettingKind;
pub use setting_node::SettingNode;
pub use setting_number::SettingNumber;
pub use setting_schema::SettingSchema;
pub use setting_section::SettingSection;
pub use setting_words::SettingWords;
/// Map of a group's nodes, re-exported so the derive's user needs no dependency for it.
#[doc(hidden)]
pub use xrf_collections::BTreeMap;
pub use xrf_setting_schema_derive::SettingSchema;
