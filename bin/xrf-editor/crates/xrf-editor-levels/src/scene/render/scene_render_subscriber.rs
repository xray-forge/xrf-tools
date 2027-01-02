use std::sync::{Arc, MutexGuard};

use xrf_editor_core::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetMountState};
use xrf_editor_core::session::{SessionChange, SessionRootChange, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_renderer_contract::RenderSceneId;
use xrf_world::{World, WorldLevelParts, WorldSceneSource};

use crate::render::ShownSource;
use crate::report::SceneReport;
use crate::scene::{SceneRenderParts, SceneRenderSource, SelectedScene, SelectedScenes, ShownScenes};

/// Moves each shown scene to its session's next snapshot after a commit, keeping the renderer scene's id.
///
/// - A kept scene reloads only what its stale parts feed.
/// - A scene read again reloads everything it draws. It has no sectors, so nothing is streamed again.
/// - A scene being read, left stale or failed stays as drawn, since its session kept that snapshot.
pub(crate) struct SceneRenderSubscriber {
  pub scenes: SelectedScenes,
  pub shown: ShownScenes,
  pub world: WorldState,
}

impl SceneRenderSubscriber {
  /// Moves one session's scene as `change` requires; does nothing when no viewport shows it.
  fn follow(&self, change: &SessionChange) {
    let Some(shown) = self.shown.find_source(change.session_id) else {
      return;
    };
    let reload: WorldLevelParts = match &change.root {
      SessionRootChange::Kept => SceneRenderParts::select_reload(&change.stale_parts),
      SessionRootChange::Derived => SceneRenderParts::select_drawn(),
      SessionRootChange::Deriving => {
        SceneReport::follow_deriving(shown.get_scene());

        return;
      }
      SessionRootChange::Stale | SessionRootChange::Failed { .. } => {
        SceneReport::follow_kept(shown.get_scene(), change.revision.get());

        return;
      }
    };
    // Another commit may already have moved the session past the snapshot of `change`.
    let Some(next) = self
      .scenes
      .require(change.session_id)
      .ok()
      .filter(|next: &Arc<SessionSnapshot<SelectedScene>>| next.revision >= change.revision)
    else {
      return;
    };
    let key: String = SceneRenderSource::format_scene_key(change.session_id);
    let source: Arc<SceneRenderSource> = Arc::new(shown.follow(next));
    let drawn: Arc<dyn WorldSceneSource> = Arc::clone(&source) as Arc<dyn WorldSceneSource>;
    let mut world: MutexGuard<'_, World> = self.world.lock();
    let scene: Option<RenderSceneId> = world.reload_scene(&key, drawn, reload);

    drop(world);

    // Without a scene to take the new source, the drawn one stays.
    if scene.is_some() {
      self.shown.set_source(&source);
    }

    SceneReport::followed(source.get_scene(), change.revision.get(), scene, reload);
  }
}

impl AssetChangeSubscriber for SceneRenderSubscriber {
  fn take_change(&self, _: &AssetMountState, event: &AssetChangeEvent) {
    for change in &event.sessions {
      self.follow(change);
    }
  }
}
