/// Whether an object can be attached to a bone of another.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AttachmentBone {
  /// The parent's skeleton is still being read.
  Pending,
  /// The parent has the bone.
  Found,
  /// The parent is not skinned, its skeleton cannot be read, or it has no such bone.
  Missing,
}
