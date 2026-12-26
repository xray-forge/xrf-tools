use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;
use crate::data::visual::geometry::visual_submesh_content::VisualSubmeshContent;

/// Reason a submesh has no geometry, returned by the packer and exposed as [`VisualSubmeshContent::Skipped`].
pub(crate) struct VisualSkip {
  pub(crate) cause: VisualSkipCause,
  pub(crate) reason: String,
}

impl VisualSkip {
  /// Creates a skip for geometry the packer does not support.
  pub(crate) fn unsupported(reason: impl Into<String>) -> Self {
    Self {
      cause: VisualSkipCause::Unsupported,
      reason: reason.into(),
    }
  }

  /// Creates a skip for geometry that contradicts itself.
  pub(crate) fn malformed(reason: impl Into<String>) -> Self {
    Self {
      cause: VisualSkipCause::Malformed,
      reason: reason.into(),
    }
  }
}

impl From<VisualSkip> for VisualSubmeshContent {
  fn from(skip: VisualSkip) -> Self {
    Self::Skipped {
      cause: skip.cause,
      reason: skip.reason,
    }
  }
}
