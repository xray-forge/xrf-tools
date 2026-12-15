use xrf_game_command::{CommandKind, CommandNoArguments};
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_presentation::fixtures::fixture_console::read_back;

use crate::devtools::commands::game_inspect_command::{GameInspectArguments, GameInspectCommand};
use crate::devtools::commands::game_panel_command::{GamePanelArguments, GamePanelCommand};
use crate::devtools::commands::game_tools_command::{GameToolsArguments, GameToolsCommand};
use crate::draw::commands::game_draw_command::{GameDrawArguments, GameDrawCommand};
use crate::draw::commands::game_view_debug_command::{GameViewDebugArguments, GameViewDebugCommand};
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::timing::commands::game_timings_frame_command::{GameTimingsFrameArguments, GameTimingsFrameCommand};
use crate::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// The tools' commands; presentation's own are read back in its crate, and the assembled console's declarations in the
/// root's.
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
