#![doc = include_str!("../README.md")]

pub(crate) mod faction;
pub(crate) mod scale;
pub(crate) mod species;
pub(crate) mod table;

#[cfg(test)]
mod tests;

pub use crate::faction::faction_definition::FactionDefinition;
pub use crate::faction::faction_id::FactionId;
pub use crate::faction::faction_kind::FactionKind;
pub use crate::scale::attitude::Attitude;
pub use crate::scale::relation_level::RelationLevel;
pub use crate::scale::relation_level_definition::RelationLevelDefinition;
pub use crate::scale::relation_scale_definition::RelationScaleDefinition;
pub use crate::scale::relation_scale_kind::RelationScaleKind;
pub use crate::species::creature_species::CreatureSpecies;
pub use crate::species::species_definition::SpeciesDefinition;
pub use crate::species::species_id::SpeciesId;
pub use crate::species::species_kind::SpeciesKind;
pub use crate::table::relation::Relation;
pub use crate::table::relation_definitions::RelationDefinitions;
pub use crate::table::relation_pair::RelationPair;
pub use crate::table::relation_source::RelationSource;
pub use crate::table::relation_table::RelationTable;
pub use crate::table::relations::Relations;
