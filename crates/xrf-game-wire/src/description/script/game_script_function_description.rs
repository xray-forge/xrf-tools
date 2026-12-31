use serde::{Deserialize, Serialize};

use crate::description::field::game_field_description::GameFieldDescription;
use crate::description::field::game_value_description::GameValueDescription;
use crate::description::script::game_script_function_kind::GameScriptFunctionKind;
use crate::description::script::game_script_subject::GameScriptSubject;

/// Function that scripts and definitions call by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptFunctionDescription {
  /// Name of the function (`set_health`), unique in its side.
  pub name: String,
  pub kind: GameScriptFunctionKind,
  /// Subject the function is asked of, its first argument, unless it is `none`.
  pub subject: GameScriptSubject,
  /// Purpose of the function.
  pub about: String,
  /// Parameters after any subject, in call order.
  pub parameters: Vec<GameFieldDescription>,
  /// Answer of a `value` function, null for the other kinds. A subject without the value answers nothing.
  pub result: Option<GameValueDescription>,
}
