use serde::{Deserialize, Serialize};

use crate::xray_engine::XrayEngine;
use crate::xray_engine_evidence::XrayEngineEvidence;

/// Engine a tree is read as, with the evidence that decided it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayEngineResolution {
  pub engine: XrayEngine,
  pub evidence: XrayEngineEvidence,
  /// File or logical path that showed the engine, if any.
  pub subject: Option<String>,
}

impl XrayEngineResolution {
  /// Creates a resolution to an engine the caller named.
  pub fn named(engine: XrayEngine) -> Self {
    Self {
      engine,
      evidence: XrayEngineEvidence::Named,
      subject: None,
    }
  }

  /// Creates a resolution to an engine shown by a file of the tree.
  pub fn detected(engine: XrayEngine, evidence: XrayEngineEvidence, subject: impl Into<String>) -> Self {
    Self {
      engine,
      evidence,
      subject: Some(subject.into()),
    }
  }

  /// Creates a resolution to Vanilla, for a tree without signs of the extended engine.
  pub fn undetected() -> Self {
    Self {
      engine: XrayEngine::Vanilla,
      evidence: XrayEngineEvidence::NoSigns,
      subject: None,
    }
  }

  /// Returns the engine and its evidence as one line: `extended (extended engine executables found)`.
  pub fn describe(&self) -> String {
    format!("{} ({})", self.engine, self.evidence.describe())
  }
}

#[cfg(test)]
mod tests {
  use super::XrayEngineResolution;
  use crate::xray_engine::XrayEngine;
  use crate::xray_engine_evidence::XrayEngineEvidence;

  #[test]
  fn describes_the_engine_and_what_decided_it() {
    assert_eq!(
      XrayEngineResolution::detected(
        XrayEngine::Extended,
        XrayEngineEvidence::ExtendedExecutables,
        "launcher"
      )
      .describe(),
      "extended (extended engine executables found)"
    );
    assert_eq!(
      XrayEngineResolution::named(XrayEngine::Vanilla).describe(),
      "vanilla (named)"
    );
    assert_eq!(
      XrayEngineResolution::undetected().describe(),
      "vanilla (no extended engine signs)"
    );
  }
}
