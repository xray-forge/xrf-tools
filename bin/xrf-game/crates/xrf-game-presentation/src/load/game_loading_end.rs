/// End of a load's wait for its cut (`GameLoadingCut::find_end`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadingEnd {
  /// The view drew the load's cut whole on its ready level.
  Settled,
  /// The level is ready and its cut declared while the view draws nothing; the first frame drawn later is a cut.
  Unseen,
}
