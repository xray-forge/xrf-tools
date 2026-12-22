/// Why a view starts again what its units carry from frame to frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ViewRestart {
  /// Its motion starts over (`SceneView::restart_motion`): every clock, easing, noise turn and history from nothing,
  /// as at its first frame, so two sequences from one time draw alike.
  Motion,
  /// Its camera cut away, as declared or guessed (`ResolveFeature::next_motion`): no history is read, and the
  /// exposure takes its next measure whole; clocks and the other easings run on.
  Cut,
  /// Its lighting cut to another over a camera that did not (`RenderViewFrame::lighting_cuts`): nothing lit by the
  /// lighting before is read, and the exposure takes its next measure whole; what holds the level's shape alone, its
  /// clocks and the other easings run on.
  Light,
}
