/// How a load's wait for its cut ended (`GameLoadingCut::find_end`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadingEnd {
  /// The view drew the load's own cut whole on its ready level.
  Settled,
  /// The level is ready and its cut declared while the view draws nothing: nobody sees a frame, and the first drawn
  /// after is a cut.
  Unseen,
}
