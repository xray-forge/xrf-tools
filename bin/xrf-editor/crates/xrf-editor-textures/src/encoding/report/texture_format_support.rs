use serde::Serialize;
use xrf_dds::DdsFormatSupport;

/// Support of a format in one renderer.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TextureFormatSupport {
  Supported,
  Unsupported,
  /// Renderer code path not checked yet, not a refusal.
  Unverified,
}

impl From<DdsFormatSupport> for TextureFormatSupport {
  fn from(support: DdsFormatSupport) -> Self {
    match support {
      DdsFormatSupport::Supported => Self::Supported,
      DdsFormatSupport::Unsupported => Self::Unsupported,
      DdsFormatSupport::Unverified => Self::Unverified,
    }
  }
}
