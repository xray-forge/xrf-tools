use std::sync::{Arc, MutexGuard};

use xrf_editor_core::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetMountState};
use xrf_editor_core::session::{SessionChange, SessionRootChange, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_renderer_contract::{LevelParts, RenderSceneId};
use xrf_world::{World, WorldLevelSource};

use crate::render::ShownSource;
use crate::report::SceneReport;
use crate::scene::{SceneRenderParts, SceneRenderSource, SelectedScene, SelectedScenes, ShownScenes};

/// Moves the scene of each scene session shown through every commit, in the backend: a kept or derived value's scene
/// goes on from the next snapshot under the same id, reading again only what its stale parts fed, everything it draws
/// where the value was derived again; one being derived, left stale or failed stays as it is drawn, since its session
/// kept the snapshot it was drawn from. A scene has no sectors, so nothing it draws needs streaming afresh.
pub(crate) struct SceneRenderSubscriber {
  pub scenes: SelectedScenes,
  pub shown: ShownScenes,
  pub world: WorldState,
}

impl SceneRenderSubscriber {
  /// Moves one session's scene as `change` says; nothing where nothing shows the session, or nothing about it moved.
  fn follow(&self, change: &SessionChange) {
    let Some(shown) = self.shown.find_source(change.session_id) else {
      return;
    };
    let reload: LevelParts = match &change.root {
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
    // The snapshot the change left, or a later one where another commit moved the session on since.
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
    let drawn: Arc<dyn WorldLevelSource> = Arc::clone(&source) as Arc<dyn WorldLevelSource>;
    let mut world: MutexGuard<'_, World> = self.world.lock();
    let scene: Option<RenderSceneId> = world.reload_scene(&key, drawn, reload);

    drop(world);

    // Only a scene holds the next source; one nothing took leaves the source drawn before in place.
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
