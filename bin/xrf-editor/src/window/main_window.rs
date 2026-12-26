use std::error::Error;

use tauri::utils::config::WindowConfig;
use tauri::webview::{WebviewWindow, WebviewWindowBuilder};
use tauri::window::Color;
use tauri::{App, AppHandle, Manager, Runtime};
use xrf_build_info::BuildInfo;
use xrf_editor_core::preferences::Preferences;
use xrf_editor_core::window::{WindowHandles, WindowReveals};

use crate::window::geometry::{WindowGeometry, WindowGeometryTracker};
use crate::window::webview_extensions::WebviewExtensions;
use crate::window::window_build_kind::WindowBuildKind;

/// Main window, declared in `tauri.conf.json`, in which every page of the application runs.
pub(crate) struct MainWindow;

impl MainWindow {
  /// Builds the window and holds it hidden until its page reveals it.
  ///
  /// # Errors
  ///
  /// Returns an error when `tauri.conf.json` declares no window, or the window cannot be built.
  pub(crate) fn build<R: Runtime>(application: &App<R>) -> Result<(), Box<dyn Error>> {
    let config: &WindowConfig = application
      .config()
      .app
      .windows
      .first()
      .ok_or("The main window has to be declared in tauri.conf.json")?;

    // The window must open even when its saved geometry and settings cannot be read.
    let preferences: Option<Preferences> = match Preferences::open(application.handle()) {
      Ok(preferences) => Some(preferences),
      Err(error) => {
        log::error!("Opening the main window without its saved preferences: {error}");

        None
      }
    };

    let opened: Option<WindowGeometry> = preferences
      .as_ref()
      .and_then(|preferences| WindowGeometryTracker::restore(application.handle(), preferences, config));

    let builder: WebviewWindowBuilder<'_, R, AppHandle<R>> =
      WebviewWindowBuilder::from_config(application.handle(), config)?
        .background_color(Self::get_see_through(config.background_color));
    let builder: WebviewWindowBuilder<'_, R, AppHandle<R>> = match &opened {
      Some(geometry) => geometry.open(builder),
      None => builder,
    };
    let window: WebviewWindow<R> =
      WindowBuildKind::apply(WebviewExtensions::apply(builder), application.state::<BuildInfo>().kind)?.build()?;

    log::info!("Built main window");

    if let Some(geometry) = &opened {
      geometry.confirm(&window);
    }

    // Registered for the native viewports its pages attach, which name the window by label.
    application.state::<WindowHandles>().register(&window);

    if let Some(preferences) = preferences {
      WindowGeometryTracker::track(&window, preferences, opened);
    }

    // The configuration declares the window hidden, and its page reveals it after drawing its first screen.
    application.state::<WindowReveals>().hold(window);

    Ok(())
  }

  /// Returns the configured background with an alpha of zero, which only the webview applies.
  ///
  /// Transparent pixels of the page then show the native viewport drawn on the window beneath, and the window keeps the
  /// colour where no viewport draws.
  fn get_see_through(color: Option<Color>) -> Color {
    let Color(red, green, blue, _) = color.unwrap_or(Color(0, 0, 0, 255));

    Color(red, green, blue, 0)
  }
}
