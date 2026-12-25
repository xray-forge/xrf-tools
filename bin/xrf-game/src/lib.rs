//! Game binary library: arguments and the launch plan read from them, the game's description of its interfaces,
//! directories, crash reports, logging, the runs' assembly, which opens a game of `xrf-game-state`'s simulation and
//! plays it through `xrf-game-presentation` with `xrf-game-tools`' developer tools, and the process around them, kept
//! apart from `main` for testing. Drawing settings live in `xrf-game-settings`.

pub(crate) mod arguments;
pub(crate) mod crash;
pub(crate) mod description;
pub(crate) mod directories;
pub(crate) mod launch;
pub(crate) mod logging;
pub(crate) mod process;
pub(crate) mod run;
#[cfg(test)]
mod tests;

pub use crate::arguments::game_arguments::GameArguments;
pub use crate::arguments::game_mode_argument::GameModeArgument;
pub use crate::arguments::game_verb_argument::GameVerbArgument;
pub use crate::arguments::game_window_input_argument::GameWindowInputArgument;
pub use crate::crash::game_crash_handler::GameCrashHandler;
pub use crate::crash::game_crash_report::GameCrashReport;
pub use crate::crash::game_crash_reports::GameCrashReports;
pub use crate::description::game_definition_docs::GameDefinitionDocs;
pub use crate::description::game_describer::GameDescriber;
pub use crate::directories::game_directories::GameDirectories;
pub use crate::launch::game_console_plan::GameConsolePlan;
pub use crate::launch::game_launch_answer::GameLaunchAnswer;
pub use crate::launch::game_launch_plan::GameLaunchPlan;
pub use crate::launch::game_launch_run::GameLaunchRun;
pub use crate::launch::game_replay_mode::GameReplayMode;
pub use crate::launch::game_replay_plan::GameReplayPlan;
pub use crate::launch::game_tree_options::GameTreeOptions;
pub use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
pub use crate::launch::windowed::game_window_options::GameWindowOptions;
pub use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
pub use crate::launch::windowed::game_windowed_start::GameWindowedStart;
pub use crate::logging::game_log::GameLog;
pub use crate::logging::game_log_setup::GameLogSetup;
pub use crate::process::game_process::GameProcess;
