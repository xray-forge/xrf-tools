/// Reason a view resets the state its units carry between frames.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ViewRestart {
  /// Motion restart (`SceneView::restart_motion`): every clock, easing, noise turn and history starts from nothing, as
  /// on the first frame, so two sequences from one time draw alike.
  Motion,
  /// Camera cut, declared or guessed (`ResolveFeature::next_motion`): no history is read and the exposure takes its
  /// next measure whole, while clocks and the other easings run on.
  Cut,
  /// Lighting cut under a continuous camera (`RenderViewFrame::lighting_cuts`): nothing lit by the old lighting is read
  /// and the exposure takes its next measure whole. History of the level's shape alone, clocks and the other easings
  /// run on.
  Light,
}
