/// A key the tools read whatever holds input, as X-Ray's console key works over every screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevtoolsKey {
  /// Opens or shuts the console drawer.
  Console,
  /// Asks tools mode switched.
  Tools,
  /// Asks the pause switched.
  Pause,
}
