use serde::Serialize;

use crate::scene::{SceneBinaryToolDescription, SceneFinding};

/// Counts of a scene's binary tools, and a finding for each that did not read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneBinaryToolsDescription {
  /// Binary tools that read, in the editor's tool order.
  pub tools: Vec<SceneBinaryToolDescription>,
  /// Findings of the binary tools that did not read, which [`Self::tools`] leaves out.
  pub findings: Vec<SceneFinding>,
}
