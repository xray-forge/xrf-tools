use xrf_game_overlay::OverlayImageLease;

/// State of one of the `GamePictures`.
pub(crate) enum GamePicture {
  /// Requested from the worker.
  Making,
  /// Leased and last requested at update `used`.
  Shown { lease: OverlayImageLease, used: u64 },
  /// Could not be made; not requested again until the pictures start over.
  Failed,
}
