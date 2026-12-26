/// Generation settings of the AI map, `SAIParams` (`ESceneAIMapTools_Export.h`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableAiMapParams {
  /// Side of a node's square cell, in metres.
  pub patch_size: f32,
  /// Height of the tester the editor walks over the scene, and the maximum rise and drop to a neighbour.
  pub test_height: f32,
  pub can_up: f32,
  pub can_down: f32,
}

impl Default for EditableAiMapParams {
  /// Returns `SAIParams`' defaults.
  fn default() -> Self {
    Self {
      patch_size: 0.7,
      test_height: 1.0,
      can_up: 1.5,
      can_down: 4.0,
    }
  }
}
