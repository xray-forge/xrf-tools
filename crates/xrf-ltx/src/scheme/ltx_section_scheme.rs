use xrf_collections::OrderedMap;

use crate::scheme::LtxFieldScheme;

/// Field schemes of a section scheme, by field name in declared order.
pub type LtxSectionFieldSchemes = OrderedMap<String, LtxFieldScheme>;

/// Section schemes of a project, by scheme name in declared order.
pub type LtxSectionSchemes = OrderedMap<String, LtxSectionScheme>;

/// Scheme of a section in an LTX file.
#[derive(Clone, Debug, Default)]
pub struct LtxSectionScheme {
  pub name: String,
  /// File that declares it, where known.
  pub file: Option<String>,
  pub is_strict: bool,
  pub fields: LtxSectionFieldSchemes,
}

impl LtxSectionScheme {
  pub fn new(name: &str) -> Self {
    Self {
      name: name.into(),
      file: None,
      is_strict: false,
      fields: Default::default(),
    }
  }
}
