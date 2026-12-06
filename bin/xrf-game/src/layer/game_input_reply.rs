/// Layer's handling of an offered platform event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameInputReply {
  /// Passed to the layers below.
  Unhandled,
  /// Kept from the layers below.
  Handled,
  /// Handled, and the layer captures keyboard and mouse, as an opening console does: layers below release held input
  /// and the cursor is freed. Only handled when the layer already holds them.
  Captured,
  /// Handled, and the layer releases keyboard and mouse as it closes; only handled when it does not hold them.
  Released,
}
