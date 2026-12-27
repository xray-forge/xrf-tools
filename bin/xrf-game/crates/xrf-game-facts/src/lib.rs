#![doc = include_str!("../README.md")]

pub(crate) mod definition;
pub(crate) mod value;
pub(crate) mod world;

#[cfg(test)]
mod tests;

pub use crate::definition::declared_fact::DeclaredFact;
pub use crate::definition::fact_definition::FactDefinition;
pub use crate::definition::fact_definitions::FactDefinitions;
pub use crate::definition::fact_id::FactId;
pub use crate::definition::fact_kind::FactKind;
pub use crate::value::fact_type::FactType;
pub use crate::value::fact_value::FactValue;
pub use crate::world::fact_error::FactError;
pub use crate::world::fact_values::FactValues;
pub use crate::world::world_facts::WorldFacts;
