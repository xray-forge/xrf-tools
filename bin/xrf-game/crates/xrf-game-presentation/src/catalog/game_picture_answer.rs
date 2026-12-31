use xrf_game_overlay::OverlayImage;

/// Finished picture, or `None` when it could not be made.
pub(crate) struct GamePictureAnswer<K> {
  pub(crate) key: K,
  pub(crate) image: Option<OverlayImage>,
}
