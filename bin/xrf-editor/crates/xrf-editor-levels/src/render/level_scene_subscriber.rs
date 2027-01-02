use std::sync::{Arc, MutexGuard};

use xrf_editor_core::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetMountState};
use xrf_editor_core::session::{SessionChange, SessionRootChange, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_level_presentation::{LevelPresentationReport, LevelRenderParts, LevelRenderSource};
use xrf_level_source::SelectedLevel;
use xrf_renderer_contract::RenderSceneId;
use xrf_world::{World, WorldLevelParts, WorldSceneSource};

use crate::level::SelectedLevels;
use crate::render::ShownLevels;

/// Moves each shown level's scene to its session's next snapshot after a commit.
///
/// - A kept level reloads only what its stale parts feed.
/// - A level read again, or whose geometry or surfaces moved, is streamed again.
/// - A level being read, left stale or failed stays as drawn, since its session kept that snapshot.
pub(crate) struct LevelSceneSubscriber {
  pub levels: SelectedLevels,
  pub shown: ShownLevels,
  pub world: WorldState,
}

impl LevelSceneSubscriber {
  /// Moves one session's scene as `change` requires; does nothing when no viewport shows it.
  fn follow(&self, assets: &AssetMountState, change: &SessionChange) {
    let Some(shown) = self.shown.find_source(change.session_id) else {
      return;
    };
    // Moved geometry or surfaces require the sectors to be packed again, so the level is streamed from a new source.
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
    // Another commit may already have moved the session past the snapshot of `change`.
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
    let drawn: Arc<dyn WorldSceneSource> = Arc::clone(&source) as Arc<dyn WorldSceneSource>;
    let mut world: MutexGuard<'_, World> = self.world.lock();
    let scene: Option<RenderSceneId> = match step {
      SceneStep::Afresh => world.reopen_scene(&key, drawn),
      SceneStep::Reload(reload) => world.reload_scene(&key, drawn, reload),
    };

    drop(world);

    // Without a scene to take the new source, the drawn one stays.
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

/// Way a shown session's scene moves to its next snapshot.
#[derive(Clone, Copy)]
enum SceneStep {
  /// Streams the scene from a new source, with its sectors packed again.
  Afresh,
  /// Continues with the next snapshot, reloading only these parts.
  Reload(WorldLevelParts),
}

impl SceneStep {
  /// Returns the reloaded parts, or `None` for a scene streamed again.
  fn get_reload(self) -> Option<WorldLevelParts> {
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
