use std::time::{Duration, Instant};

use xrf_game_platform::{PlatformWindow, PlatformWindowCommand, PlatformWindowHandle};
use xrf_logging::ProcessStart;
use xrf_renderer_host::HostedWindow;

use crate::render::game_view::GameView;
use crate::run::game_cursor::GameCursor;

/// First show of the game window, so nothing half built is seen. The window opens hidden and shows once a frame drawn
/// after the first layer (the loading view) is presented, or when the wait runs out, so a renderer that never draws
/// still leaves a window to close. Where the renderer draws nothing into a window not yet shown, as on macOS, it shows
/// at once instead, empty until the first frame.
pub(crate) struct GameStartup<'a> {
  /// The window as the renderer draws into it, which skips it while its host says it is hidden.
  hosted: &'a HostedWindow<PlatformWindowHandle>,
  /// Instant play began, from which the wait counts; the log counts from launch.
  started: Instant,
  /// Drawn frame count when the first layer was sent, which the window waits past; `None` before it was sent.
  covered_from: Option<u64>,
  is_shown: bool,
}

impl<'a> GameStartup<'a> {
  /// Maximum time the window stays hidden waiting for a covered frame.
  const SHOW_WAIT: Duration = Duration::from_secs(30);

  /// Creates the startup of the window `hosted` holds, counting from now.
  pub(crate) fn new(hosted: &'a HostedWindow<PlatformWindowHandle>) -> Self {
    Self {
      hosted,
      started: Instant::now(),
      covered_from: None,
      is_shown: false,
    }
  }

  /// Returns whether the window was shown.
  pub(crate) fn is_shown(&self) -> bool {
    self.is_shown
  }

  /// Shows `window` once a frame of `view` drawn after the first layer is presented, or the wait ran out, or at once
  /// where its host has the renderer skip it until then. It then takes the cursor for the view unless a layer holds it
  /// (`cursor`), which a hidden window cannot.
  pub(crate) fn show_when_covered(&mut self, window: &mut PlatformWindow, view: &GameView, cursor: GameCursor) {
    if self.is_shown {
      return;
    }

    let drawn: u64 = view.count_drawn();

    if view.has_ui_overlay() && self.covered_from.is_none() {
      self.covered_from = Some(drawn);
    }

    let is_covered: bool = self.covered_from.is_some_and(|from| drawn > from);
    let is_late: bool = self.started.elapsed() > Self::SHOW_WAIT;

    if !is_covered && !is_late && !self.hosted.get_host().is_hidden() {
      return;
    }

    self.is_shown = true;

    if let Err(error) = window.apply(PlatformWindowCommand::Show) {
      log::warn!("The window did not show: {error}");
    }

    cursor.hand(window);

    log::info!(
      "Window shown {:.1?} after launch{}",
      ProcessStart::get_uptime(),
      if is_covered { "" } else { ", no frame drawn yet" }
    );
  }
}
