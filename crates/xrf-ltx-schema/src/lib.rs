#![doc = include_str!("../README.md")]

pub(crate) mod check;
pub(crate) mod keyword;
pub(crate) mod model;
pub(crate) mod read;
pub(crate) mod rules;
pub(crate) mod value;
pub(crate) mod write;

#[cfg(test)]
mod tests;

pub use crate::check::ltx_schema_match::LtxSchemaMatch;
pub use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
pub use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;
pub use crate::model::ltx_schema::LtxSchema;
pub use crate::model::ltx_schema_field::LtxSchemaField;
pub use crate::model::ltx_schema_fields::LtxSchemaFields;
pub use crate::model::ltx_schema_pattern::LtxSchemaPattern;
pub use crate::model::ltx_schema_presence::LtxSchemaPresence;
pub use crate::model::ltx_schema_set::LtxSchemaSet;
pub use crate::read::ltx_schema_issue::LtxSchemaIssue;
pub use crate::read::ltx_schema_reader::LtxSchemaReader;
pub use crate::read::ltx_schema_reading::LtxSchemaReading;
pub use crate::rules::ltx_schema_defect::LtxSchemaDefect;
pub use crate::rules::ltx_schema_rules::LtxSchemaRules;
pub use crate::value::ltx_schema_bounds::LtxSchemaBounds;
pub use crate::value::ltx_schema_scalar::LtxSchemaScalar;
pub use crate::value::ltx_schema_tuple_item::LtxSchemaTupleItem;
pub use crate::value::ltx_schema_type::LtxSchemaType;
pub use crate::write::ltx_schema_writer::LtxSchemaWriter;
