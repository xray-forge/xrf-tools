/// Widths of a panel's window since it opened: the widest it needed with its frame, below which it never shrinks so
/// that it does not jitter, and the excess of its scroll bar and spacing over a cap, which the next cap subtracts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct DevtoolsPanelWidth {
  pub widest: f32,
  pub excess: f32,
}
