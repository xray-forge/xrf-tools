use xrf_game_definition::DefinitionBounds;
use xrf_game_script::{GameFunctionDeclaration, GameFunctionKind, GameFunctionSubjectKind, GameFunctions};
use xrf_game_wire::{
  GameScriptDescription, GameScriptFunctionDescription, GameScriptFunctionKind, GameScriptSideDescription,
  GameScriptSubject,
};

use crate::description::game_field_describer::GameFieldDescriber;

/// Describes the native API of scripts from its functions' declarations.
pub(crate) struct GameScriptDescriber;

impl GameScriptDescriber {
  pub(crate) fn describe() -> GameScriptDescription {
    GameScriptDescription {
      api_version: String::from(GameFunctions::API_VERSION),
      simulation: GameScriptSideDescription {
        functions: GameFunctions::list().iter().map(Self::describe_function).collect(),
      },
    }
  }

  fn describe_function(function: &GameFunctionDeclaration) -> GameScriptFunctionDescription {
    GameScriptFunctionDescription {
      name: String::from(function.name),
      kind: match function.kind {
        GameFunctionKind::Condition => GameScriptFunctionKind::Condition,
        GameFunctionKind::Value(_) => GameScriptFunctionKind::Value,
        GameFunctionKind::Action => GameScriptFunctionKind::Action,
      },
      subject: match function.subject {
        GameFunctionSubjectKind::None => GameScriptSubject::None,
        GameFunctionSubjectKind::Entity => GameScriptSubject::Entity,
      },
      about: String::from(function.parameters.help),
      parameters: function
        .parameters
        .fields
        .iter()
        .map(|field| GameFieldDescriber::describe(field, &[]))
        .collect(),
      result: match function.kind {
        GameFunctionKind::Value(value) => Some(GameFieldDescriber::describe_value(
          value,
          &DefinitionBounds::UNBOUNDED,
          None,
        )),
        GameFunctionKind::Condition | GameFunctionKind::Action => None,
      },
    }
  }
}
