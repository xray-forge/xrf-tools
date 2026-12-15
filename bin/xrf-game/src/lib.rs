//! Game binary library: arguments and the launch plan read from them, the game's description of its interfaces, directories, logging, the window and presentation, the developer tools, and the
//! run that opens a game of `xrf-game-state`'s simulation and feeds its state to the world, kept apart from `main` for
//! testing. Drawing settings live in `xrf-game-settings`.

pub(crate) mod arguments;
pub(crate) mod catalog;
pub(crate) mod console;
pub(crate) mod crash;
pub(crate) mod description;
pub(crate) mod directories;
pub(crate) mod hud;
pub(crate) mod input;
pub(crate) mod launch;
pub(crate) mod layer;
pub(crate) mod level;
pub(crate) mod load;
pub(crate) mod logging;
pub(crate) mod overlay;
pub(crate) mod read;
pub(crate) mod render;
pub(crate) mod run;
pub(crate) mod save;
pub(crate) mod screen;
pub(crate) mod screenshot;
pub(crate) mod sound;
#[cfg(test)]
mod tests;
pub(crate) mod tools;
pub(crate) mod view;
pub(crate) mod visual;
pub(crate) mod weather;

pub use crate::arguments::game_arguments::GameArguments;
pub use crate::arguments::game_mode_argument::GameModeArgument;
pub use crate::arguments::game_verb_argument::GameVerbArgument;
pub use crate::arguments::game_window_input_argument::GameWindowInputArgument;
pub use crate::console::flight::game_console_source::GameConsoleSource;
pub use crate::crash::game_crash_handler::GameCrashHandler;
pub use crate::crash::game_crash_report::GameCrashReport;
pub use crate::crash::game_crash_reports::GameCrashReports;
pub use crate::description::game_describer::GameDescriber;
pub use crate::directories::game_directories::GameDirectories;
pub use crate::input::game_action::GameAction;
pub use crate::input::game_bindings::GameBindings;
pub use crate::input::game_controls::GameControls;
pub use crate::input::game_input_key::GameInputKey;
pub use crate::input::game_key_names::GameKeyNames;
pub use crate::launch::game_launch_endpoint::GameLaunchEndpoint;
pub use crate::launch::game_launch_plan::GameLaunchPlan;
pub use crate::launch::game_launch_run::GameLaunchRun;
pub use crate::launch::game_replay_mode::GameReplayMode;
pub use crate::launch::game_replay_plan::GameReplayPlan;
pub use crate::launch::game_window_options::GameWindowOptions;
pub use crate::logging::game_log::GameLog;
pub use crate::logging::game_log_setup::GameLogSetup;
pub use crate::render::game_view::GameView;
pub use crate::run::game_quit_reason::GameQuitReason;
pub use crate::run::game_run::GameRun;
pub use crate::run::game_run_end::GameRunEnd;
pub use crate::sound::game_sound::GameSound;
pub use crate::sound::game_sound_cues::GameSoundCues;
pub use crate::view::game_camera_manager::GameCameraManager;
pub use crate::view::game_free_flight::GameFreeFlight;
pub use crate::view::game_view_provider::GameViewProvider;
pub use crate::view::game_view_target::GameViewTarget;
