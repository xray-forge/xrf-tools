#![doc = include_str!("../README.md")]

pub(crate) mod load;
pub(crate) mod read;
pub(crate) mod schema;
pub(crate) mod table;
pub(crate) mod write;

#[cfg(test)]
mod tests;

// The derives expand to `::xrf_game_definition`, and this crate's tests use them too.
extern crate self as xrf_game_definition;

pub use xrf_game_definition_derive::{Definition, DefinitionChoice};

pub use crate::load::definition_kinds::DefinitionKinds;
pub use crate::load::definition_loader::DefinitionLoader;
pub use crate::read::definition_argument_issue::DefinitionArgumentIssue;
pub use crate::read::definition_arguments::DefinitionArguments;
pub use crate::read::definition_field::DefinitionField;
pub use crate::read::definition_field_issue::DefinitionFieldIssue;
pub use crate::read::definition_fields::DefinitionFields;
pub use crate::read::definition_item::DefinitionItem;
pub use crate::read::definition_named_values::DefinitionNamedValues;
pub use crate::read::definition_part::DefinitionPart;
pub use crate::read::definition_read::DefinitionRead;
pub use crate::read::definition_reader::DefinitionReader;
pub use crate::read::definition_reference::DefinitionReference;
pub use crate::read::definition_reference_map::DefinitionReferenceMap;
pub use crate::read::definition_template::DefinitionTemplate;
pub use crate::read::definition_type::DefinitionType;
pub use crate::read::definition_value::DefinitionValue;
pub use crate::schema::definition_bounds::DefinitionBounds;
pub use crate::schema::definition_choice::DefinitionChoice;
pub use crate::schema::definition_choice_value::DefinitionChoiceValue;
pub use crate::schema::definition_field_schema::DefinitionFieldSchema;
pub use crate::schema::definition_kind::DefinitionKind;
pub use crate::schema::definition_kind_schema::DefinitionKindSchema;
pub use crate::schema::definition_number_type::DefinitionNumberType;
pub use crate::schema::definition_presence::DefinitionPresence;
pub use crate::schema::definition_schema::DefinitionSchema;
pub use crate::schema::definition_shape::DefinitionShape;
pub use crate::schema::definition_value_type::DefinitionValueType;
pub use crate::schema::definition_variant::DefinitionVariant;
pub use crate::schema::definition_variants::DefinitionVariants;
pub use crate::table::definition_id::DefinitionId;
pub use crate::table::definition_table::DefinitionTable;
pub use crate::write::definition_writer::DefinitionWriter;
pub use crate::write::written_definition::WrittenDefinition;
