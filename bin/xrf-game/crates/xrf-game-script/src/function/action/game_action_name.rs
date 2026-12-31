use std::sync::LazyLock;

use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};

use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::game_functions::GameFunctions;

/// Action by its name, as a definition writes it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameActionName(pub(crate) &'static GameFunctionDeclaration);

impl GameActionName {
  /// Returns every action, in name order.
  pub(crate) fn list() -> &'static [GameFunctionDeclaration] {
    static ACTIONS: LazyLock<Vec<GameFunctionDeclaration>> = LazyLock::new(|| {
      GameFunctions::list()
        .into_iter()
        .filter(|function| function.action.is_some())
        .collect()
    });

    &ACTIONS
  }

  /// Returns the action named `name`.
  pub(crate) fn find(name: &str) -> Option<Self> {
    Self::list().iter().find(|action| action.name == name).map(Self)
  }
}

impl DefinitionValue for GameActionName {
  fn describe() -> DefinitionValueType {
    static CHOICES: LazyLock<Vec<DefinitionChoiceValue>> = LazyLock::new(|| {
      GameActionName::list()
        .iter()
        .map(|action| DefinitionChoiceValue {
          name: action.name,
          help: action.parameters.help,
        })
        .collect()
    });

    DefinitionValueType::Choice(&CHOICES)
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::find(text).ok_or_else(|| <Self as DefinitionValue>::describe().describe_mismatch(text))
  }
}
