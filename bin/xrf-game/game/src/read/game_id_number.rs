use serde::Serializer;
use xrf_game_objects::ObjectId;

/// Serde adapter that writes an object id as the plain number `inspect` takes, since the objects crate has no serde.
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
