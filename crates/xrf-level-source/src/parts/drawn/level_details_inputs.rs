use std::sync::Arc;

use xray_level::LevelDetailsFile;
use xrf_collections::HashSet;

use crate::parts::{LevelCollisionForm, LevelTextureReference};

/// Inputs of a level's grass, as its files hold them.
pub struct LevelDetailsInputs {
  pub details: LevelDetailsFile,
  /// Alpha below which a texel of each detail model is not drawn, in model order.
  pub cutoffs: Vec<f32>,
  /// Textures the detail models name.
  pub textures: Vec<LevelTextureReference>,
  pub collision: Arc<LevelCollisionForm>,
  /// Ids of the game materials that grass falls through.
  pub passable_materials: HashSet<u16>,
}
