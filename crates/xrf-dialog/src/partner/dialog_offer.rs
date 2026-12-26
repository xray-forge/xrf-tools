use serde::{Deserialize, Serialize};

/// Way a dialog reaches the actor when it talks to an NPC.
///
/// The dialog's own conditions, judged by the running game, then decide whether it is offered.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum DialogOffer {
  /// Start dialog of the character, which opens the talk with it and says phrase `0`.
  Start { character: String },
  /// Actor dialog of the character, which the actor picks from the topic list and opens.
  Actor { character: String },
  /// Dialog every NPC offers once the actor knows the info portion.
  Info { info: String },
}
