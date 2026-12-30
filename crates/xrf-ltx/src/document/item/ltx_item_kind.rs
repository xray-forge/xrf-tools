use crate::document::{LtxKeyOperation, LtxSectionOperation};

/// Content of a statement.
///
/// Every statement occupies one line, so a gap between consecutive spans is a run of blank lines, which have no kind of
/// their own. A whitespace-only line counts as blank.
///
/// The parser borrows text from the input (`S = &str`); a kept document owns it as `Box<str>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LtxItemKind<S = Box<str>> {
  /// A whole-line comment, without its leading `;` or `//`.
  Comment { text: S },
  /// An `#include` naming one file or one wildcard mask.
  Include { path: S, comment: Option<S> },
  /// A section header, with its parents and the operation its prefix asks for.
  Section {
    name: S,
    operation: LtxSectionOperation,
    parents: Box<[S]>,
    comment: Option<S>,
  },
  /// A field line; `value` is `None` for a bare key, which differs from an empty value.
  Key {
    name: S,
    value: Option<S>,
    operation: LtxKeyOperation,
    comment: Option<S>,
  },
}

impl From<LtxItemKind<&str>> for LtxItemKind {
  fn from(kind: LtxItemKind<&str>) -> Self {
    match kind {
      LtxItemKind::Comment { text } => Self::Comment { text: Box::from(text) },
      LtxItemKind::Include { path, comment } => Self::Include {
        path: Box::from(path),
        comment: comment.map(Box::from),
      },
      LtxItemKind::Section {
        name,
        operation,
        parents,
        comment,
      } => Self::Section {
        name: Box::from(name),
        operation,
        parents: parents.iter().copied().map(Box::from).collect(),
        comment: comment.map(Box::from),
      },
      LtxItemKind::Key {
        name,
        value,
        operation,
        comment,
      } => Self::Key {
        name: Box::from(name),
        value: value.map(Box::from),
        operation,
        comment: comment.map(Box::from),
      },
    }
  }
}
