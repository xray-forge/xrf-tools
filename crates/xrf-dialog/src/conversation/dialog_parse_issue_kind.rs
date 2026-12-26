/// Kind of content the parser reads but the schema does not describe.
///
/// Reading never fails on these, since shipped dialog data holds all of them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DialogParseIssueKind {
  /// An element the schema does not define at this level.
  UnknownElement,
  /// An attribute the schema does not define at this level.
  UnknownAttribute,
  /// A `dialog` or `phrase` with no `id`, which cannot be addressed and is skipped.
  MissingId,
  /// A `priority` attribute that is not an integer; the dialog is kept without one.
  InvalidPriority,
}
