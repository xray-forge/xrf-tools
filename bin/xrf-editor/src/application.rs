//! The composition root: what the application is assembled from, and what is in place before its first command runs.

use std::process::ExitCode;
use std::sync::Arc;

use tauri::{App, Builder, Manager, RunEvent, Runtime, Window, WindowEvent, Wry};
use xrf_build_info::{BuildInfo, build_info};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::directories::{CompilerLibraries, EditorDirectories};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_editor_core::logging::{EditorLogSetup, UiLog};
use xrf_editor_core::session::SessionScopes;
use xrf_editor_core::transport::TransportServer;
use xrf_editor_core::window::{WindowCloseApprovals, WindowHandles, WindowReveals};
use xrf_editor_system::StartupLog;
use xrf_job::ExecutionRequest;
use xrf_logging::ProcessStart;

use crate::application_failure::ApplicationFailure;
use crate::application_foundation::ApplicationFoundation;
use crate::ipc::registry::transport_routes;
use crate::plugins::domain_plugins;
use crate::window::MainWindow;

/// Assemble the application from its plugins and hand control to Tauri, logging from the moment its configuration
/// names where; a failure before any window is said aloud and ends the process with failure.
pub(crate) fn run() -> ExitCode {
  #[expect(
    clippy::disallowed_types,
    reason = "Tauri's generated context builds its tables with the standard map"
  )]
  let context = tauri::generate_context!();

  // Recorded by this binary's build script, so it describes the binary rather than whichever crate reads it.
  let build: BuildInfo = build_info!();

  let ui_log: UiLog = EditorLogSetup::install(&context.config().identifier, build.version);

  StartupLog::write(&build);

  // One pool for the process, managed before any plugin's setup, since the renderer's loaders run on it too.
  let execution: ExecutionState = match ExecutionState::new(ExecutionRequest::Auto) {
    Ok(execution) => execution,
    Err(error) => return ApplicationFailure::report(&format!("Cannot start the application's worker pool: {error}")),
  };

  log::info!(
    "Execution: {} worker(s) ({})",
    execution.get_plan().get_workers(),
    execution.get_plan().get_origin().as_str()
  );

  let directories: EditorDirectories = EditorDirectories::for_identifier(&context.config().identifier);
  let builder: Builder<Wry> = Builder::default()
    .plugin(tauri_plugin_fs::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_shell::init());

  log::info!("Registering domain plugins");

  let foundation: ApplicationFoundation = ApplicationFoundation {
    build,
    execution,
    directories,
    ui_log,
  };
  let built: Result<App<Wry>, tauri::Error> = assemble(builder, foundation)
    .setup(|application| {
      application.manage(CompilerLibraries::locate(
        application.path().resource_dir().ok().as_deref(),
      ));
      // Before the window, which asks where the transport listens as its page loads.
      TransportServer::start(application, transport_routes())?;
      MainWindow::build(application)?;

      Ok(())
    })
    .build(context);

  // A plugin's setup, the transport or the window failing ends the build here, before anything is on screen.
  let application: App<Wry> = match built {
    Ok(application) => application,
    Err(error) => return ApplicationFailure::report(&format!("Cannot start the application: {error}")),
  };

  application.run(|_, event| match event {
    RunEvent::ExitRequested { code, .. } => log::info!("Application exit requested, code {code:?}"),
    // The last line a log gets, so one that ends without it ended without the application exiting.
    RunEvent::Exit => log::info!("Exiting application after {:.1?}", ProcessStart::get_uptime()),
    _ => {}
  });

  ExitCode::SUCCESS
}

/// The domain plugins over the shared state their setups build on: the foundation, asset state, session scopes, cache,
/// window registries and jobs, all managed before any plugin, and the store plugin the preferences open through,
/// registered first. A destroyed window releases every scope its pages held.
fn assemble<R: Runtime>(builder: Builder<R>, foundation: ApplicationFoundation) -> Builder<R> {
  let ApplicationFoundation {
    build,
    execution,
    directories,
    ui_log,
  } = foundation;
  let builder: Builder<R> = builder.plugin(tauri_plugin_store::Builder::default().build());
  // Closed documents are dropped on the pool, so neither a command nor the event loop waits for a level to go.
  let scopes: SessionScopes = SessionScopes::new(execution.get_pool());
  // Every client's cache in one, where the application has a data directory to keep it in.
  let builder: Builder<R> = match directories.get_cache() {
    Some(cache) => builder.manage(cache),
    None => builder,
  };
  let builder: Builder<R> = builder
    .manage(build)
    .manage(execution)
    .manage(AssetMountState::new())
    .manage(ContentStore::default())
    .manage(scopes)
    .manage(directories)
    .manage(ui_log)
    .manage(WindowHandles::default())
    .manage(WindowCloseApprovals::default())
    .manage(WindowReveals::default())
    .manage(Arc::new(JobRegistry::new()).start_reporting())
    .on_window_event(|window: &Window<R>, event: &WindowEvent| {
      if matches!(event, WindowEvent::Destroyed) {
        let label: &str = window.label();
        let released: usize = window.state::<SessionScopes>().release_window(label);

        log::info!("Window '{label}' went, releasing the {released} opening(s) its pages held");
      }
    });

  domain_plugins().into_iter().fold(builder, Builder::plugin)
}

#[cfg(test)]
mod tests {
  use std::num::NonZeroUsize;
  use std::sync::Arc;

  use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
  use tauri::{App, Manager};
  use xrf_build_info::{BuildInfo, build_info};
  use xrf_editor_archives::ArchiveSubjects;
  use xrf_editor_audio::{AudioFocus, AudioSettingsStore, PreviewTransports};
  use xrf_editor_configs::ConfigsProjects;
  use xrf_editor_core::assets::AssetMountState;
  use xrf_editor_core::content::ContentStore;
  use xrf_editor_core::directories::EditorDirectories;
  use xrf_editor_core::execution::ExecutionState;
  use xrf_editor_core::jobs::JobRegistry;
  use xrf_editor_core::logging::UiLog;
  use xrf_editor_core::session::SessionScopes;
  use xrf_editor_core::window::{WindowCloseApprovals, WindowHandles, WindowReveals};
  use xrf_editor_dialogs::DialogProjects;
  use xrf_editor_externs::ExternsProjects;
  use xrf_editor_levels::{SelectedLevels, SelectedScenes, ShownLevels, ShownScenes};
  use xrf_editor_render::{RenderDeviceWatchers, RenderViewports, Renderer, TextureReloads, ViewportShows, WorldState};
  use xrf_editor_spawn::SpawnFiles;
  use xrf_editor_sprite_equipment::EquipmentSpriteDocuments;
  use xrf_editor_system::MachineProbeState;
  use xrf_editor_textures::{TextureBrowses, TextureDocuments};
  use xrf_editor_translations::TranslationProjects;
  use xrf_editor_visuals::{VisualBrowses, VisualModels, VisualPoses};
  use xrf_job::ExecutionRequest;

  use super::assemble;
  use crate::application_foundation::ApplicationFoundation;

  /// A plugin whose setup misses what it builds on fails the build, and a unit no setup manages fails here, so an order
  /// or a unit gone wrong shows before any command asks. The transport and the window, which the running application
  /// sets up after the plugins, are not built here.
  #[test]
  fn every_plugin_sets_up_over_the_state_managed_before_it() {
    let execution: ExecutionState =
      ExecutionState::new(ExecutionRequest::Workers(NonZeroUsize::new(2).expect("two workers"))).expect("pool starts");
    let foundation: ApplicationFoundation = ApplicationFoundation {
      build: build_info!(),
      execution,
      directories: EditorDirectories::new(None),
      ui_log: UiLog::closed(),
    };
    let application: App<MockRuntime> = assemble(mock_builder(), foundation)
      .build(mock_context(noop_assets()))
      .expect("every plugin to set up");

    assert!(application.try_state::<BuildInfo>().is_some());
    assert!(application.try_state::<ExecutionState>().is_some());
    assert!(application.try_state::<AssetMountState>().is_some());
    assert!(application.try_state::<ContentStore>().is_some());
    assert!(application.try_state::<SessionScopes>().is_some());
    assert!(application.try_state::<EditorDirectories>().is_some());
    assert!(application.try_state::<UiLog>().is_some());
    assert!(application.try_state::<WindowHandles>().is_some());
    assert!(application.try_state::<WindowCloseApprovals>().is_some());
    assert!(application.try_state::<WindowReveals>().is_some());
    assert!(application.try_state::<Arc<JobRegistry>>().is_some());
    assert!(application.try_state::<Renderer>().is_some());
    assert!(application.try_state::<WorldState>().is_some());
    assert!(application.try_state::<ViewportShows>().is_some());
    assert!(application.try_state::<RenderViewports>().is_some());
    assert!(application.try_state::<TextureReloads>().is_some());
    assert!(application.try_state::<RenderDeviceWatchers>().is_some());
    assert!(application.try_state::<xrf_audio::AudioServer>().is_some());
    assert!(application.try_state::<AudioFocus>().is_some());
    assert!(application.try_state::<AudioSettingsStore>().is_some());
    assert!(application.try_state::<PreviewTransports>().is_some());
    assert!(application.try_state::<SelectedLevels>().is_some());
    assert!(application.try_state::<SelectedScenes>().is_some());
    assert!(application.try_state::<ShownLevels>().is_some());
    assert!(application.try_state::<ShownScenes>().is_some());
    assert!(application.try_state::<VisualModels>().is_some());
    assert!(application.try_state::<VisualPoses>().is_some());
    assert!(application.try_state::<VisualBrowses>().is_some());
    assert!(application.try_state::<TextureBrowses>().is_some());
    assert!(application.try_state::<TextureDocuments>().is_some());
    assert!(application.try_state::<ConfigsProjects>().is_some());
    assert!(application.try_state::<TranslationProjects>().is_some());
    assert!(application.try_state::<ArchiveSubjects>().is_some());
    assert!(application.try_state::<ExternsProjects>().is_some());
    assert!(application.try_state::<DialogProjects>().is_some());
    assert!(application.try_state::<SpawnFiles>().is_some());
    assert!(application.try_state::<EquipmentSpriteDocuments>().is_some());
    assert!(application.try_state::<MachineProbeState>().is_some());

    application.state::<RenderViewports>().shut_down();
    application.state::<PreviewTransports>().shut_down();
  }
}
