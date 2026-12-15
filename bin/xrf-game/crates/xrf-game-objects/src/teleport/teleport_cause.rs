use crate::teleport::teleport_kind::TeleportKind;

/// Why the registry places an object without a path (`ObjectRegistry::teleport_to`), which decides the teleport's kind.
/// A load and a free camera's jump never pass through the registry and are cuts wherever they are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportCause {
  /// A creature's camera stood elsewhere by a command, as the console's `camera pose` does.
  Pose,
  /// A walker fallen out of the level stood back where it last stood on ground.
  Recovery,
  /// An object created at its place, as a squad is put on the point its members ring.
  Spawn,
  /// An item let go by its holder at the holder's feet.
  Drop,
  /// The player put on the level it plays: a new game's start or a level entered.
  LevelStart,
}

impl TeleportCause {
  /// Distance in metres under which a pose or a recovery is a snap: what is drawn around the object still holds where
  /// it lands. It matches the renderer's own guess of a cut, a camera moved over 10 m in a frame.
  pub const SNAP_RANGE: f32 = 10.0;

  /// Returns the kind of a teleport for this cause across `distance` metres: a pose or a recovery is a snap within
  /// `SNAP_RANGE` and a cut past it, a spawn and a level start are always cuts, and a drop, which only lets an item go
  /// at its holder's feet, is always a snap.
  pub fn get_kind(self, distance: f32) -> TeleportKind {
    match self {
      Self::Pose | Self::Recovery if distance < Self::SNAP_RANGE => TeleportKind::Snap,
      Self::Pose | Self::Recovery | Self::Spawn | Self::LevelStart => TeleportKind::Cut,
      Self::Drop => TeleportKind::Snap,
    }
  }
}
