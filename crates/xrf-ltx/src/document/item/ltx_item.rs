use crate::document::{LtxItemKind, LtxSpan};

/// Statement of an LTX file, with its position.
///
/// A key belongs to the nearest section header above it in the [`crate::LtxDocument`]. `S` is the text type, as
/// [`LtxItemKind`] says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LtxItem<S = Box<str>> {
  pub kind: LtxItemKind<S>,
  pub span: LtxSpan,
}

impl<S: AsRef<str>> LtxItem<S> {
  pub(crate) fn new(kind: LtxItemKind<S>, span: LtxSpan) -> Self {
    Self { kind, span }
  }

  /// Returns the path and comment of an `#include`, or `None` for any other statement.
  pub fn as_include(&self) -> Option<(&str, Option<&str>)> {
    match &self.kind {
      LtxItemKind::Include { path, comment } => Some((path.as_ref(), comment.as_ref().map(AsRef::as_ref))),
      _ => None,
    }
  }

  /// Returns whether this statement carries a DLTX operation prefix, which standard resolution refuses.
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
