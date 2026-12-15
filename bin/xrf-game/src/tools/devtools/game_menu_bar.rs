use std::collections::BTreeSet;

use xrf_game_devtools::{DevtoolsMenu, DevtoolsMenuBar, DevtoolsMenuItem, DevtoolsPanelKind, DevtoolsWeatherPanel};
use xrf_game_state::GamePauseReason;
use xrf_game_wire::{CommandDeclaration, CommandNoArguments, CommandRefusal};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::pace::game_pause_arguments::GamePauseArguments;
use crate::console::commands::pace::game_pause_command::GamePauseCommand;
use crate::console::commands::pace::game_step_arguments::GameStepArguments;
use crate::console::commands::pace::game_step_command::GameStepCommand;
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::tools::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_commands::GamePanelCommands;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_commands::GameDrawCommands;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::tools::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;

/// Game side of the tools menu bar: builds its menus while tools mode is on, handing them over only when changed, and
/// returns clicks as console lines run as tool lines. Menus: General (save, window input, screenshots, quit), Panels
/// (each panel, open ones checked), Time (pause and steps of 1, 10 and 100 ticks), and View (free camera, drawn kinds
/// and debug views).
#[derive(Debug, Default)]
pub(crate) struct GameMenuBar {
  menu_bar: DevtoolsMenuBar,
}

impl GameMenuBar {
  /// Fills the menu bar from `lent`, rebuilding the menus each fill and handing them over only when they differ.
  pub(crate) fn fill(&mut self, context: &GameMenuBarContext<'_>) {
    let is_paused: bool = context
      .pace
      .is_some_and(|pace| pace.is_still_by(GamePauseReason::DEVELOPER));
    let menus: Vec<DevtoolsMenu> = vec![
      Self::create_general_menu(context.is_window_input),
      Self::create_panels_menu(context.open),
      Self::create_time_menu(is_paused),
      Self::create_view_menu(
        context.view_target.get_flight().is_some(),
        context.drawn,
        context.debug_view,
      ),
    ];

    if self.menu_bar.get_menus() != menus.as_slice() {
      self.menu_bar.set_menus(menus);
    }
  }

  /// Lends the menu bar to the layer build.
  pub(crate) fn lend_menu_bar(&mut self) -> &mut DevtoolsMenuBar {
    &mut self.menu_bar
  }

  /// Takes items clicked since the last take as console lines.
  pub(crate) fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self
      .menu_bar
      .take_asked()
      .into_iter()
      .map(GamePanelAsk::Console)
      .collect()
  }

  /// Creates the Panels menu, checking panels in `open`.
  fn create_panels_menu(open: &BTreeSet<DevtoolsPanelKind>) -> DevtoolsMenu {
    DevtoolsMenu {
      title: String::from("Panels"),
      items: DevtoolsPanelKind::ALL
        .into_iter()
        .map(|kind| {
          let is_open: bool = open.contains(&kind);

          DevtoolsMenuItem {
            is_checked: is_open,
            ..DevtoolsMenuItem::new(kind.get_title(), GamePanelCommands::create_line(kind, !is_open))
          }
        })
        .collect(),
    }
  }

  /// Creates the General menu: save settings, window input (checked when `is_window_input`), clean and tools
  /// screenshots, and quit. An item whose line its command refuses, a declaration past its own bounds, is left out
  /// and logged as an error.
  fn create_general_menu(is_window_input: bool) -> DevtoolsMenu {
    let save: Result<DevtoolsMenuItem, CommandRefusal> = GameSettingsSaveCommand::create_line(&CommandNoArguments {})
      .map(|line| DevtoolsMenuItem::new("Save settings", line));
    let quit: Result<DevtoolsMenuItem, CommandRefusal> =
      GameQuitCommand::create_line(&CommandNoArguments {}).map(|line| DevtoolsMenuItem::new("Quit", line));
    let items: Vec<DevtoolsMenuItem> = [
      save,
      Ok(DevtoolsMenuItem {
        is_checked: is_window_input,
        ..DevtoolsMenuItem::new(
          "Window input",
          if is_window_input {
            GameInputCommands::OFF
          } else {
            GameInputCommands::ON
          },
        )
      }),
      Ok(DevtoolsMenuItem::new(
        "Screenshot",
        GameScreenshotCommands::create_line(GameScreenshotKind::Clean),
      )),
      Ok(DevtoolsMenuItem::new(
        "Screenshot with tools",
        GameScreenshotCommands::create_line(GameScreenshotKind::Tools),
      )),
      quit,
    ]
    .into_iter()
    .filter_map(|item| {
      item
        .inspect_err(|refusal: &CommandRefusal| log::error!("A General menu item's line is refused: {refusal}"))
        .ok()
    })
    .collect();

    DevtoolsMenu {
      title: String::from("General"),
      items,
    }
  }

  /// Creates the Time menu: pause, checked when `is_paused`, then steps that pause where they end. An item whose line
  /// its command refuses, a declaration disagreeing with the menu, is left out and logged as an error.
  fn create_time_menu(is_paused: bool) -> DevtoolsMenu {
    let pause: Result<String, CommandRefusal> = GamePauseCommand::create_line(&GamePauseArguments {
      switch: Some(!is_paused),
    });
    let steps: [Result<DevtoolsMenuItem, CommandRefusal>; 3] = DevtoolsWeatherPanel::STEPS.map(|ticks| {
      GameStepCommand::create_line(&GameStepArguments { ticks: Some(ticks) })
        .map(|line| DevtoolsMenuItem::new(format!("Step {ticks}"), line))
    });
    let items: Vec<DevtoolsMenuItem> = [pause.map(|line| DevtoolsMenuItem {
      is_checked: is_paused,
      ..DevtoolsMenuItem::new("Pause", line)
    })]
    .into_iter()
    .chain(steps)
    .filter_map(|item| {
      item
        .inspect_err(|refusal: &CommandRefusal| log::error!("A Time menu item's line is refused: {refusal}"))
        .ok()
    })
    .collect();

    DevtoolsMenu {
      title: String::from("Time"),
      items,
    }
  }

  /// Creates the View menu in three separated groups: free camera (checked when `is_free`), drawn kinds (checked when
  /// in `drawn`), and debug views (`shown` checked; clicking it returns to the normal picture).
  fn create_view_menu(is_free: bool, drawn: &BTreeSet<GameDrawKind>, shown: GameDebugView) -> DevtoolsMenu {
    let mut items: Vec<DevtoolsMenuItem> = vec![DevtoolsMenuItem {
      is_checked: is_free,
      ..DevtoolsMenuItem::new(
        "Free camera",
        if is_free {
          GameCameraCommands::LEAVE
        } else {
          GameCameraCommands::ENTER
        },
      )
    }];

    items.extend(GameDrawKind::ALL.into_iter().enumerate().map(|(index, kind)| {
      let is_drawn: bool = drawn.contains(&kind);

      DevtoolsMenuItem {
        is_checked: is_drawn,
        is_group_start: index == 0,
        ..DevtoolsMenuItem::new(kind.get_title(), GameDrawCommands::create_line(kind, !is_drawn))
      }
    }));
    items.extend(
      GameDebugView::ALL
        .into_iter()
        .filter(|view| view.is_offered())
        .enumerate()
        .map(|(index, view)| {
          let is_shown: bool = view == shown;
          let asked: GameDebugView = if is_shown { GameDebugView::Final } else { view };

          DevtoolsMenuItem {
            is_checked: is_shown,
            is_group_start: index == 0,
            ..DevtoolsMenuItem::new(view.get_title(), GameDrawCommands::create_debug_view_line(asked))
          }
        }),
    );

    DevtoolsMenu {
      title: String::from("View"),
      items,
    }
  }
}
