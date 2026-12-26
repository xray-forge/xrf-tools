use xrf_build_info::BuildInfo;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::logging::UiLog;

/// State created before Tauri runs and managed before any plugin, since every plugin's setup builds on it.
pub(crate) struct ApplicationFoundation {
  pub build: BuildInfo,
  /// The process's one pool, which the renderer's loaders run on too.
  pub execution: ExecutionState,
  pub directories: EditorDirectories,
  /// UI log of the run, opened with the logger beside the run's log file, and closed when either file did not open.
  pub ui_log: UiLog,
}
