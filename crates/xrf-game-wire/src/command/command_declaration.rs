use crate::command::command_arguments::CommandArguments;
use crate::command::command_availability::CommandAvailability;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_refusal::CommandRefusal;
use crate::command::values::command_values::CommandValues;

/// A command as every caller sees it, the console, the bridge and scripts alike: its name, group, about text, whether
/// agents call it as a tool of its own, which builds hold it, and the type its values read into. Declared on a unit
/// struct; the console's command adds what it runs.
pub trait CommandDeclaration {
  /// The name a line names it by, within its group where it has one.
  const NAME: &'static str;

  /// The noun it acts on, written before its name; none for a lone command.
  const GROUP: Option<&'static str> = None;

  /// What it does, as `help` lists it.
  const ABOUT: &'static str;

  /// Whether the bridge offers it to agents as a tool of its own, its schema and description from its signature.
  const IS_EXPOSED: bool = false;

  /// Which builds hold it. It has no default: a declaration states it, so none ships to players by being forgotten,
  /// and none is kept from them.
  const AVAILABILITY: CommandAvailability;

  /// The type its values read into.
  type Arguments: CommandArguments;

  /// Its signature, its arguments described by their type.
  fn signature() -> CommandSignature {
    CommandSignature {
      name: Self::NAME,
      group: Self::GROUP,
      about: Self::ABOUT,
      arguments: Self::Arguments::describe(),
      is_exposed: Self::IS_EXPOSED,
      availability: Self::AVAILABILITY,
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
}
