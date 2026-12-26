use crate::teleport::teleport_kind::TeleportKind;

/// Reason the registry places an object without a path, which decides the kind of the teleport.
///
/// A load and a free camera's jump do not pass through the registry; both are cuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportCause {
  /// Creature placed by a command, such as the console's `camera pose`.
  Pose,
  /// Walker that fell out of the level, returned to its last ground.
  Recovery,
  /// Object created at its place, such as a squad.
  Spawn,
  /// Item dropped at its holder's feet.
  Drop,
  /// Player placed on the level by a new game or a level change.
  LevelStart,
}

impl TeleportCause {
  /// Distance in metres within which a pose or a recovery is a snap. The renderer uses the same limit to guess a cut
  /// from a camera's move in one frame.
  pub const SNAP_RANGE: f32 = 10.0;

  /// Returns the kind of a teleport for this cause across `distance` metres.
  ///
  /// A pose or a recovery is a snap under [`Self::SNAP_RANGE`] and a cut from it on. A spawn and a level start are
  /// always cuts, and a drop is always a snap.
  pub fn get_kind(self, distance: f32) -> TeleportKind {
    match self {
      Self::Pose | Self::Recovery if distance < Self::SNAP_RANGE => TeleportKind::Snap,
      Self::Pose | Self::Recovery | Self::Spawn | Self::LevelStart => TeleportKind::Cut,
      Self::Drop => TeleportKind::Snap,
    }
  }
}
