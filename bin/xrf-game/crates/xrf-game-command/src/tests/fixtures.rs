use serde::{Deserialize, Serialize};

use crate::CommandArguments;
use crate::availability::development::Development;
use crate::availability::release::Release;
use crate::command_declaration::CommandDeclaration;
use crate::command_exposure::CommandExposure;
use crate::command_no_arguments::CommandNoArguments;

/// `camera pose`: two points, the second optional, and two keywords.
pub(super) struct Pose;

impl Pose {
  /// Largest coordinate either way, in metres.
  pub(super) const MOST_COORDINATE: f32 = 100_000.0;
}

impl CommandDeclaration for Pose {
  const NAME: &'static str = "pose";
  const ABOUT: &'static str = "stands the actor at x y z in metres, looking at the target or as the view faces, as a \
    recorded command; with free, the free camera instead, the actor standing where it was; with fade, the view black \
    across the jump until it is drawn whole, at most 1 s; as the bridge's pose, to its bounds";
  const EXPOSURE: Option<CommandExposure> = Some(CommandExposure { call: "pose" });

  type Availability = Development;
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

/// `draw`: an optional choice, then an optional switch.
pub(super) struct Draw;

impl CommandDeclaration for Draw {
  const NAME: &'static str = "draw";
  const ABOUT: &'static str = "lists what the view can draw of A-Life and the level, with its colours; with a kind \
    draws it or stops, on or off as given";

  type Availability = Development;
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

/// `hire`: two arguments by place, then two given only by name.
pub(super) struct Hire;

impl CommandDeclaration for Hire {
  const NAME: &'static str = "hire";
  const ABOUT: &'static str = "hires a stalker";

  type Availability = Release;
  type Arguments = HireArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct HireArguments {
  /// What to call it
  pub(super) name: Option<String>,
  /// What it is paid
  pub(super) pay: Option<u32>,
  /// Whom it joins
  #[argument(named)]
  pub(super) squad: Option<String>,
  /// What it can do
  #[argument(named)]
  pub(super) skills: Vec<String>,
}

/// Choices of `draw`.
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

/// `weather set`, a group's verb: a word of a supplied list and a keyword.
pub(super) struct WeatherSet;

impl CommandDeclaration for WeatherSet {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some("weather");
  const ABOUT: &'static str = "plays a weather cycle, fading over unless cut";

  type Availability = Development;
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

/// `echo`: an optional bounded whole number and real, then the rest of the line.
pub(super) struct Echo;

impl CommandDeclaration for Echo {
  const NAME: &'static str = "echo";
  const ABOUT: &'static str = "says the line";

  type Availability = Release;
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

/// `pick`: a bounded number, then one of wider bounds that takes what the first refuses.
pub(super) struct Pick;

impl CommandDeclaration for Pick {
  const NAME: &'static str = "pick";
  const ABOUT: &'static str = "picks a creature";

  type Availability = Development;
  type Arguments = PickArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct PickArguments {
  /// How many at most
  #[argument(min = 1, max = 10)]
  pub(super) count: Option<u32>,
  /// The creature
  #[argument(min = 0, max = 1000000)]
  pub(super) creature: Option<u32>,
}

/// `give`: any number of words of a bounded length.
pub(super) struct Give;

impl CommandDeclaration for Give {
  const NAME: &'static str = "give";
  const ABOUT: &'static str = "gives the sections";

  type Availability = Development;
  type Arguments = GiveArguments;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(super) struct GiveArguments {
  /// The sections to give
  #[argument(most = 64)]
  pub(super) sections: Vec<String>,
}

/// `scale`: a real with two open ends, an `f32` limited only by its type, and a whole number with open ends.
pub(super) struct Scale;

impl CommandDeclaration for Scale {
  const NAME: &'static str = "scale";
  const ABOUT: &'static str = "scales the view";

  type Availability = Development;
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

/// `rate`: reals with one declared end each.
pub(super) struct Rate;

impl CommandDeclaration for Rate {
  const NAME: &'static str = "rate";
  const ABOUT: &'static str = "sets the rate";

  type Availability = Development;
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

/// `quit`: a command without arguments.
pub(super) struct Quit;

impl CommandDeclaration for Quit {
  const NAME: &'static str = "quit";
  const ABOUT: &'static str = "quits the game";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}
