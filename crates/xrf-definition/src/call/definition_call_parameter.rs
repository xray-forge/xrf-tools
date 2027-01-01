/// Parameter of a call: a field of the record that the call stands for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefinitionCallParameter<'a> {
  pub name: &'a str,
  /// Whether the call may leave it out.
  pub is_optional: bool,
  /// Whether it holds values under names of the author's, each of which the call gives by that name.
  pub is_map: bool,
}
