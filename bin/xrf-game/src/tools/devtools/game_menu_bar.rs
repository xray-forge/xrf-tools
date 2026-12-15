use std::collections::BTreeSet;

use xrf_game_command::{CommandDeclaration, CommandNoArguments, CommandRefusal};
use xrf_game_devtools::{DevtoolsMenu, DevtoolsMenuBar, DevtoolsMenuItem, DevtoolsPanelKind, DevtoolsWeatherPanel};
use xrf_game_state::GamePauseReason;

use crate::console::commands::camera::game_camera_free_command::{GameCameraFreeArguments, GameCameraFreeCommand};
use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::devtools::commands::game_panel_command::GamePanelCommand;
use crate::tools::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::draw::commands::game_draw_command::GameDrawCommand;
use crate::tools::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;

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

  /// Creates the Panels menu, checking panels in `open`. An item whose line its command refuses, a declaration
  /// disagreeing with the menu, is left out and logged as an error.
  fn create_panels_menu(open: &BTreeSet<DevtoolsPanelKind>) -> DevtoolsMenu {
    DevtoolsMenu {
      title: String::from("Panels"),
      items: DevtoolsPanelKind::ALL
        .into_iter()
        .filter_map(|kind| {
          let is_open: bool = open.contains(&kind);

          Self::keep(
            "Panels",
            GamePanelCommand::create_switch_line(kind, !is_open).map(|line| DevtoolsMenuItem {
              is_checked: is_open,
              ..DevtoolsMenuItem::new(kind.get_title(), line)
            }),
          )
        })
        .collect(),
    }
  }

  /// Keeps `item` of menu `menu`, or logs its line's refusal, a declaration disagreeing with the menu, as an error.
  fn keep(menu: &str, item: Result<DevtoolsMenuItem, CommandRefusal>) -> Option<DevtoolsMenuItem> {
    item
      .inspect_err(|refusal: &CommandRefusal| log::error!("A {menu} menu item's line is refused: {refusal}"))
      .ok()
  }

  /// Creates the General menu: save settings, window input (checked when `is_window_input`), clean and tools
  /// screenshots, and quit. An item whose line its command refuses, a declaration past its own bounds, is left out
  /// and logged as an error.
  fn create_general_menu(is_window_input: bool) -> DevtoolsMenu {
    let save: Result<DevtoolsMenuItem, CommandRefusal> = GameSettingsSaveCommand::create_line(&CommandNoArguments {})
      .map(|line| DevtoolsMenuItem::new("Save settings", line));
    let quit: Result<DevtoolsMenuItem, CommandRefusal> =
      GameQuitCommand::create_line(&CommandNoArguments {}).map(|line| DevtoolsMenuItem::new("Quit", line));
    let window_input: Result<DevtoolsMenuItem, CommandRefusal> =
      GameWindowInputCommand::create_line(&GameWindowInputArguments {
        switch: Some(!is_window_input),
      })
      .map(|line| DevtoolsMenuItem {
        is_checked: is_window_input,
        ..DevtoolsMenuItem::new("Window input", line)
      });
    let screenshot: Result<DevtoolsMenuItem, CommandRefusal> =
      GameScreenshotCommand::create_kind_line(GameScreenshotKind::Clean)
        .map(|line| DevtoolsMenuItem::new("Screenshot", line));
    let tools_screenshot: Result<DevtoolsMenuItem, CommandRefusal> =
      GameScreenshotCommand::create_kind_line(GameScreenshotKind::Tools)
        .map(|line| DevtoolsMenuItem::new("Screenshot with tools", line));
    let items: Vec<DevtoolsMenuItem> = [save, window_input, screenshot, tools_screenshot, quit]
      .into_iter()
      .filter_map(|item| Self::keep("General", item))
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
    .filter_map(|item| Self::keep("Time", item))
    .collect();

    DevtoolsMenu {
      title: String::from("Time"),
      items,
    }
  }

  /// Creates the View menu in three separated groups: free camera (checked when `is_free`), drawn kinds (checked when
  /// in `drawn`), and debug views (`shown` checked; clicking it returns to the normal picture). An item whose line its
  /// command refuses, a declaration disagreeing with the menu, is left out and logged as an error.
  fn create_view_menu(is_free: bool, drawn: &BTreeSet<GameDrawKind>, shown: GameDebugView) -> DevtoolsMenu {
    let mut items: Vec<Result<DevtoolsMenuItem, CommandRefusal>> = vec![
      GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(!is_free) }).map(|line| {
        DevtoolsMenuItem {
          is_checked: is_free,
          ..DevtoolsMenuItem::new("Free camera", line)
        }
      }),
    ];

    items.extend(GameDrawKind::ALL.into_iter().enumerate().map(|(index, kind)| {
      let is_drawn: bool = drawn.contains(&kind);

      GameDrawCommand::create_switch_line(kind, !is_drawn).map(|line| DevtoolsMenuItem {
        is_checked: is_drawn,
        is_group_start: index == 0,
        ..DevtoolsMenuItem::new(kind.get_title(), line)
      })
    }));
    items.extend(
      GameDebugView::ALL
        .into_iter()
        .filter(|view| view.is_offered())
        .enumerate()
        .map(|(index, view)| {
          let is_shown: bool = view == shown;
          let asked: GameDebugView = if is_shown { GameDebugView::Final } else { view };

          GameViewDebugCommand::create_view_line(asked).map(|line| DevtoolsMenuItem {
            is_checked: is_shown,
            is_group_start: index == 0,
            ..DevtoolsMenuItem::new(view.get_title(), line)
          })
        }),
    );

    DevtoolsMenu {
      title: String::from("View"),
      items: items.into_iter().filter_map(|item| Self::keep("View", item)).collect(),
    }
  }
}
