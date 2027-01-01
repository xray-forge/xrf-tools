use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_body::SkeletonSource;
use xrf_level_source::{SpawnVisualReader, SpawnVisuals};
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::XraySearch;
use xrf_visual::AnimatedSkeleton;

/// Source of skinned visuals from the tree's shared models, without an open level.
pub(crate) struct GameTreeVisualSource {
  reader: SpawnVisualReader,
}

impl GameTreeVisualSource {
  /// Creates a source that reads through `search`.
  pub(crate) fn new(search: XraySearch) -> Self {
    Self {
      reader: SpawnVisualReader::new(Arc::new(SpawnVisuals::new()), search, XrayTextureScope::shared()),
    }
  }
}

impl SkeletonSource for GameTreeVisualSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.reader.read_skeleton(visual).map(Arc::new)
  }
}
