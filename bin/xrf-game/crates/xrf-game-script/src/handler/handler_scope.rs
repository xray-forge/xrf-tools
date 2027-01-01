/// Objects whose events a handler is called for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HandlerScope {
  /// Those that a script subscribed it to. It is called before every handler of the other scope.
  Object,
  Global,
}
