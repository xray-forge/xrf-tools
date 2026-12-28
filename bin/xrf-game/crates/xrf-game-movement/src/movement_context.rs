use xrf_game_contract::{MoveInput, MovementCapabilities, MovementHeading, StaminaExertion};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_navigation_mesh::NavigationMesh;
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

use crate::character_body::CharacterBody;
use crate::event::mover_event::MoverEvent;
use crate::ladder::movement_ladder::MovementLadder;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;

/// Inputs of one mover's step and the rows, physics, registry, events and exertion it writes.
pub struct MovementContext<'a> {
  pub config: &'a MovementConfig,
  pub id: ObjectId,
  pub mover: &'a mut Mover,
  /// Body of the creature; `None` for one walking on the navigation mesh.
  pub body: Option<&'a mut CharacterBody>,
  pub input: &'a MoveInput,
  /// Direction the body faces: the controller's heading turned by any recoil of the view.
  pub heading: MovementHeading,
  pub capabilities: MovementCapabilities,
  /// Character the creature falls as; `None` for a body without a form, which never leaves the ground. Read only when
  /// [`Mover::needs_character`] holds.
  pub character: Option<CharacterControllerSettings>,
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  /// Navigation mesh of the level; `None` for a level without one, whose creatures stand still.
  pub navigation_mesh: Option<&'a NavigationMesh>,
  pub objects: &'a mut ObjectRegistry,
  /// Game seconds per loop second.
  pub time_factor: f32,
  pub events: &'a mut Vec<MoverEvent>,
  pub exertion: &'a mut StaminaExertion,
}
