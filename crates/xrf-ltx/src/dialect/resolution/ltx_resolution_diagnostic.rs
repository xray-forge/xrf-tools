/// Finding of a dialect about a config tree that it does not refuse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxResolutionDiagnostic {
  pub section: String,
  pub file: Option<String>,
  pub message: String,
  /// Engine behaviour on the same input, where the engine drops or accepts it silently.
  pub engine_behaviour: Option<String>,
}
