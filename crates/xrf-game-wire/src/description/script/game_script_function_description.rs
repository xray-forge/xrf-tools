use serde::{Deserialize, Serialize};

use crate::description::field::game_field_description::GameFieldDescription;
use crate::description::script::game_script_function_kind::GameScriptFunctionKind;
use crate::description::script::game_script_result_description::GameScriptResultDescription;
use crate::description::script::game_script_subject_description::GameScriptSubjectDescription;

/// Function that scripts and definitions call by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptFunctionDescription {
  /// Name of the function (`set_health`), unique in its side.
  pub name: String,
  pub kind: GameScriptFunctionKind,
  /// Object the function is called on; null for one about the world, whose parameters are all its arguments.
  pub subject: Option<GameScriptSubjectDescription>,
  /// Purpose of the function.
  pub about: String,
  /// Parameters after any subject, in call order.
  pub parameters: Vec<GameFieldDescription>,
  /// Answer of a `value` function, null for the other kinds.
  pub result: Option<GameScriptResultDescription>,
}
