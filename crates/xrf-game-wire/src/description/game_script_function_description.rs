use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::description::game_script_function_kind::GameScriptFunctionKind;
use crate::description::game_script_parameter_description::GameScriptParameterDescription;
use crate::description::game_script_subject::GameScriptSubject;

/// Function that scripts and definitions call by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptFunctionDescription {
  /// Name of the function (`set_health`), unique in its side.
  pub name: String,
  pub kind: GameScriptFunctionKind,
  /// What the function is asked of, its first argument, unless it is `none`.
  pub subject: GameScriptSubject,
  /// Purpose of the function.
  pub about: String,
  /// Parameters after any subject, in call order.
  pub parameters: Vec<GameScriptParameterDescription>,
  /// JSON Schema of the value a `value` function answers, null for the other kinds. A subject without the value
  /// answers nothing.
  pub result: Option<Value>,
}
