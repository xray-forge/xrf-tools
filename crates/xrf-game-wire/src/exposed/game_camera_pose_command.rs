use serde::{Deserialize, Serialize};

use crate::command::answer::command_answering::CommandAnswering;
use crate::command::command_availability::CommandAvailability;
use crate::command::command_declaration::CommandDeclaration;
use crate::{CommandAnswer, CommandArguments};

/// What `camera pose` takes: where the camera stands, the point it looks at, which camera, and whether the jump is
/// covered.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameCameraPoseArguments {
  /// Where the camera stands, x y z in metres in engine space
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "<x> <y> <z>"
  )]
  pub position: [f32; 3],
  /// The point it looks at, x y z in metres in engine space; as the view faces unless given
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "[<tx> <ty> <tz>]"
  )]
  pub target: Option<[f32; 3]>,
  /// The free camera stands there instead of the actor, which stands where it was: started where none flies, as
  /// `camera free on` starts it, and taken at once, while paused and in a replay too, sending the loop nothing.
  /// Streaming, the sound's listener and a pick follow it; A-Life's switch stays with the actor, so objects beyond its
  /// offline distance from the actor are not drawn; `camera free off` puts the view back on the actor. False unless
  /// given
  #[argument(keyword)]
  pub free: bool,
  /// The view black across the jump until the renderer reports the place drawn whole, at most 1 s, then fading back;
  /// drawn as a cut however short. False unless given
  #[argument(keyword)]
  pub fade: bool,
}

/// What `camera pose` answers beside its lines, the bridge's `game_pose` structured content: where the camera stood,
/// which, the tick that took the actor's pose and what the view follows. Answered when its lines are: the actor's
/// pose at the tick taking it, at once while paused and for the free camera.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandAnswer)]
pub struct GameCameraPoseAnswer {
  /// Where the camera stands, x y z in metres in engine space
  pub position: [f32; 3],
  /// The point it looks at, x y z in metres in engine space; null where it faces as the view faced
  pub target: Option<[f32; 3]>,
  /// Whether the free camera stands there rather than the actor
  pub free: bool,
  /// The tick that took the actor's pose, before that tick's step, to wait on with game_wait's `tick`; null for the
  /// free camera, taken at once, and while paused, where the next step takes it
  pub taken: Option<u64>,
  /// What the view follows once stood: `actor` or `free`
  pub view: String,
}

/// `camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]`, a verb of the camera group the bridge offers agents as its
/// `game_pose` tool: stands the actor, a recorded loop command answered at the tick taking it, or the free camera,
/// presentation's alone and answered at once. Declared here, in the protocol both sides link, so the bridge lists its
/// tool before any game runs; the game runs it.
pub struct GameCameraPoseCommand;

impl GameCameraPoseCommand {
  /// The farthest a pose's position or target stands from the origin on each axis, in metres.
  pub const MOST_COORDINATE: f32 = 100_000.0;
}

impl CommandDeclaration for GameCameraPoseCommand {
  const NAME: &'static str = "pose";
  const GROUP: Option<&'static str> = Some("camera");
  const ABOUT: &'static str = "stands the actor at x y z in metres in engine space, looking at the target or as the \
    view faces, as a recorded command answered at the tick taking it, at once while paused (taken once the game steps) \
    and refused in a replay, a walking actor moved there and stopped; with free, the free camera instead, at once, the \
    actor standing where it was; with fade, the view black across the jump until it is drawn whole, at most 1 s";
  const IS_EXPOSED: bool = true;
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameCameraPoseArguments;
}

impl CommandAnswering for GameCameraPoseCommand {
  type Answer = GameCameraPoseAnswer;
}
