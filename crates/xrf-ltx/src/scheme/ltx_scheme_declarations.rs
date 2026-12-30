use crate::scheme::{LtxSchemeError, LtxSectionSchemes};

/// Section schemes read from a set of scheme files, with the defects found in them.
#[derive(Clone, Debug, Default)]
pub struct LtxSchemeDeclarations {
  pub schemes: LtxSectionSchemes,
  pub errors: Vec<LtxSchemeError>,
}

impl LtxSchemeDeclarations {
  /// Returns whether every scheme file was read, so a scheme missing here is declared nowhere.
  pub fn is_complete(&self) -> bool {
    !self.errors.iter().any(|error| error.is_unreadable)
  }
}
