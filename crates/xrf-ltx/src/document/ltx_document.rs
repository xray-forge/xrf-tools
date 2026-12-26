use crate::document::{LtxCheck, LtxItem};

/// LTX file as written, before any dialect rule is applied to it.
///
/// A resolved [`crate::Ltx`], canonical formatting and the include list all come from this one parse. It records
/// statements without judging them: duplicate sections and includes are for a dialect to refuse, since DLTX allows some
/// of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LtxDocument {
  /// Statements in written order, comments included; blank lines have none.
  pub(crate) items: Vec<LtxItem>,
  /// Checks the leading comment block opted out of.
  pub(crate) skipped_checks: Vec<LtxCheck>,
  /// Authored line of each statement, in `items` order, or empty unless the parse was asked to keep them.
  pub(crate) source_lines: Vec<Box<str>>,
}

impl LtxDocument {
  /// Returns the statements in written order.
  pub fn get_items(&self) -> &[LtxItem] {
    &self.items
  }

  /// Returns whether this file opted out of a check.
  pub fn is_check_skipped(&self, check: LtxCheck) -> bool {
    self.skipped_checks.contains(&check)
  }

  /// Returns the files the `#include` statements name, in written order and with repeats.
  pub fn list_included(&self) -> Vec<&str> {
    self
      .items
      .iter()
      .filter_map(|item| item.as_include().map(|(path, _)| path))
      .collect()
  }

  /// Returns each statement's line as authored, indexed as [`Self::get_items`], or empty unless the parse was asked to
  /// keep them.
  pub fn get_source_lines(&self) -> &[Box<str>] {
    &self.source_lines
  }
}
