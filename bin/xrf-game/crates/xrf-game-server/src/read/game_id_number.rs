use serde::Serializer;
use xrf_game_objects::ObjectId;

/// Serde adapter that writes an object id as the plain number `inspect` takes.
pub(crate) struct GameIdNumber;

impl GameIdNumber {
  /// Writes `id` as a plain number.
  ///
  /// # Errors
  ///
  /// Returns the error of `serializer`.
  pub(crate) fn serialize<S: Serializer>(id: &ObjectId, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(id.get_raw())
  }
}
