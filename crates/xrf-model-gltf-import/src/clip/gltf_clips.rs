use xrf_error::XrfResult;
use xrf_skeleton::Clip;

use crate::clip::gltf_tracks::GltfTracks;

/// Clips of a glTF file with their keys, before one that is refused is reported.
pub(crate) struct GltfClips {
  /// Name of each bone.
  pub(crate) bones: Vec<String>,
  /// Each clip in turn, or the reason that it is refused.
  pub(crate) clips: Vec<XrfResult<Clip>>,
  pub(crate) tracks: GltfTracks,
}
