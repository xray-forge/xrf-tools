use crate::document::{LtxItemKind, LtxSpan};

/// One statement of an LTX file, with where it was written.
///
/// Statements are read in order off a [`crate::LtxDocument`], which also says what a statement cannot: which section a
/// key belongs to is the nearest header above it. `S` is how its text is held, as [`LtxItemKind`] says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LtxItem<S = Box<str>> {
  pub kind: LtxItemKind<S>,
  pub span: LtxSpan,
}

impl<S: AsRef<str>> LtxItem<S> {
  pub(crate) fn new(kind: LtxItemKind<S>, span: LtxSpan) -> Self {
    Self { kind, span }
  }

  /// The path and comment of an `#include`, or `None` for any other statement.
  pub fn as_include(&self) -> Option<(&str, Option<&str>)> {
    match &self.kind {
      LtxItemKind::Include { path, comment } => Some((path.as_ref(), comment.as_ref().map(AsRef::as_ref))),
      _ => None,
    }
  }

  /// Whether this statement carries a DLTX operation prefix.
  ///
  /// Standard resolution refuses these rather than treating a prefix as part of a name; no shipped config uses one as
  /// an ordinary key, so the reading is unambiguous.
  /// Whether this is a field line with no name, `= value`, which `CInifile::Load` reads into no section: it inserts a
  /// read-only config's field only when the field has a name. A document keeps the line for formatting; every lowering
  /// drops it.
  pub fn is_nameless_field(&self) -> bool {
    matches!(&self.kind, LtxItemKind::Key { name, .. } if name.as_ref().is_empty())
  }

  pub fn is_patch_operation(&self) -> bool {
    match &self.kind {
      LtxItemKind::Section { operation, .. } => operation.is_patch(),
      LtxItemKind::Key { operation, .. } => operation.is_patch(),
      _ => false,
    }
  }
}

impl From<LtxItem<&str>> for LtxItem {
  fn from(item: LtxItem<&str>) -> Self {
    Self {
      kind: LtxItemKind::from(item.kind),
      span: item.span,
    }
  }
}
