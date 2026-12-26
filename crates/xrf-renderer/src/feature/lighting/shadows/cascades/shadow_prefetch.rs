use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::sun_cascade::SunCascade;

/// A cascade's next static layer, drawn band by band into its hidden layer before a turning camera makes the shown one
/// stale.
///
/// It holds its fit, the scene contents at its first band, the count of bands drawn, and their turn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShadowPrefetch {
  pub fit: SunCascade,
  pub contents: usize,
  pub bands: u32,
  pub turn: TimeSliceTurn,
}
