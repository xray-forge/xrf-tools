/// Field that decides a relation, with the name of the definition that holds it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationSource<'a> {
  /// Line of `regards` of the holder or its base, for the target or its base.
  Regards { name: &'a str, target: &'a str },
  /// Field `others` of the holder or its base.
  Others { name: &'a str },
  /// Field `from_others` of the target or its base.
  FromOthers { name: &'a str },
  /// No field: nothing is said, which makes 0.
  Undeclared,
}

impl RelationSource<'_> {
  /// Returns whether no line names the pair, so that a default decides.
  pub const fn is_default(&self) -> bool {
    !matches!(self, Self::Regards { .. })
  }

  /// Returns the field as a definition file of `kind` has it, such as `[faction.dolg] regards.freedom`, or `None`
  /// when no field decides.
  pub fn describe(&self, kind: &str) -> Option<String> {
    match self {
      Self::Regards { name, target } => Some(format!("[{kind}.{name}] regards.{target}")),
      Self::Others { name } => Some(format!("[{kind}.{name}] others")),
      Self::FromOthers { name } => Some(format!("[{kind}.{name}] from_others")),
      Self::Undeclared => None,
    }
  }
}
