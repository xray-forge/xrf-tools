use crate::availability::command_availability_marker::CommandAvailabilityMarker;
use crate::availability::release::Release;
use crate::command_arguments::CommandArguments;
use crate::command_exposure::CommandExposure;
use crate::command_signature::CommandSignature;
use crate::values::command_refusal::CommandRefusal;
use crate::values::command_values::CommandValues;

/// A command as every caller sees it, the console, the bridge and scripts alike: its name, group, about text, whether
/// agents call it as a call of its own, which runs hold it, and the type its values read into. Declared on a unit
/// struct; the console's command adds what it runs.
pub trait CommandDeclaration {
  /// The name a line names it by, within its group where it has one.
  const NAME: &'static str;

  /// The noun it acts on, written before its name; none for a lone command.
  const GROUP: Option<&'static str> = None;

  /// What it does, as `help` lists it.
  const ABOUT: &'static str;

  /// The remote call agents reach it by with values, no console line between, its schema and description from its
  /// signature (the bridge's tool `game_<call>`); none for a command reached by console lines alone.
  const EXPOSURE: Option<CommandExposure> = None;

  /// Which runs hold it, as a marker type: `Release` or `Development`. It has no default: a declaration states it, so
  /// none reaches players by being forgotten, and none is kept from them; a caller requiring a level bounds by it.
  type Availability: CommandAvailabilityMarker;

  /// The type its values read into.
  type Arguments: CommandArguments;

  /// Its signature, its arguments described by their type.
  fn signature() -> CommandSignature {
    CommandSignature {
      name: Self::NAME,
      group: Self::GROUP,
      about: Self::ABOUT,
      arguments: Self::Arguments::describe(),
      exposure: Self::EXPOSURE,
      availability: Self::Availability::AVAILABILITY,
    }
  }

  /// Its arguments read from `values`, ones read against its signature.
  ///
  /// # Errors
  ///
  /// Refuses values its arguments' type does not read, which only values read against another signature are.
  fn read_arguments(values: &CommandValues) -> Result<Self::Arguments, CommandRefusal> {
    serde_json::from_value(values.to_value()).map_err(|error| CommandRefusal::Read {
      command: Self::signature().format_name(),
      error: error.to_string(),
    })
  }

  /// `arguments` as its values, held to its signature's bounds, as a line others build gives them.
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_values(arguments: &Self::Arguments) -> Result<CommandValues, CommandRefusal> {
    let signature: CommandSignature = Self::signature();
    let given: serde_json::Value = serde_json::to_value(arguments).map_err(|error| CommandRefusal::Read {
      command: signature.format_name(),
      error: error.to_string(),
    })?;

    CommandValues::read_json(&signature, &given)
  }

  /// The console line running it with `arguments` (`pose 1 2 3 free`), for menus, keys and panels to run.
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_line(arguments: &Self::Arguments) -> Result<String, CommandRefusal> {
    Ok(Self::create_values(arguments)?.create_line(&Self::signature()))
  }

  /// The console line running it with `arguments`, as `create_line` writes it, for a command every run holds: the line
  /// the game's menu, its windows and the player's keys send. A `Development` declaration has none, refused where it
  /// is called, so a player's line cannot name a command a release run refuses.
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_release_line(arguments: &Self::Arguments) -> Result<String, CommandRefusal>
  where
    Self: CommandDeclaration<Availability = Release>,
  {
    Self::create_line(arguments)
  }
}
