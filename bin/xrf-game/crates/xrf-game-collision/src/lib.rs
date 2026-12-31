#![doc = include_str!("../README.md")]

pub(crate) mod creature;
pub(crate) mod obstacle;
pub(crate) mod rigid;
pub(crate) mod shell;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::creature::creature_bodies::CreatureBodies;
pub use crate::creature::creature_body_definition::CreatureBodyDefinition;
pub use crate::creature::creature_body_kind::CreatureBodyKind;
pub use crate::creature::creature_shape::CreatureShape;
pub use crate::creature::creature_shapes::CreatureShapes;
pub use crate::obstacle::obstacle_entry::ObstacleEntry;
pub use crate::obstacle::obstacle_form::ObstacleForm;
pub use crate::obstacle::obstacles::Obstacles;
pub use crate::obstacle::obstacles_context::ObstaclesContext;
pub use crate::rigid::rigid_bodies::RigidBodies;
pub use crate::rigid::rigid_bodies_context::RigidBodiesContext;
pub use crate::rigid::rigid_body::RigidBody;
pub use crate::rigid::rigid_body_toss::RigidBodyToss;
pub use crate::shell::shell_cache::ShellCache;
pub use crate::shell::shell_parts::ShellParts;
pub use crate::shell::shell_source::ShellSource;
