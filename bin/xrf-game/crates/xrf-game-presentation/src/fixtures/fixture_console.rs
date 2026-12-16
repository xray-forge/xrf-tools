use std::fmt::Debug;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use xrf_game_command::{CommandDeclaration, CommandNoArguments, CommandRefusal, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_loop::GameLoop;
use xrf_game_server::{GameAlifeHistory, GameServerGame};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_ui::UiMainMenuAsk;

use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_presentation::StubView;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::play::game_flow_stage::GameFlowStage;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screen::game_main_menu::GameMainMenu;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;

/// Unchanged camera manager for lends that read nothing of it.
pub static ACTOR_VIEW: LazyLock<Arc<GameCameraManager>> = LazyLock::new(|| Arc::new(GameCameraManager::default()));

/// Main thread times with nothing timed, for lends.
pub static UNTIMED: LazyLock<GameMainTimes> = LazyLock::new(GameMainTimes::default);

/// Empty A-Life history for lends that read nothing of it.
pub static NOTHING_TOLD: LazyLock<GameAlifeHistory> = LazyLock::new(GameAlifeHistory::default);

/// Creates the play lend for a console line over `settings`, `extensions` and `window_input`, with a game played in a
/// development run.
pub fn lend_play<'a>(
  settings: &'a mut GameSettingsStore,
  extensions: &'a mut GameExtensions,
  window_input: &'a mut GameWindowInput,
) -> GameConsolePlay<'a> {
  GameConsolePlay {
    settings,
    window_input,
    extensions,
    flow: GameFlowStage::Playing,
    levels: Vec::new(),
    is_development: true,
  }
}

/// Runs `line` in `console` with default settings, window input and no extension, plus `game_loop` with still weather
/// and music and `camera_manager` when it runs.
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

/// Runs command `name` with `values` in `console`, as the bridge calls an exposed command, against what `run_line`
/// lends a line.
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

/// Runs `execute` against default settings, window input and no extension, plus `game_loop` with still weather and
/// music and `camera_manager` when it runs.
fn run_lent(
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  execute: impl FnOnce(GameConsolePlay<'_>, Option<GameConsoleGame<'_>>) -> ConsoleReply,
) -> ConsoleReply {
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = GameExtensions::default();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut weather: GameWeather = GameWeather::default();
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  execute(
    lend_play(&mut settings, &mut extensions, &mut window_input),
    game_loop.map(|game_loop| GameConsoleGame {
      server: GameServerGame {
        game_loop,
        alife_history: &NOTHING_TOLD,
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

/// Polls `reply` until answered, as play does each frame, failing after five seconds.
pub fn wait_line(reply: &mut ConsoleReply) -> ConsoleAnswer {
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  loop {
    if let Some(answer) = reply.try_answer(Instant::now()) {
      return answer.clone();
    }

    assert!(Instant::now() < deadline, "the reply never came");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Lists every line the player's screens and keys send: the main menu's buttons over a game and over none, its Start
/// and New game at each difficulty, the menu key's switches, and the saves window's save, load, deletion and listing.
pub fn list_screen_lines() -> Vec<String> {
  let menu: Vec<String> = [true, false]
    .into_iter()
    .flat_map(|is_over_game| {
      Difficulty::ALL
        .into_iter()
        .flat_map(move |difficulty| GameMainMenu::create_items(is_over_game, difficulty))
    })
    .filter_map(|item| match item.ask {
      UiMainMenuAsk::Line(line) => Some(line),
      UiMainMenuAsk::Saves | UiMainMenuAsk::Difficulty => None,
    })
    .collect();
  let switches: [Result<String, CommandRefusal>; 3] =
    [Some(true), Some(false), None].map(|switch| GameMenuCommand::create_line(&GameMenuArguments { switch }));
  let saves: [Result<String, CommandRefusal>; 4] = [
    GameSaveCommand::create_line(&GameSaveArguments {
      name: Some(String::from("menu test")),
    }),
    GameLoadCommand::create_line(&GameLoadArguments {
      name: Some(String::from("menu test")),
    }),
    GameSavesDeleteCommand::create_line(&GameSavesDeleteArguments {
      name: String::from("menu test"),
    }),
    GameSavesCommand::create_line(&CommandNoArguments {}),
  ];

  menu
    .into_iter()
    .chain(
      switches
        .into_iter()
        .chain(saves)
        .map(|line| line.expect("a menu or save line in its bounds")),
    )
    .collect()
}

/// Builds `C`'s line with `arguments` as the tools do, then reads the words after its name back against its signature
/// into its arguments, which are `arguments` again.
pub fn read_back<C: CommandDeclaration>(arguments: &C::Arguments)
where
  C::Arguments: Debug + PartialEq,
{
  let line: String = C::create_line(arguments).expect("a line in its bounds");
  let name: String = C::signature().format_name();
  let words: &str = line
    .strip_prefix(name.as_str())
    .unwrap_or_else(|| panic!("'{line}' starts with {name}"));
  let values: CommandValues = CommandValues::read_words(&C::signature(), words)
    .unwrap_or_else(|refusal| panic!("'{line}' is refused: {refusal}"));

  assert_eq!(&C::read_arguments(&values).expect("its arguments"), arguments, "{line}");
}
