/// Way in which a field holds parts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionCallHolder {
  /// One part, whose fields follow the field's name.
  Part,
  /// Parts, each under a number.
  List,
  /// Parts, each under a name of the author's.
  Map,
}
