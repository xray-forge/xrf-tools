use serde::{Deserialize, Serialize};

use crate::description::script::game_script_constant_description::GameScriptConstantDescription;
use crate::description::script::game_script_event_description::GameScriptEventDescription;
use crate::description::script::game_script_function_description::GameScriptFunctionDescription;
use crate::description::script::game_script_object_type_description::GameScriptObjectTypeDescription;

/// API of the scripts that run on one side of the game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptSideDescription {
  /// Types of objects, a parent before its own.
  pub object_types: Vec<GameScriptObjectTypeDescription>,
  pub constants: Vec<GameScriptConstantDescription>,
  /// Functions in name order.
  pub functions: Vec<GameScriptFunctionDescription>,
  /// Events that the game tells, beside those definitions declare.
  pub events: Vec<GameScriptEventDescription>,
}
