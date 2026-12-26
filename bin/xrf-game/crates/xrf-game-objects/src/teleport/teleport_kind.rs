/// Strength of a teleport, the weaker first. A `Snap` stops smoothing and motion across the gap; a `Cut` also restarts
/// every cache built from the old surroundings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TeleportKind {
  Snap,
  Cut,
}
