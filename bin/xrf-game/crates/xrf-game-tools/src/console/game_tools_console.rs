use std::cell::{RefCell, RefMut};
use std::rc::Rc;

use xrf_game_command::{CommandAvailability, CommandSignature, CommandValues};
use xrf_game_console::{ConsoleCommand, ConsoleCommandInfo, ConsoleCompletion, ConsoleRegistry, ConsoleReply};
use xrf_game_presentation::{GameConsoleFamily, GameConsoleState, GameConsoleTools};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::crash::commands::game_crash_command::GameCrashCommand;
use crate::crash::commands::game_freeze_command::GameFreezeCommand;
use crate::crash::commands::game_lose_gpu_command::GameLoseGpuCommand;
use crate::devtools::commands::game_panel_commands::GamePanelCommands;
use crate::draw::commands::game_draw_commands::GameDrawCommands;
use crate::game_tools_state::GameToolsState;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;

/// Console of the assembled game: presentation's commands, the server's among them, with the tools' own beside them.
///
/// Presentation runs every line through it (`GameConsoleTools`). Every run holds the whole registry, so a release run
/// lists the tools' development commands and refuses them.
pub(crate) struct GameToolsConsole {
  registry: ConsoleRegistry<GameToolsFamily>,
  /// Tools' state, borrowed for each line; no other part may hold it while a line runs.
  state: Rc<RefCell<GameToolsState>>,
}

impl GameToolsConsole {
  /// Creates the console from presentation's registry `presentation` and the tools' `state`.
  pub(crate) fn new(presentation: ConsoleRegistry<GameConsoleFamily>, state: Rc<RefCell<GameToolsState>>) -> Self {
    let mut registry: ConsoleRegistry<GameToolsFamily> = presentation.wrap();

    GamePanelCommands::register(&mut registry);
    GameDrawCommands::register(&mut registry);
    GameTimingsCommands::register(&mut registry);
    registry.register(ConsoleCommand::of::<GameCrashCommand>());
    registry.register(ConsoleCommand::of::<GameFreezeCommand>());
    registry.register(ConsoleCommand::of::<GameLoseGpuCommand>());

    Self { registry, state }
  }
}

impl GameConsoleTools for GameToolsConsole {
  fn execute(&self, console: GameConsoleState<'_>, text: &str) -> ConsoleReply {
    let mut state: RefMut<'_, GameToolsState> = self.state.borrow_mut();

    self.registry.execute(
      &mut GameToolsLine {
        console,
        panels: &mut state.panels,
      },
      text,
    )
  }

  fn execute_values(&self, console: GameConsoleState<'_>, name: &str, values: &CommandValues) -> ConsoleReply {
    let mut state: RefMut<'_, GameToolsState> = self.state.borrow_mut();

    self.registry.execute_values(
      &mut GameToolsLine {
        console,
        panels: &mut state.panels,
      },
      name,
      values,
    )
  }

  fn complete(&self, console: GameConsoleState<'_>, line: &str) -> ConsoleCompletion {
    let mut state: RefMut<'_, GameToolsState> = self.state.borrow_mut();

    self.registry.complete(
      &GameToolsLine {
        console,
        panels: &mut state.panels,
      },
      line,
    )
  }

  fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    self.registry.list_infos()
  }

  fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.registry.find_signature(name)
  }

  fn find_availability(&self, text: &str) -> Option<CommandAvailability> {
    self.registry.find_availability(text)
  }
}
