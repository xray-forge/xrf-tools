/// Reply of a layer to an offered platform event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameInputReply {
  /// Passed to the layers below.
  Unhandled,
  /// Kept from the layers below.
  Handled,
  /// Handled, and the layer seizes keyboard and mouse, as an opening console does.
  ///
  /// The layers below release held input, and the cursor is freed. It equals `Handled` when the layer already holds
  /// them.
  Captured,
  /// Handled, and the layer returns keyboard and mouse. It equals `Handled` when the layer does not hold them.
  Released,
}
