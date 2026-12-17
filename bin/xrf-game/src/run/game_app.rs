use std::io::ErrorKind;
use std::sync::Arc;

use rayon::ThreadPool;
use xrf_error::{XrfError, XrfResult};
use xrf_game_platform::{
  Platform, PlatformDisplay, PlatformSize, PlatformWaker, PlatformWindow, PlatformWindowHost, PlatformWindowMode,
  PlatformWindowRequest,
};
use xrf_game_presentation::GameView;
use xrf_game_settings::{GameSettings, GameWindowMode};
use xrf_renderer_contract::RenderWorkers;

use crate::directories::game_directories::GameDirectories;

/// Level-independent application started on the main thread as SDL requires: platform, window (hidden until
/// `GameStartup` shows it) and renderer. It starts while a game started at launch opens, so renderer startup (device,
/// DLSS, passes) overlaps level reading.
pub(crate) struct GameApp {
  pub(crate) platform: Platform,
  pub(crate) window: PlatformWindow,
  pub(crate) host: PlatformWindowHost,
  pub(crate) view: GameView,
}

impl GameApp {
  /// Window title.
  const TITLE: &'static str = "XRF";

  /// Opens the window on `display` with `settings` and starts the renderer on `pool` workers. The platform takes
  /// `waker`, so threads holding it, the renderer included, end the main thread event wait.
  ///
  /// # Errors
  ///
  /// Returns an error when SDL, the window or its host cannot start.
  pub(crate) fn start(
    display: PlatformDisplay,
    settings: &GameSettings,
    directories: &GameDirectories,
    pool: &Arc<ThreadPool>,
    waker: &PlatformWaker,
  ) -> XrfResult<Self> {
    let mut platform: Platform = Platform::start(display).map_err(Self::create_platform_error)?;

    platform.attach(waker.clone());

    let window: PlatformWindow = platform
      .open_window(&PlatformWindowRequest {
        title: String::from(Self::TITLE),
        size: PlatformSize {
          width: settings.window.width,
          height: settings.window.height,
        },
        mode: match settings.window.mode {
          GameWindowMode::Windowed => PlatformWindowMode::Windowed,
          GameWindowMode::Fullscreen => PlatformWindowMode::Fullscreen,
        },
      })
      .map_err(Self::create_platform_error)?;
    let host: PlatformWindowHost = window.create_host().map_err(Self::create_platform_error)?;
    let view: GameView = GameView::start(
      RenderWorkers::new(Arc::clone(pool)),
      settings,
      directories.get_cache().as_ref(),
    );

    directories.prune_cache();
    view.attach(host.get_host(), &window, settings, waker.to_waker());

    Ok(Self {
      platform,
      window,
      host,
      view,
    })
  }

  /// Stops the renderer and closes the window in the order window drop needs: view, host, window.
  pub(crate) fn stop(self) {
    let Self {
      platform,
      window,
      host,
      view,
    } = self;

    view.stop();
    drop(host);
    drop(window);
    drop(platform);
  }

  fn create_platform_error(message: String) -> XrfError {
    XrfError::io(message, ErrorKind::Other)
  }
}
