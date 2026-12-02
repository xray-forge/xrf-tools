#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PlatformMouseButton {
  Left,
  Middle,
  Right,
  /// First side button, usually back.
  Back,
  /// Second side button, usually forward.
  Forward,
}
