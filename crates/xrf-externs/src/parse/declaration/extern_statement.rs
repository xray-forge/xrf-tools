use crate::parse::extern_source_location::ExternSourceLocation;
use crate::parse::parsed_extern::ParsedExtern;

/// Top-level `extern(key, value)` call: its key, its location and the names it publishes.
///
/// The names are the key itself or, for an object literal, one per property under the key, none when it is empty.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExternStatement {
  pub key: String,
  pub location: ExternSourceLocation,
  /// Whether the value is an object literal, which makes a table at the key that a later call can add to.
  pub is_table: bool,
  pub externs: Vec<ParsedExtern>,
}

impl ExternStatement {
  /// Returns whether the game would lose or fail one of two calls, `self` read before `later`.
  pub(crate) fn writes_over(&self, later: &Self) -> bool {
    let is_inside: bool = Self::is_within(&later.key, &self.key) && later.key != self.key;

    if !(Self::is_within(&self.key, &later.key) || Self::is_within(&later.key, &self.key)) {
      false
    } else if self.location.path != later.location.path {
      true
    } else {
      !(is_inside && self.is_table)
    }
  }

  /// Returns whether a key equals another or is a dotted path under it.
  fn is_within(key: &str, outer: &str) -> bool {
    key
      .strip_prefix(outer)
      .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
  }
}
