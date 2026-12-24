/// What a field left out means.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionPresence {
  /// A failure. A part has none of its own: what it holds decides.
  Required,
  /// Nothing: the field is unset, or its list empty.
  Optional,
  /// This text, as though it were written.
  Default(&'static str),
}
