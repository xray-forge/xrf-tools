use serde::{Deserialize, Serialize};
use xrf_game_wire::CommandArguments;

/// What `bind` takes: the action, the key to bind it to, and whether that is its second key.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameBindArguments {
  /// The action to bind, by its X-Ray name
  #[argument(supplied = "actions")]
  pub(crate) action: String,
  /// The key, one word by SDL's name or X-Ray's, none to restore the tree's; the action's keys shown with none
  #[argument(usage = "[key|none]")]
  pub(crate) key: Option<String>,
  /// Bind the action's second key in place of its main one
  #[argument(keyword)]
  pub(crate) second: bool,
}
