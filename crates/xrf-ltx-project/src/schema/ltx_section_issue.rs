/// Problem of a section that breaks its schema.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxSectionIssue {
  /// Field it is about, `None` for the section as a whole.
  pub field: Option<String>,
  /// Reason, phrased with the field or the section as its subject.
  pub message: String,
}
