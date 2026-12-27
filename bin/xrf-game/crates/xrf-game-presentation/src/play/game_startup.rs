use std::time::{Duration, Instant};

use xrf_game_platform::{PlatformWindow, PlatformWindowCommand, PlatformWindowHost};
use xrf_logging::ProcessStart;

use crate::play::game_cursor::GameCursor;
use crate::render::game_view::GameView;

/// First show of the game window, which opens hidden so that nothing half built is seen.
///
/// It shows once a frame drawn after the first layer (the loading view) is presented, or after `SHOW_WAIT`, so a
/// renderer that never draws still leaves a window to close. Where the renderer cannot draw into a hidden window, as on
/// macOS, it shows at once.
pub struct GameStartup<'a> {
  /// Window as the renderer draws into it, which it skips while the host reports it hidden.
  host: &'a PlatformWindowHost,
  /// Start of the wait; the log counts from launch instead.
  started: Instant,
  /// Number of frames drawn when the first layer was sent; `None` before that.
  covered_from: Option<u64>,
  is_shown: bool,
}

impl<'a> GameStartup<'a> {
  /// Longest time the window stays hidden.
  const SHOW_WAIT: Duration = Duration::from_secs(30);

  /// Creates the startup of the window `host` draws, counting from now.
  pub fn new(host: &'a PlatformWindowHost) -> Self {
    Self {
      host,
      started: Instant::now(),
      covered_from: None,
      is_shown: false,
    }
  }

  /// Returns whether the window was shown.
  pub(crate) fn is_shown(&self) -> bool {
    self.is_shown
  }

  /// Shows `window` once a frame of `view` with the first layer was drawn, the wait ran out, or the renderer cannot
  /// draw into it while hidden.
  ///
  /// It then applies `cursor`, which a hidden window cannot take.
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

    if !is_covered && !is_late && !self.host.get_host().is_hidden() {
      return;
    }

    xrf_profiler::scope!("show window");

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
