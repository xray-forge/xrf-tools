use std::sync::LazyLock;

use serde_json::Value;
use xrf_game_command::{
  CommandArgument, CommandAvailability, CommandKind, CommandPresence, CommandSignature, CommandValues,
};
use xrf_game_script::{
  GameActionCommand, GameFunctionDeclaration, GameFunctionKind, GameFunctionSubjectKind, GameFunctions,
};

use crate::console::commands::action::game_action_argument::GameActionArgument;

/// Signature of the console command that runs an action, made from the action's declaration.
///
/// [`Self::list`] makes each once for the process, so the texts made for it are leaked.
#[derive(Debug)]
pub(crate) struct GameActionSignature {
  signature: CommandSignature,
}

impl GameActionSignature {
  /// Group of the commands.
  const GROUP: &'static str = "action";

  /// Argument that names the object the action is done to.
  const OBJECT: &'static str = "object";

  /// Returns the signature of each action that a line can write, in name order.
  pub(crate) fn list() -> &'static [Self] {
    static SIGNATURES: LazyLock<Vec<GameActionSignature>> = LazyLock::new(|| {
      GameFunctions::list()
        .iter()
        .filter(|function| function.kind == GameFunctionKind::Action)
        .filter_map(GameActionSignature::of)
        .collect()
    });

    &SIGNATURES
  }

  pub(crate) fn get_signature(&self) -> &CommandSignature {
    &self.signature
  }

  /// Creates the call of the action with `values`, which are checked against the signature.
  ///
  /// # Errors
  ///
  /// Returns the reason a named value does not read.
  pub(crate) fn create_command(&self, values: &CommandValues) -> Result<GameActionCommand, String> {
    let mut command: GameActionCommand = GameActionCommand::new(self.signature.name);

    for argument in &self.signature.arguments {
      command = match values.get(argument.name) {
        Some(Value::String(object)) if argument.name == Self::OBJECT => command.with_object(object),
        Some(Value::Array(items)) if argument.presence == CommandPresence::Repeated => {
          Self::add_named_values(command, argument.name, items)?
        }
        Some(value) => command.with_parameter(argument.name, GameActionArgument::format_value(argument, value)),
        None => command,
      };
    }

    Ok(command)
  }

  /// Adds each of `items`, `name=value`, to `command` as a value of `parameter` under its name.
  fn add_named_values(
    mut command: GameActionCommand,
    parameter: &str,
    items: &[Value],
  ) -> Result<GameActionCommand, String> {
    for item in items.iter().filter_map(Value::as_str) {
      let (name, value): (&str, &str) = GameActionArgument::split_named_value(item)?;
      let path: String = format!("{parameter}.{name}");

      if command.parameters.contains_key(&path) {
        return Err(format!("'{name}' is given twice"));
      }

      command = command.with_parameter(&path, value);
    }

    Ok(command)
  }

  /// Creates the signature of `function`, or `None` when a line cannot write one of its parameters.
  fn of(function: &GameFunctionDeclaration) -> Option<Self> {
    let mut arguments: Vec<CommandArgument> = Self::create_object_argument(function.subject)
      .into_iter()
      .map(Some)
      .chain(function.parameters.fields.iter().map(GameActionArgument::create))
      .collect::<Option<_>>()?;

    // Beside values given by name, a lone word would read as one of them, so what may be left out is given by name too.
    if arguments
      .iter()
      .any(|argument| argument.presence == CommandPresence::Repeated)
    {
      arguments = arguments
        .into_iter()
        .map(|argument| match argument.presence {
          CommandPresence::Optional => argument.into_named(),
          _ => argument,
        })
        .collect();
    }

    // Nor would a lone number tell itself from the id of an object that may be left out too.
    if arguments
      .iter()
      .any(|argument| argument.name == Self::OBJECT && argument.presence == CommandPresence::Optional)
    {
      arguments = arguments
        .into_iter()
        .map(|argument| match (&argument.kind, argument.presence) {
          (CommandKind::Whole { .. }, CommandPresence::Optional) => argument.into_named(),
          _ => argument,
        })
        .collect();
    }

    // Words fill the arguments in order, so one that may be left out comes after those that may not. An optional object
    // comes after the optional parameters, so a line without an object can still give them.
    arguments.sort_by_key(|argument| match argument.presence {
      CommandPresence::Required => 0,
      CommandPresence::Optional if argument.name != Self::OBJECT => 1,
      CommandPresence::Optional => 2,
      CommandPresence::Repeated => 3,
    });

    Some(Self {
      signature: CommandSignature {
        name: function.name,
        group: Some(Self::GROUP),
        about: Self::format_about(function.parameters.help),
        arguments,
        exposure: None,
        availability: CommandAvailability::Development,
      },
    })
  }

  /// Creates the argument for a subject of `kind`; `None` for an action about the world.
  fn create_object_argument(kind: GameFunctionSubjectKind) -> Option<CommandArgument> {
    let presence: CommandPresence = match kind {
      GameFunctionSubjectKind::None => return None,
      GameFunctionSubjectKind::Object => CommandPresence::Required,
      GameFunctionSubjectKind::OptionalObject => CommandPresence::Optional,
    };

    Some(CommandArgument::new(
      Self::OBJECT,
      "Object it is done to: its id as `find` shows it, `actor`, `fact.<name>` or `object.<story id>`",
      GameActionArgument::TEXT,
      presence,
    ))
  }

  /// Formats an action's `help` as other commands write theirs, in lower case and without the last full stop.
  fn format_about(help: &'static str) -> &'static str {
    let help: &str = help.trim_end_matches('.');
    let mut letters = help.chars();

    match letters.next() {
      Some(first) => format!("{}{}", first.to_lowercase(), letters.as_str()).leak(),
      None => help,
    }
  }
}
