use serde::Serialize;
use xrf_dds::{DdsEncodeCandidate, DdsFormatSupport, DdsRenderer};

/// Support of a format by one renderer.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DdsCompatibilityReport {
  renderer: String,
  /// `supported`, `unsupported`, or `unverified` for a renderer whose support has not been checked.
  support: String,
}

impl DdsCompatibilityReport {
  pub(crate) fn new(renderer: DdsRenderer, support: DdsFormatSupport) -> Self {
    Self {
      renderer: renderer.label().to_owned(),
      support: match support {
        DdsFormatSupport::Supported => String::from("supported"),
        DdsFormatSupport::Unsupported => String::from("unsupported"),
        DdsFormatSupport::Unverified => String::from("unverified"),
      },
    }
  }

  /// Lists the support of `candidate` by every renderer, in [`DdsRenderer::ALL`] order.
  pub(crate) fn list_all(candidate: DdsEncodeCandidate) -> Vec<Self> {
    DdsRenderer::ALL
      .into_iter()
      .map(|renderer| Self::new(renderer, candidate.support(renderer)))
      .collect()
  }
}
