#![doc = include_str!("../README.md")]

pub(crate) mod character;
pub(crate) mod jolt;
pub(crate) mod level;
pub(crate) mod world;

#[cfg(test)]
mod tests;

pub use crate::character::character_controller_id::CharacterControllerId;
pub use crate::character::character_controller_settings::CharacterControllerSettings;
pub use crate::character::character_controller_state::CharacterControllerState;
pub use crate::character::ground_state::GroundState;
pub use crate::level::level_ray_hit::LevelRayHit;
pub use crate::level::physics_level::PhysicsLevel;
pub use crate::world::physics_world::PhysicsWorld;
