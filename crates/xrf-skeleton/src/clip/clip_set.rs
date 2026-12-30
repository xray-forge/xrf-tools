use crate::clip::clip::Clip;
use crate::clip::clip_mask::ClipMask;
use crate::clip::clip_track_source::ClipTrackSource;

/// Clips of one file, which any skeleton with bones of these names can play.
pub struct ClipSet {
  pub clips: Vec<Clip>,
  /// Parts of the body that [`Clip::mask`] names.
  pub masks: Vec<ClipMask>,
  /// Name of the bone that each track of a clip moves.
  pub bones: Vec<String>,
  pub tracks: Box<dyn ClipTrackSource>,
}
