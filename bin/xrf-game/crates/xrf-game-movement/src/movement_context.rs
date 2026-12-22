use xrf_game_contract::{MoveInput, MovementCapabilities, MovementHeading, StaminaExertion};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

use crate::character_body::CharacterBody;
use crate::event::mover_event::MoverEvent;
use crate::floor::nav_floor::NavFloor;
use crate::ladder::movement_ladder::MovementLadder;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;

/// One mover's step: the movers' settings, the creature with its mover row and the body of one moved by keys, what its
/// controller asks (keys or a velocity, which movement reads and never writes, and the heading it faces), what its body
/// may do, which it obeys, the character it falls as, the ground it moves on (the physics world and the level's
/// ladders, or the level's AI map), the object registry, whose place of the creature it writes as a move or teleport,
/// the game's time factor, the event destination and the exertion it writes for stamina to spend.
pub struct MovementContext<'a> {
  pub config: &'a MovementConfig,
  pub id: ObjectId,
  pub mover: &'a mut Mover,
  /// The creature's body; `None` for one walking on the AI map.
  pub body: Option<&'a mut CharacterBody>,
  pub input: &'a MoveInput,
  /// Where the body faces: the controller's heading turned by any kick the view took.
  pub heading: MovementHeading,
  pub capabilities: MovementCapabilities,
  /// The character it falls as; needed only where `Mover::needs_character`, and `None` for a body of no form, which
  /// never leaves the ground.
  pub character: Option<CharacterControllerSettings>,
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  /// The level's AI map; `None` for a level without one, whose creatures stand.
  pub floor: Option<&'a dyn NavFloor>,
  pub objects: &'a mut ObjectRegistry,
  /// Game seconds a loop second.
  pub time_factor: f32,
  pub events: &'a mut Vec<MoverEvent>,
  pub exertion: &'a mut StaminaExertion,
}
