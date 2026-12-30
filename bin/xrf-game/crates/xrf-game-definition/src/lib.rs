#![doc = include_str!("../README.md")]

pub(crate) mod issue;
pub(crate) mod load;
pub(crate) mod read;
pub(crate) mod schema;
pub(crate) mod source;
pub(crate) mod tree;
pub(crate) mod write;

#[cfg(test)]
mod tests;

// The derives expand to `::xrf_game_definition`, and this crate's tests use them too.
extern crate self as xrf_game_definition;

pub use xrf_game_definition_derive::{Definition, DefinitionChoice};

pub use crate::issue::definition_issue::DefinitionIssue;
pub use crate::issue::definition_issues::DefinitionIssues;
pub use crate::issue::definition_location::DefinitionLocation;
pub use crate::load::definition_kinds::DefinitionKinds;
pub use crate::load::definition_loader::DefinitionLoader;
pub use crate::load::definition_names::DefinitionNames;
pub use crate::read::definition_argument_issue::DefinitionArgumentIssue;
pub use crate::read::definition_arguments::DefinitionArguments;
pub use crate::read::definition_field::DefinitionField;
pub use crate::read::definition_field_issue::DefinitionFieldIssue;
pub use crate::read::definition_fields::DefinitionFields;
pub use crate::read::definition_item::DefinitionItem;
pub use crate::read::definition_named_values::DefinitionNamedValues;
pub use crate::read::definition_part::DefinitionPart;
pub use crate::read::definition_reader::DefinitionReader;
pub use crate::read::definition_reference::DefinitionReference;
pub use crate::read::definition_reference_map::DefinitionReferenceMap;
pub use crate::read::definition_type::DefinitionType;
pub use crate::read::definition_value::DefinitionValue;
pub use crate::schema::definition_bounds::DefinitionBounds;
pub use crate::schema::definition_choice::DefinitionChoice;
pub use crate::schema::definition_choice_value::DefinitionChoiceValue;
pub use crate::schema::definition_field_schema::DefinitionFieldSchema;
pub use crate::schema::definition_kind::DefinitionKind;
pub use crate::schema::definition_kind_schema::DefinitionKindSchema;
pub use crate::schema::definition_presence::DefinitionPresence;
pub use crate::schema::definition_schema::DefinitionSchema;
pub use crate::schema::definition_shape::DefinitionShape;
pub use crate::schema::definition_value_type::DefinitionValueType;
pub use crate::schema::definition_variant::DefinitionVariant;
pub use crate::schema::definition_variants::DefinitionVariants;
pub use crate::source::definition_layer::DefinitionLayer;
pub use crate::source::definition_source::DefinitionSource;
pub use crate::tree::definition_key::DefinitionKey;
pub use crate::write::definition_writer::DefinitionWriter;
pub use crate::write::written_definition::WrittenDefinition;
