use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::{Stamina, StaminaExertion};
use xrf_physics::PhysicsWorld;

use crate::camera::movement_heading::MovementHeading;
use crate::event::mover_event::MoverEvent;
use crate::input::movement_input_state::MovementInputState;
use crate::ladder::movement_ladder::MovementLadder;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;

/// One mover's step: the movers' settings, the creature and its mover row, what its controller asks (the held input,
/// which a step may turn a sprint off in, and the heading it faces), its stamina, whose latches it obeys, the physics
/// world and the level's ladders, the object registry, whose position of the creature it writes as a move or teleport,
/// the game's time factor, the event destination and the exertion it writes for stamina to spend.
pub struct MovementContext<'a> {
  pub config: &'a MovementConfig,
  pub id: ObjectId,
  pub mover: &'a mut Mover,
  pub input: &'a mut MovementInputState,
  /// Where the eye and the walk face: the controller's heading turned by any kick the view took.
  pub heading: MovementHeading,
  pub stamina: &'a Stamina,
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  pub objects: &'a mut ObjectRegistry,
  /// Game seconds a loop second.
  pub time_factor: f32,
  pub events: &'a mut Vec<MoverEvent>,
  pub exertion: &'a mut StaminaExertion,
}
