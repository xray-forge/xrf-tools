use xrf_game_devtools::{DevtoolsBuild, DevtoolsKey, DevtoolsKeys, DevtoolsLayer, DevtoolsPanels};
use xrf_game_overlay::{
  OverlayBuild, OverlayBuildTimes, OverlayCopy, OverlayFrame, OverlayHold, OverlayHolds, OverlayHost, OverlayImage,
  OverlayImages, OverlaySetup, OverlayTaken, OverlayToast, OverlayView, OverlayViewClick,
};
use xrf_game_platform::PlatformEvent;

use crate::overlay::game_overlay_build::GameOverlayBuild;
use crate::overlay::game_overlay_content::GameOverlayContent;
use crate::overlay::game_overlay_taken::GameOverlayTaken;

/// The game's egui host joined with the developer tools it hosts: the tools' keys read before anything else takes
/// input, the console drawer they open, the host's input and builds. The drawer is the one hold it owns; the game owns
/// the rest and says them on each event and build, so nothing here keeps a copy of where the game stands.
pub(crate) struct GameOverlayHost {
  host: OverlayHost,
  devtools: DevtoolsLayer,
}

impl Default for GameOverlayHost {
  /// The host taking as many passes as the panels ask, the console key's own character never typed.
  fn default() -> Self {
    Self {
      host: OverlayHost::new(OverlaySetup {
        passes: DevtoolsPanels::PASSES,
        ignored_text: DevtoolsKeys::CONSOLE_TEXT,
      }),
      devtools: DevtoolsLayer::default(),
    }
  }
}

impl GameOverlayHost {
  /// Returns `holds`, the game's, with the drawer as it stands here.
  pub(crate) fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    OverlayHolds {
      is_drawer: self.devtools.is_open(),
      ..holds
    }
  }

  /// Handles `event` in `view` under the game's `holds`: the console, tools and pause keys whatever holds, the drawer
  /// opening or shutting at once, then the host's input, Escape shutting the drawer here and asking any other hold
  /// closed of the game.
  pub(crate) fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> GameOverlayTaken {
    if DevtoolsKeys::is_own(event) {
      return match DevtoolsKeys::find_press(event) {
        Some(DevtoolsKey::Console) => {
          self.set_drawer_open(!self.devtools.is_open());

          GameOverlayTaken::Kept
        }
        Some(DevtoolsKey::Tools) => GameOverlayTaken::ToolsAsked,
        Some(DevtoolsKey::Pause) => GameOverlayTaken::PauseAsked,
        None => GameOverlayTaken::Kept,
      };
    }

    match self.host.take(event, view, self.hold(holds)) {
      OverlayTaken::Passed => GameOverlayTaken::Passed,
      OverlayTaken::Kept => GameOverlayTaken::Kept,
      OverlayTaken::CloseAsked(OverlayHold::Drawer) => {
        self.set_drawer_open(false);

        GameOverlayTaken::Kept
      }
      OverlayTaken::CloseAsked(hold) => GameOverlayTaken::CloseAsked(hold),
    }
  }

  /// Builds one frame of `build`, its holds the game's with the drawer as it stands here.
  pub(crate) fn build<'a>(&'a mut self, build: GameOverlayBuild<'a>) -> OverlayFrame {
    let GameOverlayBuild {
      overlay,
      frame,
      camera,
      panels,
      menu_bar,
      main_menu,
      saves,
      player,
    } = build;
    let holds: OverlayHolds = self.hold(overlay.holds);
    let mut content: GameOverlayContent<'_> = GameOverlayContent {
      devtools: DevtoolsBuild {
        layer: &mut self.devtools,
        frame,
        camera,
        panels,
        menu_bar,
        is_tools: holds.is_tools,
      },
      main_menu: main_menu.filter(|_| !holds.is_tools),
      saves: saves.filter(|_| !holds.is_tools),
      player,
    };

    self.host.build(OverlayBuild { holds, ..overlay }, &mut content)
  }

  /// Returns whether the console drawer is open.
  pub(crate) fn is_drawer_open(&self) -> bool {
    self.devtools.is_open()
  }

  /// Returns the tools' console and panels.
  pub(crate) fn get_devtools_mut(&mut self) -> &mut DevtoolsLayer {
    &mut self.devtools
  }

  /// Shows `toast` from the next build while the drawer is shut.
  pub(crate) fn toast(&mut self, toast: OverlayToast) {
    self.host.toast(toast);
  }

  /// Takes the clipboard text the last build left: a field's selection, else the console's shown rows when a copy
  /// had nothing selected, as drawn (`DevtoolsLog::format_shown`); nothing showing leaves the clipboard as it was.
  pub(crate) fn take_copied(&mut self) -> Option<String> {
    match self.host.take_copied()? {
      OverlayCopy::Text(text) => Some(text),
      OverlayCopy::Unselected => {
        Some(self.devtools.get_console().get_log().format_shown()).filter(|text| !text.is_empty())
      }
    }
  }

  /// Takes whether a paste was asked, for the game to read the clipboard and call `paste`.
  pub(crate) fn take_paste_asked(&mut self) -> bool {
    self.host.take_paste_asked()
  }

  /// Pastes `text` into the focused field on the next build.
  pub(crate) fn paste(&mut self, text: String) {
    self.host.paste(text);
  }

  /// Takes the last left click on the view, for the game to pick there.
  pub(crate) fn take_view_click(&mut self) -> Option<OverlayViewClick> {
    self.host.take_view_click()
  }

  /// Returns the images screens show by URI, for the game to lease what its screens show.
  pub(crate) fn get_images(&self) -> &OverlayImages {
    self.host.get_images()
  }

  /// Shows `image` behind the loading view.
  pub(crate) fn set_loading_picture(&mut self, image: &OverlayImage) {
    self.host.set_loading_picture(image);
  }

  /// Returns the last build's times.
  pub(crate) fn get_build_times(&self) -> OverlayBuildTimes {
    self.host.get_build_times()
  }

  /// Returns the last build's layout.
  #[cfg(test)]
  pub(crate) fn get_work_area(&self) -> xrf_game_overlay::OverlayWorkArea {
    self.host.get_work_area()
  }

  /// Opens or shuts the drawer; shut, the keyboard goes back to the console's line, taken from any panel field.
  fn set_drawer_open(&mut self, is_open: bool) {
    self.devtools.set_open(is_open);

    if !is_open {
      self.host.stop_text_input();
    }
  }
}
