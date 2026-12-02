use std::sync::Arc;

use xrf_audio::{AudioAssetSource, AudioSceneFrame, AudioSceneGeometry};

/// Sound frame drawn by a sequence, at sequence time, with the scene's sound and wall sources, so the sequence session
/// plays like the live one.
pub struct SequenceSoundFrame {
  pub frame: Box<AudioSceneFrame>,
  pub assets: Arc<dyn AudioAssetSource>,
  pub geometry: Arc<dyn AudioSceneGeometry>,
}
