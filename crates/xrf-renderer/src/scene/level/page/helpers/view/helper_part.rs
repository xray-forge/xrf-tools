/// Subset of the kept objects that one build of a view's helpers takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HelperPart {
  /// Kept objects not moved by a motion, none singled out.
  Every,
  /// Kept objects moved by a motion, none singled out, rebuilt as they move.
  Moving,
  /// Selected, hovered and sounding objects only, drawn over the rest.
  Singled,
}
