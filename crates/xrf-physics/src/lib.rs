#![doc = include_str!("../README.md")]

pub(crate) mod character;
pub(crate) mod jolt;
pub(crate) mod level;
pub(crate) mod obstacle;
pub(crate) mod ragdoll;
pub(crate) mod rigid;
pub(crate) mod world;

#[cfg(test)]
mod tests;

pub use crate::character::character_controller_id::CharacterControllerId;
pub use crate::character::character_controller_settings::CharacterControllerSettings;
pub use crate::character::character_controller_state::CharacterControllerState;
pub use crate::character::ground_state::GroundState;
pub use crate::level::level_ray_hit::LevelRayHit;
pub use crate::level::physics_level::PhysicsLevel;
pub use crate::level::solid_sweep_hit::SolidSweepHit;
pub use crate::obstacle::obstacle_id::ObstacleId;
pub use crate::obstacle::obstacle_motion::ObstacleMotion;
pub use crate::obstacle::obstacle_part::ObstaclePart;
pub use crate::obstacle::obstacle_place::ObstaclePlace;
pub use crate::obstacle::obstacle_shape::ObstacleShape;
pub use crate::ragdoll::falling_ragdoll::FallingRagdoll;
pub use crate::ragdoll::joint_range::JointRange;
pub use crate::ragdoll::ragdoll_part::RagdollPart;
pub use crate::ragdoll::ragdoll_shape::RagdollShape;
pub use crate::rigid::falling_body::FallingBody;
pub use crate::rigid::rigid_body_state::RigidBodyState;
pub use crate::rigid::still_body::StillBody;
pub use crate::world::physics_world::PhysicsWorld;
