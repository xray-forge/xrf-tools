#![doc = include_str!("../README.md")]

pub(crate) mod attribute;
pub(crate) mod creature;
pub(crate) mod modifier;
pub(crate) mod source;

#[cfg(test)]
mod tests;

pub use crate::attribute::attribute_base::AttributeBase;
pub use crate::attribute::attribute_definition::AttributeDefinition;
pub use crate::attribute::attribute_error::AttributeError;
pub use crate::attribute::attribute_id::AttributeId;
pub use crate::attribute::attribute_name::AttributeName;
pub use crate::attribute::attribute_range::AttributeRange;
pub use crate::attribute::attribute_registry::AttributeRegistry;
pub use crate::creature::attribute_values::AttributeValues;
pub use crate::creature::creature_attribute_change::CreatureAttributeChange;
pub use crate::creature::creature_attributes::CreatureAttributes;
pub use crate::creature::stored_attribute::StoredAttribute;
pub use crate::modifier::attribute_aggregate::AttributeAggregate;
pub use crate::modifier::attribute_modifier::AttributeModifier;
pub use crate::modifier::attribute_modifier_definition::AttributeModifierDefinition;
pub use crate::modifier::modifier_operation::ModifierOperation;
pub use crate::source::attribute_source::AttributeSource;
pub use crate::source::attribute_sources::AttributeSources;
pub use crate::source::sourced_modifier::SourcedModifier;
