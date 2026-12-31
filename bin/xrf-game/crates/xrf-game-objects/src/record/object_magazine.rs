use crate::id::object_id::ObjectId;

/// Names one magazine: that of a weapon, or that of the second attack built into it.
///
/// A second attack that an attachment brings has the magazine of the attachment, which is a weapon's own as any other.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectMagazine {
  pub item: ObjectId,
  /// Whether it is the magazine of the second attack built into `item`.
  pub is_secondary: bool,
}
