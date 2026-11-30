use std::collections::BTreeSet;

use xrf_game_developer::{DeveloperBar, DeveloperMenu, DeveloperMenuItem, DeveloperPanelKind, DeveloperWeatherPanel};

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_draw_commands::GameDrawCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_screenshot_commands::GameScreenshotCommands;
use crate::console::commands::game_settings_commands::GameSettingsCommands;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::developer::game_bar_lent::GameBarLent;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_pause_reason::GamePauseReason;

/// The game's side of tools mode's bar: it owns the bar, fills its menus while tools mode is on from what it is lent,
/// handing them over only where they differ from the ones it shows, and hands each item clicked over as the console
/// line it shows, run as the tools' own. Its menus, left to right: General, saving the settings, the window's input,
/// marked while it plays, a screenshot clean and one with the tools, and quitting; Panels, every panel, the open ones
/// marked, a click opening one shut and shutting one open; Time, the developer's pause, marked while it holds the game still, and steps of 1, 10 and 100
/// ticks; and View, how the view is seen and what is drawn in it, in three groups: the free camera, marked while it
/// flies; every kind the tools draw into the view, those drawn marked, a click switching one; and the pictures the
/// view can show, the one shown marked, a click showing one and, on the one shown, going back to the normal picture.
#[derive(Debug, Default)]
pub(crate) struct GameBar {
  bar: DeveloperBar,
}

impl GameBar {
  /// Fills the bar from what `lent` lends: the menus are made each fill, a few dozen items while tools mode is on, and
  /// handed to the bar only where they differ, compared whole, so whatever they show refreshes them.
  pub(crate) fn fill(&mut self, lent: &GameBarLent<'_>) {
    let is_paused: bool = lent
      .pace
      .is_some_and(|pace| pace.is_still_by(GamePauseReason::DEVELOPER));
    let menus: Vec<DeveloperMenu> = vec![
      Self::create_general_menu(lent.is_window_input),
      Self::create_panels_menu(lent.open),
      Self::create_time_menu(is_paused),
      Self::create_view_menu(lent.followed.get_flight().is_some(), lent.drawn, lent.debug_view),
    ];

    if self.bar.get_menus() != menus.as_slice() {
      self.bar.set_menus(menus);
    }
  }

  /// The bar, lent to the layer's build.
  pub(crate) fn lend_bar(&mut self) -> &mut DeveloperBar {
    &mut self.bar
  }

  /// What the bar's items asked since the last take, each its console line.
  pub(crate) fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self.bar.take_asked().into_iter().map(GamePanelAsk::Console).collect()
  }

  /// Every panel, by its title, those in `open` marked.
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

  /// Saving the settings as they stand; the window's input, marked while it plays (`is_window_input`), a click leaving
  /// only an agent's input playing then and giving the window its input back otherwise, though with it off no click of
  /// the window's reaches the bar; a screenshot of the world alone and one with the tools; and quitting.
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

  /// The developer's pause, marked while `is_paused`, a click letting it go then and holding the game where it stands
  /// otherwise, a step running stopped; then each step, which pauses the game where it ends.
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

  /// The free camera, marked while `is_free`, a click ending its flight then and starting one otherwise; then, as a
  /// group of its own, every kind the tools draw into the view, in the order the kinds list themselves, by its title,
  /// those in `drawn` marked, a click drawing one not drawn and stopping one drawn; then, as a group of its own, every
  /// picture the view can show that the menu offers, in the order the views list themselves, `shown` marked, a click on
  /// another showing it and a click on the one shown going back to the normal picture. Each group after the first
  /// begins with a line.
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
