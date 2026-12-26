use serde::Serialize;
use xrf_game_definition::Definition;

/// Part of a creature's body with its own stagger motions.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct StaggerPart {
  /// Bones of the creature's model in this part.
  pub bones: Vec<String>,
  /// Name of the motion to play. The motion of that name and those with a number from 0 to 3 added to it are equally
  /// likely, among those the model has.
  pub motion: String,
}
