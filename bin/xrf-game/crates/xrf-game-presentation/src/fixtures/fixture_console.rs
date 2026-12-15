use std::fmt::Debug;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use xrf_game_command::{CommandDeclaration, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_settings::GameSettingsStore;
use xrf_game_ui::UiMainMenuAsk;

use crate::console::context::game_console_play::GameConsolePlay;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::play::game_flow_stage::GameFlowStage;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::screen::game_main_menu::GameMainMenu;
use crate::view::game_camera_manager::GameCameraManager;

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

/// Lists every line the main menu's buttons send, over a game and over none, its Start and New game at each
/// difficulty.
pub fn list_menu_lines() -> Vec<String> {
  [true, false]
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
