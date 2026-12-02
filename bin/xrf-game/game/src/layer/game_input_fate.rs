/// Layer's handling of an offered platform event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameInputFate {
  /// Passed to the layers below.
  Passed,
  /// Kept from the layers below.
  Kept,
  /// Kept, and the layer takes keyboard and mouse, as an opening console does: layers below release held input and the
  /// cursor is freed. Only kept when the layer already holds them.
  Seized,
  /// Kept, and the layer returns keyboard and mouse as it closes; only kept when it does not hold them.
  Yielded,
}
