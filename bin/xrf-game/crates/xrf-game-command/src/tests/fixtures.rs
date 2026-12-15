use serde::{Deserialize, Serialize};

use crate::CommandArguments;
use crate::command_availability::CommandAvailability;
use crate::command_declaration::CommandDeclaration;
use crate::command_exposure::CommandExposure;
use crate::command_no_arguments::CommandNoArguments;

/// A pose as the console's `camera pose` takes it: two points, the second optional, and two keywords.
pub(super) struct Pose;

impl Pose {
  /// The farthest a coordinate may stand from the origin either way, in metres, as the bridge's pose takes it.
  pub(super) const MOST_COORDINATE: f32 = 100_000.0;
}

impl CommandDeclaration for Pose {
  const NAME: &'static str = "pose";
  const ABOUT: &'static str = "stands the actor at x y z in metres, looking at the target or as the view faces, as a \
    recorded command; with free, the free camera instead, the actor standing where it was; with fade, the view black \
    across the jump until it is drawn whole, at most 1 s; as the bridge's pose, to its bounds";
  const EXPOSURE: Option<CommandExposure> = Some(CommandExposure { call: "pose" });
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = PoseArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct PoseArguments {
  /// Where the camera stands
  #[argument(
    min = -Pose::MOST_COORDINATE,
    max = Pose::MOST_COORDINATE,
    usage = "<x> <y> <z>"
  )]
  pub(super) position: [f32; 3],
  /// The point it looks at
  #[argument(
    min = -Pose::MOST_COORDINATE,
    max = Pose::MOST_COORDINATE,
    usage = "[<tx> <ty> <tz>]"
  )]
  pub(super) target: Option<[f32; 3]>,
  /// Stand a free camera there,
  /// the actor left standing
  #[argument(keyword)]
  pub(super) free: bool,
  /// Cover the view across the jump
  #[argument(keyword)]
  pub(super) fade: bool,
}

/// `draw` as the console takes it: an optional choice, then an optional switch.
pub(super) struct Draw;

impl CommandDeclaration for Draw {
  const NAME: &'static str = "draw";
  const ABOUT: &'static str = "lists what the view can draw of A-Life and the level, with its colours; with a kind \
    draws it or stops, on or off as given";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = DrawArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct DrawArguments {
  /// What to draw
  #[argument(choice)]
  pub(super) kind: Option<DrawKind>,
  /// Whether to draw it; switched with none
  pub(super) switch: Option<bool>,
}

/// What `draw` draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DrawKind {
  Squads,
  Smarts,
  Switch,
  Graph,
  Volumes,
  Ladders,
}

/// `weather set`, a group's verb: a word of a list the host supplies and a keyword.
pub(super) struct WeatherSet;

impl CommandDeclaration for WeatherSet {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some("weather");
  const ABOUT: &'static str = "plays a weather cycle, fading over unless cut";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = WeatherSetArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct WeatherSetArguments {
  /// The cycle to play
  #[argument(supplied = "weather_cycles")]
  pub(super) cycle: String,
  /// Cut to it rather than fade
  #[argument(keyword)]
  pub(super) cut: bool,
}

/// `echo`: a bounded whole number and real, both optional, then the rest of the line.
pub(super) struct Echo;

impl CommandDeclaration for Echo {
  const NAME: &'static str = "echo";
  const ABOUT: &'static str = "says the line";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = EchoArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct EchoArguments {
  /// How many times
  #[argument(min = 1, max = 10)]
  pub(super) times: Option<u32>,
  /// How loud
  #[argument(min = 0.0, max = 1.0)]
  pub(super) volume: Option<f64>,
  /// What to say
  #[argument(rest, most = 64)]
  pub(super) line: String,
}

/// `give`: any number of words of a bounded length.
pub(super) struct Give;

impl CommandDeclaration for Give {
  const NAME: &'static str = "give";
  const ABOUT: &'static str = "gives the sections";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GiveArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct GiveArguments {
  /// The sections to give
  #[argument(most = 64)]
  pub(super) sections: Vec<String>,
}

/// `scale`: a real bounded open at both ends, an `f32` at its type's own bounds, and a whole number bounded open.
pub(super) struct Scale;

impl CommandDeclaration for Scale {
  const NAME: &'static str = "scale";
  const ABOUT: &'static str = "scales the view";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = ScaleArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct ScaleArguments {
  /// The factor, above 0 and below 10
  #[argument(above = 0.0, below = 10.0)]
  pub(super) factor: f32,
  /// The most it scales to
  pub(super) limit: Option<f32>,
  /// How many steps, above 0 and below 5
  #[argument(above = 0, below = 5)]
  pub(super) steps: Option<u8>,
}

/// `rate`: reals each bounded at one end alone, the other end left to their types' own range.
pub(super) struct Rate;

impl CommandDeclaration for Rate {
  const NAME: &'static str = "rate";
  const ABOUT: &'static str = "sets the rate";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = RateArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct RateArguments {
  /// Game seconds a second, above 0
  #[argument(above = 0.0)]
  pub(super) factor: f32,
  /// How deep, at least -1
  #[argument(min = -1.0)]
  pub(super) depth: f64,
  /// How high, below 100
  #[argument(below = 100.0)]
  pub(super) ceiling: f64,
}

/// `quit`: a command that takes no argument.
pub(super) struct Quit;

impl CommandDeclaration for Quit {
  const NAME: &'static str = "quit";
  const ABOUT: &'static str = "quits the game";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}
