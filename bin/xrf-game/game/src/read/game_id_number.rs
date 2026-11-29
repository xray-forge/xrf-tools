use serde::Serializer;
use xrf_game_objects::ObjectId;

/// How a report written as JSON names an object: by the plain number `inspect` takes, as a script or a save holds it.
/// The objects crate keeps no serde of its own, so the game's reports name their ids through this.
pub(crate) struct GameIdNumber;

impl GameIdNumber {
  /// Writes `id` as its plain number.
  ///
  /// # Errors
  ///
  /// Returns what `serializer` fails with.
  pub(crate) fn serialize<S: Serializer>(id: &ObjectId, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(id.get_raw())
  }
}
