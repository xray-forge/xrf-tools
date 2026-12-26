/// Sides of a triangle that a ray test meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
  /// Only the side `(p1 - p0) x (p2 - p0)` points toward, met by a ray running against that normal: the engine's
  /// `OPT_CULL`.
  Front,
  /// Either side.
  Both,
}
