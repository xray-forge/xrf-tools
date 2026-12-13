/// What a teleport asks of whoever draws or hears its object, the weaker first: a `Snap` stops smoothing and motion
/// across the gap, and a `Cut` also starts over every cache built from what was around the object before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TeleportKind {
  Snap,
  Cut,
}
