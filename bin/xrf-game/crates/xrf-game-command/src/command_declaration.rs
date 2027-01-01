use crate::availability::command_availability_marker::CommandAvailabilityMarker;
use crate::availability::release::Release;
use crate::command_arguments::CommandArguments;
use crate::command_exposure::CommandExposure;
use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;
use crate::values::command_values::CommandValues;

/// Declaration of a command, shared by the console, the bridge and scripts, on a unit struct.
pub trait CommandDeclaration {
  /// Name in a line, after the group if any.
  const NAME: &'static str;

  /// Group written before the name, such as `weather`; `None` for a lone command.
  const GROUP: Option<&'static str> = None;

  /// Help text in `help`.
  const ABOUT: &'static str;

  /// Remote call for agents, which takes values instead of a console line (the bridge's tool `game_<call>`); `None` for
  /// a command reached only by console lines.
  const EXPOSURE: Option<CommandExposure> = None;

  /// Runs that hold the command, `Release` or `Development`; it has no default, so every declaration states it.
  type Availability: CommandAvailabilityMarker;

  /// Type the values are read into.
  type Arguments: CommandArguments;

  /// Creates the signature.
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

  /// Reads the arguments from `values` checked against this signature.
  ///
  /// # Errors
  ///
  /// Refuses values the arguments type does not read, which happens only for values of another signature.
  fn read_arguments(values: &CommandValues) -> Result<Self::Arguments, CommandArgumentError> {
    serde_json::from_value(values.to_value()).map_err(|error| CommandArgumentError::Read {
      command: Self::signature().format_name(),
      error: error.to_string(),
    })
  }

  /// Creates the values of `arguments`, checked against the signature's bounds.
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_values(arguments: &Self::Arguments) -> Result<CommandValues, CommandArgumentError> {
    let signature: CommandSignature = Self::signature();
    let given: serde_json::Value = serde_json::to_value(arguments).map_err(|error| CommandArgumentError::Read {
      command: signature.format_name(),
      error: error.to_string(),
    })?;

    CommandValues::read_json(&signature, &given)
  }

  /// Creates the console line that runs the command with `arguments` (`pose 1 2 3 free`).
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_line(arguments: &Self::Arguments) -> Result<String, CommandArgumentError> {
    Ok(Self::create_values(arguments)?.create_line(&Self::signature()))
  }

  /// Creates the same line as [`Self::create_line`] for a `Release` command only, for the game's menu, windows and
  /// player keys.
  ///
  /// A `Development` command does not compile here, so a player's line cannot name a command that a release run
  /// refuses.
  ///
  /// # Errors
  ///
  /// Refuses arguments past their bounds.
  fn create_release_line(arguments: &Self::Arguments) -> Result<String, CommandArgumentError>
  where
    Self: CommandDeclaration<Availability = Release>,
  {
    Self::create_line(arguments)
  }
}
