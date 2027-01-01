/// Key of a drawable kind beside the static scene, which ties what a consumer prepared to the draw it records.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawableKind {
  Grass,
  /// Static scene's movable spawned objects, excluded from kept casters and the scene's trace.
  Movable,
}
