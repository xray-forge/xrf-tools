use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `settings list` takes: part of the names to list, every setting with none.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSettingsListArguments {
  /// Part of a setting's dotted path; every setting with none
  pub(crate) part: Option<String>,
}
