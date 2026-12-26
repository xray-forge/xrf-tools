/// Number of times an argument may be given.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandPresence {
  /// Exactly once; a line or values without it are refused.
  Required,
  /// Once or left out, which leaves the default to the command; a keyword left out is false.
  Optional,
  /// Any number of times, including none, as a list.
  Repeated,
}
