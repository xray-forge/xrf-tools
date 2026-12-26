/// Key the tools read even while something else holds input, as X-Ray's console key works over every screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevtoolsKey {
  /// Opens or closes the console drawer.
  Console,
  /// Requests a switch of tools mode.
  Tools,
}
