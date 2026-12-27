//! Values with lists and records in them: `{ bones = [head, neck], armor = 0.3 }`.
//!
//! Reading a config never produces them, since the engine reads every value as text. A reader of a format that allows
//! them parses the text of a field with [`LtxValue::parse`].

pub(crate) mod ltx_value;
pub(crate) mod ltx_value_field;
pub(crate) mod ltx_value_parser;

#[cfg(test)]
mod tests;

pub use crate::value::ltx_value::LtxValue;
pub use crate::value::ltx_value_field::LtxValueField;
pub(crate) use crate::value::ltx_value_parser::LtxValueParser;
