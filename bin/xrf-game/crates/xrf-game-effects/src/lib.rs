#![doc = include_str!("../README.md")]

pub(crate) mod active;
pub(crate) mod definition;
pub(crate) mod request;
pub(crate) mod system;

#[cfg(test)]
mod tests;

pub use crate::active::active_effect::ActiveEffect;
pub use crate::active::active_effects::ActiveEffects;
pub use crate::active::effect_end::EffectEnd;
pub use crate::active::effect_source::EffectSource;
pub use crate::definition::attribute_change::AttributeChange;
pub use crate::definition::attribute_change_definition::AttributeChangeDefinition;
pub use crate::definition::attribute_modifier_definition::AttributeModifierDefinition;
pub use crate::definition::effect::Effect;
pub use crate::definition::effect_clock::EffectClock;
pub use crate::definition::effect_definition::EffectDefinition;
pub use crate::definition::effect_definitions::EffectDefinitions;
pub use crate::definition::effect_duration::EffectDuration;
pub use crate::definition::effect_id::EffectId;
pub use crate::definition::effect_stacking::EffectStacking;
pub use crate::definition::stack_policy::StackPolicy;
pub use crate::request::effect_request::EffectRequest;
pub use crate::request::effect_requests::EffectRequests;
pub use crate::system::effect_application::EffectApplication;
pub use crate::system::effect_event::EffectEvent;
pub use crate::system::effect_event_kind::EffectEventKind;
pub use crate::system::effect_query::EffectQuery;
pub use crate::system::effect_time::EffectTime;
pub use crate::system::effects::Effects;
pub use crate::system::effects_context::EffectsContext;
