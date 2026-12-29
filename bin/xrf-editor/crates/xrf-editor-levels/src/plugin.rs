use tauri::plugin::TauriPlugin;
use tauri::webview::{PageLoadEvent, PageLoadPayload};
use tauri::{AppHandle, Manager, RunEvent, Runtime, State, Webview, WindowEvent};
use xrf_audio::AudioServer;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionScopes};
use xrf_editor_render::WorldState;
use xrf_level_presentation::LevelRenderParts;
use xrf_level_source::OpenedLevel;

use crate::level::SelectedLevels;
use crate::render::{LevelSceneSubscriber, ShownLevels};
use crate::scene::{OpenedScene, SceneRenderSource, SceneRenderSubscriber, SelectedScenes, ShownScenes};
use crate::viewer::recording::LevelRecordings;

/// The `levels` plugin: compiled levels and Level Editor scenes opened as documents and shown in viewports, and the
/// level viewer's captures and exports.
///
/// It must be set up after the audio and render plugins. A window's recording stops when its page reloads or the window
/// closes.
pub struct LevelsPlugin;

impl LevelsPlugin {
  /// Builds the plugin, whose setup manages the open levels and scenes and their render sources.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::levels::builder()
      .setup(|application, _| {
        let assets: State<'_, AssetMountState> = application.state::<AssetMountState>();
        let world: WorldState = application
          .try_state::<WorldState>()
          .ok_or("The render plugin is set up before the levels plugin, whose shown levels its world draws")?
          .inner()
          .clone();
        // A commit keeps the parts of a level it did not touch. When it moves one of the level's files, the level is
        // read again on the pool, which takes seconds a save must not wait for.
        let levels: SelectedLevels = SelectedLevels::new("level", &application.state::<SessionScopes>())
          .with_deferred_derivation(
            &assets,
            application.state::<ExecutionState>().get_pool(),
            |current, assets| OpenedLevel::derive(current, assets.get_host()).map_err(|error| error.to_string()),
          )
          .with_view_parts(LevelRenderParts::VIEW_PARTS)
          .with_close_listener(Self::new_close_listener(&world, LevelRenderParts::format_scene_key));
        // A scene is read again on the pool in the same way.
        let scenes: SelectedScenes = SelectedScenes::new("scene", &application.state::<SessionScopes>())
          .with_deferred_derivation(
            &assets,
            application.state::<ExecutionState>().get_pool(),
            OpenedScene::derive,
          )
          .with_close_listener(Self::new_close_listener(&world, SceneRenderSource::format_scene_key));
        // Shown levels play through the server of the audio plugin, which is set up before the domains.
        let shown: ShownLevels = ShownLevels::new(application.state::<AudioServer>().inner().clone());
        let shown_scenes: ShownScenes = ShownScenes::default();

        // The picture of a shown level or scene follows its session.
        assets.add_subscriber(LevelSceneSubscriber {
          levels: levels.clone(),
          shown: shown.clone(),
          world: world.clone(),
        });
        assets.add_subscriber(SceneRenderSubscriber {
          scenes: scenes.clone(),
          shown: shown_scenes.clone(),
          world,
        });

        application.manage(levels);
        application.manage(scenes);
        application.manage(shown);
        application.manage(shown_scenes);
        application.manage(LevelRecordings::default());

        Ok(())
      })
      .on_page_load(Self::on_page_load)
      .on_event(Self::on_event)
      .build()
  }

  /// Returns a close listener that makes `world` forget the scene of each closed session, whose key `format_key` gives.
  fn new_close_listener(
    world: &WorldState,
    format_key: fn(SessionId) -> String,
  ) -> impl Fn(SessionId) + Send + Sync + 'static {
    let world: WorldState = world.clone();

    move |session_id| world.lock().forget_scene(&format_key(session_id))
  }

  /// Stops a window's recording when a page starts loading, since the page that would stop it is gone.
  fn on_page_load<R: Runtime>(webview: &Webview<R>, payload: &PageLoadPayload<'_>) {
    if payload.event() == PageLoadEvent::Started {
      Self::release_window(webview.app_handle(), webview.window().label());
    }
  }

  /// Stops a destroyed window's recording.
  fn on_event<R: Runtime>(application: &AppHandle<R>, event: &RunEvent) {
    if let RunEvent::WindowEvent {
      label,
      event: WindowEvent::Destroyed,
      ..
    } = event
    {
      Self::release_window(application, label);
    }
  }

  fn release_window<R: Runtime>(application: &AppHandle<R>, window: &str) {
    if let (Some(recordings), Some(world)) = (
      application.try_state::<LevelRecordings>(),
      application.try_state::<WorldState>(),
    ) {
      recordings.release_window(window, &world);
    }
  }
}
