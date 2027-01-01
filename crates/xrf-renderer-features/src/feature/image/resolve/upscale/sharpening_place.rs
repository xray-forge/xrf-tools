/// Place where RCAS sharpens a view's resolved image.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum SharpeningPlace {
  /// Nowhere: the frame is drawn at the viewport's size and unresolved, or no sharpness is set.
  #[default]
  None,
  /// A pass of its own, after which layers are drawn over the sharpened image.
  Pass,
  /// The present pass, which saves the pass when nothing is drawn over the image.
  Present,
}
