use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::sun_cascade::SunCascade;

/// A cascade's next static layer, drawn band by band into its hidden layer ahead of the turn that would stale the one
/// shown: the fit it is drawn at, what the scene held when its first band was drawn, the bands drawn, and their turn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShadowPrefetch {
  pub fit: SunCascade,
  pub contents: usize,
  pub bands: u32,
  pub turn: TimeSliceTurn,
}
