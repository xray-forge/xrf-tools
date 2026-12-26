use serde::Serialize;
use xrf_game_definition::Definition;

/// A part of a creature's body that staggers it by motions of its own.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct StaggerPart {
  /// The bones of the creature's model it covers.
  pub bones: Vec<String>,
  /// The motion it staggers by. Of the motions so named, and so named with a number from 0 to 3 after, each its model
  /// has is as likely.
  pub motion: String,
}
