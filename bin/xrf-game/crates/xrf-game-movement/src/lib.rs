#![doc = include_str!("../README.md")]

pub(crate) mod camera;
pub(crate) mod character_body;
pub(crate) mod collision;
pub(crate) mod event;
pub(crate) mod fall;
pub(crate) mod floor;
pub(crate) mod input;
pub(crate) mod knockback;
pub(crate) mod ladder;
pub(crate) mod mode;
pub(crate) mod movement;
pub(crate) mod movement_config;
pub(crate) mod movement_context;
pub(crate) mod movement_error;
pub(crate) mod mover;

#[cfg(test)]
mod tests;

pub use crate::camera::movement_camera::MovementCamera;
pub use crate::character_body::CharacterBody;
pub use crate::collision::collision_material::CollisionMaterial;
pub use crate::collision::collision_materials::CollisionMaterials;
pub use crate::event::movement_crash::MovementCrash;
pub use crate::event::movement_event::MovementEvent;
pub use crate::event::movement_jump::MovementJump;
pub use crate::event::movement_landing::MovementLanding;
pub use crate::event::movement_step::MovementStep;
pub use crate::event::mover_event::MoverEvent;
pub use crate::fall::leap::Leap;
pub use crate::floor::nav_floor::NavFloor;
pub use crate::floor::nav_floor_location::NavFloorLocation;
pub use crate::input::movement_input::MovementInput;
pub use crate::input::movement_sprint::MovementSprint;
pub use crate::knockback::knockback::Knockback;
pub use crate::knockback::knockback_context::KnockbackContext;
pub use crate::ladder::ladder_climb::LadderClimb;
pub use crate::ladder::movement_ladder::MovementLadder;
pub use crate::ladder::walk_ladder::WalkLadder;
pub use crate::mode::fly_mode::FlyMode;
pub use crate::mode::movement_footing::MovementFooting;
pub use crate::mode::movement_mode::MovementMode;
pub use crate::mode::movement_modes::MovementModes;
pub use crate::mode::walk_mode::WalkMode;
pub use crate::mode::walk_pace::WalkPace;
pub use crate::mode::walk_stance::WalkStance;
pub use crate::mode::walk_state::WalkState;
pub use crate::mode::walk_strides::WalkStrides;
pub use crate::movement::Movement;
pub use crate::movement_config::MovementConfig;
pub use crate::movement_context::MovementContext;
pub use crate::movement_error::MovementError;
pub use crate::mover::Mover;
