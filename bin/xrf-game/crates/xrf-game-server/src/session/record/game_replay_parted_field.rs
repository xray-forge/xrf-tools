/// A field of the state a replay parted from its recording in, and since when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayPartedField {
  /// The field's path, such as `world.stores.movers`.
  pub path: String,
  /// Tick of the first recorded digest the field parted by.
  pub tick: u64,
}
