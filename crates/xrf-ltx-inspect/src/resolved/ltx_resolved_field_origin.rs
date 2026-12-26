use serde::Serialize;
use xrf_ltx::LtxFieldOrigin;

/// Origin of a resolved field's value.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LtxResolvedFieldOrigin {
  /// Written in the body of the section that holds it.
  Declared { file: Option<String> },
  /// Inherited from `section`, the ancestor that writes the value rather than the parent the header names.
  Inherited { section: String, file: Option<String> },
  /// Won by load order, under a dialect that ranks statements.
  Loaded {
    file: String,
    depth: i32,
    operation: String,
  },
  /// Not recorded, because the resolution was not asked for origins.
  Unrecorded,
}

impl From<Option<&LtxFieldOrigin>> for LtxResolvedFieldOrigin {
  fn from(origin: Option<&LtxFieldOrigin>) -> Self {
    match origin {
      None => Self::Unrecorded,
      Some(LtxFieldOrigin::Declared { file }) => Self::Declared {
        file: file.as_deref().map(String::from),
      },
      Some(LtxFieldOrigin::Inherited { section, file }) => Self::Inherited {
        file: file.as_deref().map(String::from),
        section: String::from(&**section),
      },
      Some(LtxFieldOrigin::Loaded { file, depth, operation }) => Self::Loaded {
        depth: *depth,
        file: String::from(&**file),
        operation: String::from(&**operation),
      },
    }
  }
}
