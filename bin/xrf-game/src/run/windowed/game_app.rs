use std::io::ErrorKind;
use std::sync::Arc;

use xrf_cache::AppCache;
use xrf_error::{XrfError, XrfResult};
use xrf_game_platform::{
  Platform, PlatformDisplay, PlatformSize, PlatformWaker, PlatformWindow, PlatformWindowHost, PlatformWindowMode,
  PlatformWindowRequest,
};
use xrf_game_presentation::GameView;
use xrf_game_settings::{GameSettings, GameWindowMode};
use xrf_renderer_contract::RenderDeviceSink;
use xrf_streaming::LoadWorkers;

/// Platform, window and renderer of a windowed run, started on the main thread as SDL requires.
///
/// The window stays hidden until `GameStartup` shows it. The app starts while a game started at launch opens, so the
/// renderer's startup (device, DLSS, passes) overlaps the level's reading.
pub(crate) struct GameApp {
  pub(crate) platform: Platform,
  pub(crate) window: PlatformWindow,
  pub(crate) host: PlatformWindowHost,
  pub(crate) view: GameView,
}

impl GameApp {
  /// Window title.
  const TITLE: &'static str = "XRF";

  /// Opens the window on `display` with `settings` and starts the renderer on the run's load `workers`, with its
  /// derived data in `cache`, if any, and `device_sink` told of its GPU. The platform takes `waker`, so threads that
  /// hold it, such as the renderer's, end the main thread's event wait.
  ///
  /// # Errors
  ///
  /// Returns an error when SDL, the window or its host cannot start.
  pub(crate) fn start(
    display: PlatformDisplay,
    settings: &GameSettings,
    cache: Option<&AppCache>,
    workers: LoadWorkers,
    waker: &PlatformWaker,
    device_sink: Arc<dyn RenderDeviceSink>,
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
    let view: GameView = GameView::start(workers, settings, cache, device_sink);

    view.attach(host.get_host(), &window, settings, waker.to_waker());

    Ok(Self {
      platform,
      window,
      host,
      view,
    })
  }

  /// Stops the renderer and closes the window, in the order that dropping the window needs: view, host, window.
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
