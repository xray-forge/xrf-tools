use std::sync::Arc;

use xrf_editor_core::session::SessionSnapshot;
use xrf_level_presentation::LevelRenderSource;
use xrf_level_source::SelectedLevel;

use crate::render::ShownSource;

/// A level's source follows its session keeping the textures it resolved.
impl ShownSource for LevelRenderSource {
  type Value = SelectedLevel;

  fn get_snapshot(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    self.get_level()
  }

  fn follow(&self, next: Arc<SessionSnapshot<SelectedLevel>>) -> Self {
    Self::follow(self, next)
  }
}
