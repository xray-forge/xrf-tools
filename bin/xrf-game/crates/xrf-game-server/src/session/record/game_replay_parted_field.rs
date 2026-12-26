/// Field of the state that differed from the recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayPartedField {
  /// Path of the field, such as `world.stores.movers`.
  pub path: String,
  /// Tick of the first digest in which the field differed.
  pub tick: u64,
}
