use std::sync::Arc;

use xrf_audio::{AudioAssetSource, AudioSceneFrame, AudioSceneGeometry};

/// Sound frame drawn by a burst, at burst time, with the scene's sound and wall sources, so the burst session plays
/// like the live one.
pub struct BurstSoundFrame {
  pub frame: Box<AudioSceneFrame>,
  pub assets: Arc<dyn AudioAssetSource>,
  pub geometry: Arc<dyn AudioSceneGeometry>,
}
