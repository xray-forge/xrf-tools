use std::collections::BTreeSet;

use xrf_game_developer::{
  DeveloperMenu, DeveloperMenuBar, DeveloperMenuItem, DeveloperPanelKind, DeveloperWeatherPanel,
};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_draw_commands::GameDrawCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::game_settings_commands::GameSettingsCommands;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::developer::game_menu_bar_context::GameMenuBarContext;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_pause_reason::GamePauseReason;

/// Game side of the tools menu bar: builds its menus while tools mode is on, handing them over only when changed, and
/// returns clicks as console lines run as tool lines. Menus: General (save, window input, screenshots, quit), Panels
/// (each panel, open ones checked), Time (pause and steps of 1, 10 and 100 ticks), and View (free camera, drawn kinds
/// and debug views).
#[derive(Debug, Default)]
pub(crate) struct GameMenuBar {
  menu_bar: DeveloperMenuBar,
}

impl GameMenuBar {
  /// Fills the menu bar from `lent`, rebuilding the menus each fill and handing them over only when they differ.
  pub(crate) fn fill(&mut self, context: &GameMenuBarContext<'_>) {
    let is_paused: bool = context
      .pace
      .is_some_and(|pace| pace.is_still_by(GamePauseReason::DEVELOPER));
    let menus: Vec<DeveloperMenu> = vec![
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
  pub(crate) fn lend_menu_bar(&mut self) -> &mut DeveloperMenuBar {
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
  fn create_panels_menu(open: &BTreeSet<DeveloperPanelKind>) -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("Panels"),
      items: DeveloperPanelKind::ALL
        .into_iter()
        .map(|kind| {
          let is_open: bool = open.contains(&kind);

          DeveloperMenuItem {
            is_checked: is_open,
            ..DeveloperMenuItem::new(kind.get_title(), GamePanelCommands::create_line(kind, !is_open))
          }
        })
        .collect(),
    }
  }

  /// Creates the General menu: save settings, window input (checked when `is_window_input`), clean and tools
  /// screenshots, and quit.
  fn create_general_menu(is_window_input: bool) -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("General"),
      items: vec![
        DeveloperMenuItem::new("Save settings", GameSettingsCommands::SAVE),
        DeveloperMenuItem {
          is_checked: is_window_input,
          ..DeveloperMenuItem::new(
            "Window input",
            if is_window_input {
              GameInputCommands::OFF
            } else {
              GameInputCommands::ON
            },
          )
        },
        DeveloperMenuItem::new(
          "Screenshot",
          GameScreenshotCommands::create_line(GameScreenshotKind::Clean),
        ),
        DeveloperMenuItem::new(
          "Screenshot with tools",
          GameScreenshotCommands::create_line(GameScreenshotKind::Tools),
        ),
        DeveloperMenuItem::new("Quit", GamePlayCommands::QUIT),
      ],
    }
  }

  /// Creates the Time menu: pause, checked when `is_paused`, then steps that pause where they end.
  fn create_time_menu(is_paused: bool) -> DeveloperMenu {
    let mut items: Vec<DeveloperMenuItem> = vec![DeveloperMenuItem {
      is_checked: is_paused,
      ..DeveloperMenuItem::new(
        "Pause",
        GamePaceCommands::create_pause_line(Some(GameConsoleSwitch::of(!is_paused))),
      )
    }];

    items.extend(
      DeveloperWeatherPanel::STEPS
        .into_iter()
        .map(|ticks| DeveloperMenuItem::new(format!("Step {ticks}"), GamePaceCommands::create_step_line(ticks))),
    );

    DeveloperMenu {
      title: String::from("Time"),
      items,
    }
  }

  /// Creates the View menu in three separated groups: free camera (checked when `is_free`), drawn kinds (checked when
  /// in `drawn`), and debug views (`shown` checked; clicking it returns to the normal picture).
  fn create_view_menu(is_free: bool, drawn: &BTreeSet<GameDrawKind>, shown: GameDebugView) -> DeveloperMenu {
    let mut items: Vec<DeveloperMenuItem> = vec![DeveloperMenuItem {
      is_checked: is_free,
      ..DeveloperMenuItem::new(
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

      DeveloperMenuItem {
        is_checked: is_drawn,
        is_group_start: index == 0,
        ..DeveloperMenuItem::new(kind.get_title(), GameDrawCommands::create_line(kind, !is_drawn))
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

          DeveloperMenuItem {
            is_checked: is_shown,
            is_group_start: index == 0,
            ..DeveloperMenuItem::new(view.get_title(), GameDrawCommands::create_debug_view_line(asked))
          }
        }),
    );

    DeveloperMenu {
      title: String::from("View"),
      items,
    }
  }
}
