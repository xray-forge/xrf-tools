use xrf_collections::BTreeSet;
use xrf_game_command::{CommandArgumentError, CommandDeclaration, CommandNoArguments};
use xrf_game_devtools::{DevtoolsMenu, DevtoolsMenuBar, DevtoolsMenuItem, DevtoolsPanelKind, DevtoolsWeatherPanel};
use xrf_game_presentation::{
  GameCameraFreeArguments, GameCameraFreeCommand, GameScreenshotCommand, GameScreenshotKind, GameSettingsSaveCommand,
  GameWindowInputArguments, GameWindowInputCommand,
};
use xrf_game_server::{GamePauseArguments, GamePauseCommand, GameQuitCommand, GameStepArguments, GameStepCommand};
use xrf_game_state::GamePauseReason;

use crate::devtools::commands::game_panel_command::GamePanelCommand;
use crate::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::draw::commands::game_draw_command::GameDrawCommand;
use crate::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Game side of the tools menu bar, whose clicked items run as console lines.
///
/// The menus are General (save, window input, screenshots, quit), Panels, Time (pause and steps of 1, 10 and 100 ticks)
/// and View (free camera, drawn kinds, debug views).
#[derive(Debug, Default)]
pub(crate) struct GameMenuBar {
  menu_bar: DevtoolsMenuBar,
}

impl GameMenuBar {
  /// Rebuilds the menus from `context` and passes them to the menu bar only when they changed.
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

  /// Returns the menu bar for the layer's build.
  pub(crate) fn lend_menu_bar(&mut self) -> &mut DevtoolsMenuBar {
    &mut self.menu_bar
  }

  /// Takes the items clicked since the last call as console lines.
  pub(crate) fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    self
      .menu_bar
      .take_asked()
      .into_iter()
      .map(GamePanelRequest::Console)
      .collect()
  }

  /// Creates the Panels menu, sorted by title, with the panels in `open` checked.
  fn create_panels_menu(open: &BTreeSet<DevtoolsPanelKind>) -> DevtoolsMenu {
    let mut kinds: [DevtoolsPanelKind; DevtoolsPanelKind::ALL.len()] = DevtoolsPanelKind::ALL;

    kinds.sort_unstable_by_key(|kind| kind.get_title());

    DevtoolsMenu {
      title: String::from("Panels"),
      items: kinds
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

  /// Returns `item` of menu `menu`, or logs an error and leaves it out when its command refuses the line.
  fn keep(menu: &str, item: Result<DevtoolsMenuItem, CommandArgumentError>) -> Option<DevtoolsMenuItem> {
    item
      .inspect_err(|error: &CommandArgumentError| log::error!("A {menu} menu item's line is refused: {error}"))
      .ok()
  }

  /// Creates the General menu: save settings, window input (checked when `is_window_input`), screenshots and quit.
  fn create_general_menu(is_window_input: bool) -> DevtoolsMenu {
    let save: Result<DevtoolsMenuItem, CommandArgumentError> =
      GameSettingsSaveCommand::create_line(&CommandNoArguments {})
        .map(|line| DevtoolsMenuItem::new("Save settings", line));
    let quit: Result<DevtoolsMenuItem, CommandArgumentError> =
      GameQuitCommand::create_line(&CommandNoArguments {}).map(|line| DevtoolsMenuItem::new("Quit", line));
    let window_input: Result<DevtoolsMenuItem, CommandArgumentError> =
      GameWindowInputCommand::create_line(&GameWindowInputArguments {
        switch: Some(!is_window_input),
      })
      .map(|line| DevtoolsMenuItem {
        is_checked: is_window_input,
        ..DevtoolsMenuItem::new("Window input", line)
      });
    let screenshot: Result<DevtoolsMenuItem, CommandArgumentError> =
      GameScreenshotCommand::create_kind_line(GameScreenshotKind::Clean)
        .map(|line| DevtoolsMenuItem::new("Screenshot", line));
    let tools_screenshot: Result<DevtoolsMenuItem, CommandArgumentError> =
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

  /// Creates the Time menu: pause, checked when `is_paused`, then steps, which pause where they end.
  fn create_time_menu(is_paused: bool) -> DevtoolsMenu {
    let pause: Result<String, CommandArgumentError> = GamePauseCommand::create_line(&GamePauseArguments {
      switch: Some(!is_paused),
    });
    let steps: [Result<DevtoolsMenuItem, CommandArgumentError>; 3] = DevtoolsWeatherPanel::STEPS.map(|ticks| {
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

  /// Creates the View menu: the free camera (checked when `is_free`), drawn kinds (checked when in `drawn`) and debug
  /// views (`shown` checked).
  ///
  /// Clicking the checked debug view returns to the normal picture.
  fn create_view_menu(is_free: bool, drawn: &BTreeSet<GameDrawKind>, shown: GameDebugView) -> DevtoolsMenu {
    let mut items: Vec<Result<DevtoolsMenuItem, CommandArgumentError>> = vec![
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
