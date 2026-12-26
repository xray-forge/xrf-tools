/// Position bits of a vertex.
///
/// The export copies one source point into every vertex standing at it, so equal bits pair compiled and reference
/// vertices and never merge two that are merely close.
pub(crate) type PositionKey = [u32; 3];
