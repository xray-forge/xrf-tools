use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_level_source::{LevelSpawnVisualsPart, SelectedLevel};
use xrf_math::Aabb;
use xrf_session::SessionSnapshot;
use xrf_vfs::{XraySearch, XrayVfsHost};
use xrf_visual::AnimatedSkeleton;

/// Visuals of the played level: skeletons for creature bodies and prop shells, and bounding boxes. Reads go through the
/// level's `LevelSpawnVisualsPart`, shared with the drawn level, so each `.ogf` and motion
/// library is parsed once.
pub(crate) struct GameVisualSource {
  pub(crate) level: Arc<SessionSnapshot<SelectedLevel>>,
  pub(crate) host: Arc<XrayVfsHost>,
}

impl GameVisualSource {
  /// Returns a search over the level's roots.
  fn search(&self) -> XrfResult<XraySearch> {
    self.host.search(&self.level.roots)
  }
}

impl SkeletonSource for GameVisualSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    let search: XraySearch = self.search()?;

    LevelSpawnVisualsPart::with_reader(&self.level, &search, |visuals| visuals.read_skeleton(visual)).map(Arc::new)
  }
}

impl ShellSource for GameVisualSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    SkeletonSource::read_skeleton(self, visual)
  }

  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    let search: XraySearch = self.search()?;

    LevelSpawnVisualsPart::with_reader(&self.level, &search, |visuals| visuals.read_bounds(visual))
  }
}
