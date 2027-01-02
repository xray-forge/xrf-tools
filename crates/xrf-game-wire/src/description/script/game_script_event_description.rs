use serde::{Deserialize, Serialize};

use crate::description::script::game_script_event_field_description::GameScriptEventFieldDescription;

/// Event of the game's own that rules, state machines and script handlers hear.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameScriptEventDescription {
  /// Name as `on` writes it (`death`), unique in its side.
  pub name: String,
  /// When it happens.
  pub about: String,
  /// Whether handlers are also asked before it happens, and may change or refuse it.
  pub has_before_stage: bool,
  /// What it tells, whom or what it is about first.
  pub fields: Vec<GameScriptEventFieldDescription>,
}
