use xrf_game_command::{CommandAvailability, CommandKind, CommandNoArguments};
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_presentation::GameConsole;
use xrf_game_presentation::fixtures::fixture_console::read_back;

use crate::tests::fixtures::console;
use crate::tools::devtools::commands::game_inspect_command::{GameInspectArguments, GameInspectCommand};
use crate::tools::devtools::commands::game_panel_command::{GamePanelArguments, GamePanelCommand};
use crate::tools::devtools::commands::game_tools_command::{GameToolsArguments, GameToolsCommand};
use crate::tools::draw::commands::game_draw_command::{GameDrawArguments, GameDrawCommand};
use crate::tools::draw::commands::game_view_debug_command::{GameViewDebugArguments, GameViewDebugCommand};
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::tools::timing::commands::game_timings_frame_command::{GameTimingsFrameArguments, GameTimingsFrameCommand};
use crate::tools::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::tools::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// Every registered command, each declared, by its whole name with the availability it states, the console's and the
/// tools' alike.
const DECLARED: [(&str, CommandAvailability); 70] = [
  ("alife", CommandAvailability::Development),
  ("alife events", CommandAvailability::Development),
  ("alife status", CommandAvailability::Development),
  ("attack", CommandAvailability::Development),
  ("bind", CommandAvailability::Release),
  ("camera free", CommandAvailability::Development),
  ("camera goto", CommandAvailability::Development),
  ("camera pose", CommandAvailability::Development),
  ("draw", CommandAvailability::Development),
  ("find", CommandAvailability::Development),
  ("hooks", CommandAvailability::Development),
  ("inspect", CommandAvailability::Development),
  ("inventory", CommandAvailability::Development),
  ("inventory drop", CommandAvailability::Development),
  ("inventory give", CommandAvailability::Development),
  ("inventory move", CommandAvailability::Development),
  ("inventory put", CommandAvailability::Development),
  ("inventory quick_slot", CommandAvailability::Development),
  ("inventory quick_use", CommandAvailability::Development),
  ("inventory take", CommandAvailability::Development),
  ("inventory use", CommandAvailability::Development),
  ("inventory wield", CommandAvailability::Development),
  ("load", CommandAvailability::Release),
  ("log level", CommandAvailability::Development),
  ("menu", CommandAvailability::Release),
  ("music", CommandAvailability::Development),
  ("music list", CommandAvailability::Development),
  ("music set", CommandAvailability::Development),
  ("noclip", CommandAvailability::Development),
  ("panel", CommandAvailability::Development),
  ("patrol list", CommandAvailability::Development),
  ("patrol walk", CommandAvailability::Development),
  ("pause", CommandAvailability::Release),
  ("quit", CommandAvailability::Release),
  ("rules", CommandAvailability::Release),
  ("rules difficulty", CommandAvailability::Release),
  ("save", CommandAvailability::Release),
  ("saves", CommandAvailability::Release),
  ("saves delete", CommandAvailability::Release),
  ("screenshot", CommandAvailability::Release),
  ("settings list", CommandAvailability::Release),
  ("settings save", CommandAvailability::Release),
  ("spawn", CommandAvailability::Development),
  ("start", CommandAvailability::Release),
  ("state_check", CommandAvailability::Development),
  ("status", CommandAvailability::Development),
  ("step", CommandAvailability::Development),
  ("stop", CommandAvailability::Release),
  ("time", CommandAvailability::Development),
  ("time factor", CommandAvailability::Development),
  ("timings frame", CommandAvailability::Development),
  ("timings main", CommandAvailability::Development),
  ("timings tick", CommandAvailability::Development),
  ("tools", CommandAvailability::Development),
  ("travel", CommandAvailability::Development),
  ("view debug", CommandAvailability::Development),
  ("weapon", CommandAvailability::Development),
  ("weapon aim", CommandAvailability::Development),
  ("weapon ammo", CommandAvailability::Development),
  ("weapon fire", CommandAvailability::Development),
  ("weapon lower", CommandAvailability::Development),
  ("weapon mode_next", CommandAvailability::Development),
  ("weapon mode_prev", CommandAvailability::Development),
  ("weapon release", CommandAvailability::Development),
  ("weapon reload", CommandAvailability::Development),
  ("weather", CommandAvailability::Development),
  ("weather fx", CommandAvailability::Development),
  ("weather list", CommandAvailability::Development),
  ("weather set", CommandAvailability::Development),
  ("window_input", CommandAvailability::Release),
];

/// The tools' commands; presentation's own are read back in its crate.
#[test]
fn reads_every_declared_tools_commands_built_line_back_to_its_arguments() {
  for switch in [Some(true), Some(false), None] {
    read_back::<GameToolsCommand>(&GameToolsArguments { switch });

    for name in DevtoolsPanelKind::ALL.map(Some).into_iter().chain([None]) {
      read_back::<GamePanelCommand>(&GamePanelArguments { name, switch });
    }

    for kind in GameDrawKind::ALL.map(Some).into_iter().chain([None]) {
      read_back::<GameDrawCommand>(&GameDrawArguments { kind, switch });
    }
  }

  for view in GameDebugView::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameViewDebugCommand>(&GameViewDebugArguments { view });
  }

  for id in [0, 12, CommandKind::MOST_WHOLE.unsigned_abs()] {
    read_back::<GameInspectCommand>(&GameInspectArguments { id });
  }

  for seconds in [Some(0.5), Some(10.0), None] {
    read_back::<GameTimingsFrameCommand>(&GameTimingsFrameArguments { seconds });
  }

  read_back::<GameTimingsTickCommand>(&CommandNoArguments {});
  read_back::<GameTimingsMainCommand>(&CommandNoArguments {});
}

#[test]
fn declares_every_registered_command_with_the_availability_it_states() {
  let console: GameConsole = console();
  let registered: Vec<(&str, CommandAvailability)> = console
    .list_commands()
    .map(|command| (command.name.as_str(), command.availability))
    .collect();

  assert_eq!(registered, DECLARED);
  assert_eq!(
    console.find_availability("help"),
    Some(CommandAvailability::Release),
    "the console's own help is declared too"
  );
}

/// A command is exposed by its declaration alone, registered by its own system with the call it names: no list kept
/// elsewhere, so the bridge lists a tool for each from the description. The tools expose none: the assembled console
/// exposes only the camera group's `camera pose`, which presentation's own tests hold without the tools.
#[test]
fn registers_each_exposed_command_with_the_call_its_declaration_names_by_its_own_system() {
  let exposed: Vec<String> = console()
    .list_commands()
    .filter_map(|command| {
      command
        .exposure
        .map(|exposure| format!("{} as {}", command.name, exposure.call))
    })
    .collect();

  assert_eq!(exposed, ["camera pose as pose"]);
}
