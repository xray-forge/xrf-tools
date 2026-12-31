#![doc = include_str!("../README.md")]

pub(crate) mod combat;
pub(crate) mod definition;
pub(crate) mod intent;
pub(crate) mod movement;
pub(crate) mod sound;
pub(crate) mod view;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::combat::damage_type_id::DamageTypeId;
pub use crate::combat::hit::Hit;
pub use crate::combat::hit_request::HitRequest;
pub use crate::combat::projectile_launch::ProjectileLaunch;
pub use crate::combat::shot::Shot;
pub use crate::combat::shot_aim::ShotAim;
pub use crate::combat::strike::Strike;
pub use crate::combat::strike_hit::StrikeHit;
pub use crate::combat::strike_reach::StrikeReach;
pub use crate::combat::view_state::ViewState;
pub use crate::definition::body_zone_definition::BodyZoneDefinition;
pub use crate::definition::body_zone_kind::BodyZoneKind;
pub use crate::definition::body_zones::BodyZones;
pub use crate::definition::bone_group::BoneGroup;
pub use crate::definition::creature_type::CreatureType;
pub use crate::definition::creature_types::CreatureTypes;
pub use crate::definition::damage_type_kind::DamageTypeKind;
pub use crate::definition::damage_types::DamageTypes;
pub use crate::definition::effect_kind::EffectKind;
pub use crate::definition::entity_kind::EntityKind;
pub use crate::definition::entity_references::EntityReferences;
pub use crate::definition::item_kind::ItemKind;
pub use crate::definition::item_type::ItemType;
pub use crate::definition::item_types::ItemTypes;
pub use crate::definition::sound_definition_kind::SoundDefinitionKind;
pub use crate::intent::creature_intent::CreatureIntent;
pub use crate::intent::creature_requests::CreatureRequests;
pub use crate::intent::move_input::MoveInput;
pub use crate::intent::movement_action::MovementAction;
pub use crate::intent::movement_heading::MovementHeading;
pub use crate::intent::movement_input_kind::MovementInputKind;
pub use crate::intent::movement_input_state::MovementInputState;
pub use crate::intent::movement_lean::MovementLean;
pub use crate::intent::weapon_command::WeaponCommand;
pub use crate::movement::movement_capabilities::MovementCapabilities;
pub use crate::movement::stamina_activity::StaminaActivity;
pub use crate::movement::stamina_exertion::StaminaExertion;
pub use crate::sound::sound_cue::SoundCue;
pub use crate::sound::sound_kind::SoundKind;
pub use crate::sound::sound_reference::SoundReference;
pub use crate::view::player_lens::PlayerLens;
