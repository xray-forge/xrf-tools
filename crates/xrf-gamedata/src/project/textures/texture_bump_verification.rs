use xrf_report::Finding;

use crate::project::textures::texture_bump_verdict::TextureBumpVerdict;

/// Verdict and findings of one texture descriptor. Descriptors are judged in parallel, then added up in path order.
pub(crate) struct TextureBumpVerification {
  pub(crate) verdict: TextureBumpVerdict,
  /// Whether the descriptor has bytes past a chunk's fields.
  pub(crate) has_trailing_bytes: bool,
  pub(crate) findings: Vec<Finding>,
}

impl TextureBumpVerification {
  pub(crate) fn undeclared() -> Self {
    Self::of(TextureBumpVerdict::Undeclared)
  }

  pub(crate) fn invalid() -> Self {
    Self::of(TextureBumpVerdict::InvalidDeclaration)
  }

  pub(crate) fn with_finding(mut self, finding: Finding) -> Self {
    self.findings.push(finding);
    self
  }

  pub(crate) fn with_trailing_bytes(mut self, finding: Finding) -> Self {
    self.has_trailing_bytes = true;
    self.with_finding(finding)
  }

  pub(crate) fn of(verdict: TextureBumpVerdict) -> Self {
    Self {
      verdict,
      has_trailing_bytes: false,
      findings: Vec::new(),
    }
  }
}
