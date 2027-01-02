use xrf_game_definition::{DefinitionBounds, DefinitionChoice};
use xrf_game_script::{
  GameFunctionDeclaration, GameFunctionKind, GameFunctionSubjectKind, GameFunctions, ScriptConstant, ScriptEventField,
  ScriptEventKind, ScriptObjectType,
};
use xrf_game_wire::{
  GameScriptConstantDescription, GameScriptDescription, GameScriptEventDescription, GameScriptEventFieldDescription,
  GameScriptFunctionDescription, GameScriptFunctionKind, GameScriptObjectTypeDescription, GameScriptResultDescription,
  GameScriptSideDescription, GameScriptSubjectDescription,
};

use crate::description::game_field_describer::GameFieldDescriber;

/// Describes the native API of scripts from its functions' declarations.
pub(crate) struct GameScriptDescriber;

impl GameScriptDescriber {
  pub(crate) fn describe() -> GameScriptDescription {
    GameScriptDescription {
      api_version: String::from(GameFunctions::API_VERSION),
      simulation: GameScriptSideDescription {
        object_types: ScriptObjectType::LIST.map(Self::describe_object_type).to_vec(),
        constants: ScriptConstant::LIST.map(Self::describe_constant).to_vec(),
        functions: GameFunctions::list().iter().map(Self::describe_function).collect(),
        events: Self::describe_events(),
      },
    }
  }

  fn describe_object_type(object_type: ScriptObjectType) -> GameScriptObjectTypeDescription {
    GameScriptObjectTypeDescription {
      name: String::from(object_type.get_name()),
      about: String::from(object_type.get_help()),
      parent: object_type.get_parent().map(|parent| String::from(parent.get_name())),
    }
  }

  fn describe_constant(constant: ScriptConstant) -> GameScriptConstantDescription {
    GameScriptConstantDescription {
      name: String::from(constant.get_name()),
      about: String::from(constant.get_help()),
      r#type: String::from(constant.get_type().get_name()),
    }
  }

  /// Describes the events that the game tells without a definition, in name order.
  fn describe_events() -> Vec<GameScriptEventDescription> {
    let mut kinds: [ScriptEventKind; _] = ScriptEventKind::LIST;

    kinds.sort_by_key(ScriptEventKind::get_name);

    kinds.into_iter().map(Self::describe_event).collect()
  }

  fn describe_event(kind: ScriptEventKind) -> GameScriptEventDescription {
    GameScriptEventDescription {
      name: String::from(kind.get_name()),
      about: String::from(kind.get_help()),
      has_before_stage: kind.has_before_stage(),
      fields: kind
        .list_fields()
        .into_iter()
        .map(
          |ScriptEventField { field, object_type }| GameScriptEventFieldDescription {
            name: field.name.to_string(),
            r#type: String::from(field.r#type.get_name()),
            object_type: object_type.map(|object_type| String::from(object_type.get_name())),
            is_optional: field.is_optional,
          },
        )
        .collect(),
    }
  }

  fn describe_function(function: &GameFunctionDeclaration) -> GameScriptFunctionDescription {
    GameScriptFunctionDescription {
      name: String::from(function.name),
      kind: match function.kind {
        GameFunctionKind::Condition => GameScriptFunctionKind::Condition,
        GameFunctionKind::Value { .. } => GameScriptFunctionKind::Value,
        GameFunctionKind::Action => GameScriptFunctionKind::Action,
      },
      subject: (function.subject != GameFunctionSubjectKind::None).then(|| GameScriptSubjectDescription {
        r#type: String::from(function.subject_type.get_name()),
        is_optional: function.subject == GameFunctionSubjectKind::OptionalEntity,
      }),
      about: String::from(function.parameters.help),
      parameters: function
        .parameters
        .fields
        .iter()
        .map(|field| GameFieldDescriber::describe(field, &[]))
        .collect(),
      result: match function.kind {
        GameFunctionKind::Value { r#type, is_optional } => Some(GameScriptResultDescription {
          value: GameFieldDescriber::describe_value(r#type, &DefinitionBounds::UNBOUNDED, None),
          is_optional,
        }),
        GameFunctionKind::Condition | GameFunctionKind::Action => None,
      },
    }
  }
}
