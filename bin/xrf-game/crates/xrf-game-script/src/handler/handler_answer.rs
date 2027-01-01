/// Answer of a handler that runs before an event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandlerAnswer {
  /// The event goes on to the next handler, as this one left it.
  Continue,
  /// The event does not happen, and no later handler is asked.
  Refuse,
}
