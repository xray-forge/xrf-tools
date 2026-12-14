use std::sync::{Arc, MutexGuard};

use xrf_editor_core::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetMountState};
use xrf_editor_core::session::{SessionChange, SessionRootChange, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_level_presentation::{LevelPresentationReport, LevelRenderParts, LevelRenderSource};
use xrf_level_source::SelectedLevel;
use xrf_renderer_contract::{LevelParts, RenderSceneId};
use xrf_world::{World, WorldLevelSource};

use crate::level::SelectedLevels;
use crate::render::ShownLevels;

/// Moves the scene of each level shown along with its session through every commit, in the backend: a kept value's
/// scene goes on from the next snapshot, reading again only what its stale parts fed; a value derived again streams
/// afresh; one being derived, left stale or failed stays as it is drawn, since its session kept the snapshot it was
/// drawn from.
pub(crate) struct LevelSceneSubscriber {
  pub levels: SelectedLevels,
  pub shown: ShownLevels,
  pub world: WorldState,
}

impl LevelSceneSubscriber {
  /// Moves one session's scene as `change` says; nothing where nothing shows the session, or nothing about it moved.
  fn follow(&self, assets: &AssetMountState, change: &SessionChange) {
    let Some(shown) = self.shown.find_source(change.session_id) else {
      return;
    };
    // A kept level whose geometry or surfaces moved streams afresh as a derived one does: its sectors are packed anew.
    let step: SceneStep = match &change.root {
      SessionRootChange::Kept | SessionRootChange::Derived if change.is_view_renewed => SceneStep::Afresh,
      SessionRootChange::Kept | SessionRootChange::Derived => {
        SceneStep::Reload(LevelRenderParts::select_reload(&change.stale_parts))
      }
      SessionRootChange::Deriving => {
        LevelPresentationReport::follow_deriving(&shown.get_level().source);

        return;
      }
      SessionRootChange::Stale | SessionRootChange::Failed { .. } => {
        LevelPresentationReport::follow_kept(&shown.get_level().source, change.revision.get());

        return;
      }
    };
    // The snapshot the change left, or a later one where another commit moved the session on since.
    let Some(next) = self
      .levels
      .require(change.session_id)
      .ok()
      .filter(|next: &Arc<SessionSnapshot<SelectedLevel>>| next.revision >= change.revision)
    else {
      return;
    };
    let key: String = LevelRenderParts::format_scene_key(change.session_id);
    let source: Arc<LevelRenderSource> = match step {
      SceneStep::Afresh => Arc::new(self.shown.build_source(next, assets)),
      SceneStep::Reload(_) => Arc::new(shown.follow(next)),
    };
    let drawn: Arc<dyn WorldLevelSource> = Arc::clone(&source) as Arc<dyn WorldLevelSource>;
    let mut world: MutexGuard<'_, World> = self.world.lock();
    let scene: Option<RenderSceneId> = match step {
      SceneStep::Afresh => world.reopen_scene(&key, drawn),
      SceneStep::Reload(reload) => world.reload_scene(&key, drawn, reload),
    };

    drop(world);

    // Only a scene holds the next source; one nothing took leaves the source drawn before in place.
    if scene.is_some() {
      self.shown.set_source(&source);
    }

    LevelPresentationReport::followed(
      &source.get_level().source,
      change.revision.get(),
      scene,
      step.get_reload(),
    );
  }
}

/// How a shown session's scene moves to its next snapshot.
#[derive(Clone, Copy)]
enum SceneStep {
  /// Streamed afresh from a new source, its sectors packed anew.
  Afresh,
  /// Gone on from the next snapshot, reading again these parts alone.
  Reload(LevelParts),
}

impl SceneStep {
  /// The parts read again, none for a scene streamed afresh.
  fn get_reload(self) -> Option<LevelParts> {
    match self {
      Self::Afresh => None,
      Self::Reload(reload) => Some(reload),
    }
  }
}

impl AssetChangeSubscriber for LevelSceneSubscriber {
  fn take_change(&self, assets: &AssetMountState, event: &AssetChangeEvent) {
    for change in &event.sessions {
      self.follow(assets, change);
    }
  }
}
