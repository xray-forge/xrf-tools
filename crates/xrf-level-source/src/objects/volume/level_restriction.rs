use serde::Serialize;

/// Logic volume restriction (`RestrictionSpace::ERestrictorTypes`), with default and scripted kinds merged.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelRestriction {
  /// No restriction.
  None,
  /// Keeps restricted objects out.
  Out,
  /// Keeps restricted objects in.
  In,
}

impl From<u8> for LevelRestriction {
  /// Maps restrictor types 1 and 5 to `Out`, 2 and 4 to `In`, and anything else to `None`.
  fn from(restrictor_type: u8) -> Self {
    match restrictor_type {
      1 | 5 => Self::Out,
      2 | 4 => Self::In,
      _ => Self::None,
    }
  }
}
