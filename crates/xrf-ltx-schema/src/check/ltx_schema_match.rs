/// Result of the check of a text, with what it leaves for its caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LtxSchemaMatch<'a> {
  /// The text is a value of its type.
  Checked,
  /// The text names something that `schema` governs, which the caller looks up.
  Reference { schema: &'a str, name: &'a str },
  /// The text names a section, which the caller looks up.
  Section { name: &'a str },
  /// Only the game can check the text.
  Unchecked,
}
