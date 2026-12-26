/// Extra results wanted from resolving a root; [`Default`] asks for the resolved config alone.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LtxResolveRequest {
  /// Whether to record the origin of each resolved field.
  is_with_provenance: bool,
}

impl LtxResolveRequest {
  /// Requests the resolved config alone.
  pub fn plain() -> Self {
    Self::default()
  }

  /// Requests the resolved config with the origin of each field.
  pub fn with_provenance() -> Self {
    Self {
      is_with_provenance: true,
    }
  }

  /// Returns whether field origins are requested.
  pub fn is_with_provenance(self) -> bool {
    self.is_with_provenance
  }
}
