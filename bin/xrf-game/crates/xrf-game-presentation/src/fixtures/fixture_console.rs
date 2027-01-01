use std::sync::{Arc, LazyLock, Mutex};

use xrf_game_command::{CommandArgumentError, CommandDeclaration, CommandValues};
use xrf_game_console::ConsoleReply;
use xrf_game_loop::GameLoop;
use xrf_game_server::fixtures::fixture_saves::save_context;
use xrf_game_server::{
  GameEventHistories, GameFlowStage, GameLoadArguments, GameLoadCommand, GameSaveArguments, GameSaveCommand,
  GameSaveContext, GameSavesDeleteArguments, GameSavesDeleteCommand, GameServerGame,
};
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::state;
use xrf_game_ui::UiMainMenuRequest;

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_presentation::StubView;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_main_menu_difficulties::GameMainMenuDifficulties;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;

/// Unchanged camera manager, for lines that read nothing of it.
pub static ACTOR_VIEW: LazyLock<Arc<GameCameraManager>> = LazyLock::new(|| Arc::new(GameCameraManager::default()));

/// HUD with every part shown.
pub static HUD_SHOWN: LazyLock<GameHudVisibility> = LazyLock::new(GameHudVisibility::default);

/// Main thread times with nothing timed.
pub static UNTIMED: LazyLock<GameMainTimes> = LazyLock::new(GameMainTimes::default);

/// Histories of a game that told nothing.
pub static NOTHING_TOLD: LazyLock<GameEventHistories> = LazyLock::new(GameEventHistories::default);

/// Save context of the test field, for lines that save nothing.
pub static SAVE_CONTEXT: LazyLock<Arc<GameSaveContext>> =
  LazyLock::new(|| Arc::new(save_context(&state().static_data)));

/// Creates the play state of a console line in a development run with a game played, no saves and nothing timed.
pub fn lend_play<'a>(
  settings: &'a mut GameSettingsStore,
  window_input: &'a mut GameWindowInput,
) -> GameConsolePlay<'a> {
  GameConsolePlay {
    source: GameConsoleSource::Drawer,
    settings,
    window_input,
    hud_visibility: &HUD_SHOWN,
    main_times: &UNTIMED,
    flow: GameFlowStage::Playing,
    is_loading: false,
    levels: Vec::new(),
    actions: GameInputActions::default(),
    saves: None,
    frame: None,
    is_development: true,
  }
}

/// Runs `line` in `console` with default settings and window input.
///
/// A running `game_loop` is lent with `camera_manager` and still weather and music.
pub fn run_line(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  line: &str,
) -> ConsoleReply {
  run_lent(game_loop, camera_manager, |play, game| {
    console.execute(play, game, line)
  })
}

/// Runs command `name` with `values` in `console`, as the bridge does, in the same context as `run_line`.
pub fn run_values(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  name: &str,
  values: &CommandValues,
) -> ConsoleReply {
  run_lent(game_loop, camera_manager, |play, game| {
    console.execute_values(play, game, name, values)
  })
}

/// Runs `execute` with default settings and window input, and with `game_loop` when it runs.
fn run_lent(
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  execute: impl FnOnce(GameConsolePlay<'_>, Option<GameConsoleGame<'_>>) -> ConsoleReply,
) -> ConsoleReply {
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut weather: GameWeather = GameWeather::default();
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  execute(
    lend_play(&mut settings, &mut window_input),
    game_loop.map(|game_loop| GameConsoleGame {
      server: GameServerGame {
        game_loop,
        histories: &NOTHING_TOLD,
        save_context: &SAVE_CONTEXT,
      },
      weather: GameConsoleWeather {
        weather: &mut weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view: &StubView },
      frame_times: &frame_times,
      camera_manager,
    }),
  )
}

/// Lists every line the player's screens and keys send: the main menu's buttons and presets, the menu key's switches,
/// and the saves window's save, load and deletion. The presets are of the state fixtures' difficulties.
pub fn list_screen_lines() -> Vec<String> {
  let menu: Vec<String> = [true, false]
    .into_iter()
    .flat_map(|is_over_game| GameMainMenu::create_items(is_over_game, vec![String::from("gameplay:master")]))
    .filter_map(|item| match item.request {
      UiMainMenuRequest::Line(line) => Some(line),
      UiMainMenuRequest::Saves | UiMainMenuRequest::Preset { .. } => None,
    })
    .collect();
  let switches: [Result<String, CommandArgumentError>; 3] =
    [Some(true), Some(false), None].map(|switch| GameMenuCommand::create_line(&GameMenuArguments { switch }));
  let preset: Result<String, CommandArgumentError> = GameMainMenuDifficulties::create_line("gameplay", "master");
  let saves: [Result<String, CommandArgumentError>; 3] = [
    GameSaveCommand::create_line(&GameSaveArguments {
      name: Some(String::from("menu test")),
    }),
    GameLoadCommand::create_line(&GameLoadArguments {
      name: Some(String::from("menu test")),
    }),
    GameSavesDeleteCommand::create_line(&GameSavesDeleteArguments {
      name: String::from("menu test"),
    }),
  ];

  menu
    .into_iter()
    .chain(
      switches
        .into_iter()
        .chain([preset])
        .chain(saves)
        .map(|line| line.expect("a menu or save line in its bounds")),
    )
    .collect()
}
