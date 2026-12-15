/// How a command's argument is given: once, once or not at all, or any number of times.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandPresence {
  /// Always given: a line or values without it are refused.
  Required,
  /// Given once or left out, the command taking its own default; a keyword left out is false.
  Optional,
  /// Given any number of times, none included, as a list.
  Repeated,
}
