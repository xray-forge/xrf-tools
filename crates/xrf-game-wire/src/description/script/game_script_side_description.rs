use serde::{Deserialize, Serialize};

use crate::description::script::game_script_function_description::GameScriptFunctionDescription;

/// API of the scripts that run on one side of the game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptSideDescription {
  /// Functions in name order.
  pub functions: Vec<GameScriptFunctionDescription>,
}
