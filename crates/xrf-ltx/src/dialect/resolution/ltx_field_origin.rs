use std::sync::Arc;

/// Origin of a resolved field's value: its own section, an ancestor, or the file that won the load order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LtxFieldOrigin {
  /// Written in the body of the section that holds it.
  ///
  /// `file` is the config whose header declared that section, or `None` where the dialect recorded none.
  Declared { file: Option<Arc<str>> },
  /// Copied by inheritance from the section that writes it.
  ///
  /// `section` is the one that writes the value, not the parent the header names: with `[c]:b` and `[b]:a`, a field
  /// written in `a` reports `a`.
  Inherited { section: Arc<str>, file: Option<Arc<str>> },
  /// Won by load order, under a dialect that ranks statements.
  ///
  /// An unpatched base field under such a dialect is `Loaded` too, with its own file and depth and an empty operation.
  Loaded {
    /// Logical path of the winning file.
    file: Arc<str>,
    /// Load rank of the winning statement; negative for a patch file, which outranks the base tree.
    depth: i32,
    /// Prefix the value was written with: empty for a plain assignment, `>` for a list append.
    operation: Box<str>,
  },
}

impl LtxFieldOrigin {
  /// Returns the config the winning value is written in, where known.
  pub fn get_file(&self) -> Option<&str> {
    match self {
      Self::Declared { file } | Self::Inherited { file, .. } => file.as_deref(),
      Self::Loaded { file, .. } => Some(file),
    }
  }

  /// Returns the section an inherited field is written in.
  pub fn get_inherited_from(&self) -> Option<&str> {
    match self {
      Self::Inherited { section, .. } => Some(section),
      _ => None,
    }
  }

  /// Returns whether the field was inherited.
  pub fn is_inherited(&self) -> bool {
    matches!(self, Self::Inherited { .. })
  }

  /// Returns the winning statement's operation prefix, for a dialect that ranks statements.
  pub fn get_operation(&self) -> Option<&str> {
    match self {
      Self::Loaded { operation, .. } => Some(operation),
      _ => None,
    }
  }

  /// Returns the winning statement's load rank, for a dialect that ranks statements.
  pub fn get_depth(&self) -> Option<i32> {
    match self {
      Self::Loaded { depth, .. } => Some(*depth),
      _ => None,
    }
  }
}
