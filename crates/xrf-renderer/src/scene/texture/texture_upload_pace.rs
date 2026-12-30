/// Pace at which finished texture loads are copied and bound.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextureUploadPace {
  /// Everything at once, while a level loads under a cover or a capture waits for its textures.
  Loading,
  /// Only as much a frame as leaves its time even.
  Play,
}
