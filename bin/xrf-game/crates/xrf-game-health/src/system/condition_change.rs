use xrf_game_objects::ObjectId;

/// Change of a living creature's condition over a tick, apart from its hits and instant changes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConditionChange {
  pub(crate) creature: ObjectId,
  /// Health it loses, or regains where it is negative.
  pub(crate) loss: f32,
  /// Radiation it gains, or sheds where it is negative.
  pub(crate) radiation: f32,
}
