use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_body::SkeletonSource;
use xrf_level_source::{SpawnVisualReader, SpawnVisuals};
use xrf_material::XrayTextureScope;
use xrf_vfs::XraySearch;
use xrf_visual::AnimatedSkeleton;

/// Boned visuals as the tree's shared meshes hold them, with no level open.
pub(crate) struct GameTreeVisualSource {
  reader: SpawnVisualReader,
}

impl GameTreeVisualSource {
  /// Creates a source reading through `search`.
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
