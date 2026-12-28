use std::sync::Arc;

use sdl3::keyboard::TextInputUtil;
use sdl3::mouse::MouseUtil;
use sdl3::video::{FullscreenType, Window};
use xrf_renderer_host::{HostedWindow, OffscreenWindowHost};

use crate::clipboard::platform_clipboard::PlatformClipboard;
use crate::window::platform_size::PlatformSize;
use crate::window::platform_window_command::PlatformWindowCommand;
use crate::window::platform_window_handle::PlatformWindowHandle;
use crate::window::platform_window_host::PlatformWindowHost;
use crate::window::platform_window_mode::PlatformWindowMode;

/// Game window with the system clipboard, both kept on the thread that opened it, as SDL requires.
pub struct PlatformWindow {
  window: Window,
  mouse: MouseUtil,
  text: TextInputUtil,
  clipboard: PlatformClipboard,
  /// Host the viewports draw in when the window is offscreen, at its size; `None` on the desktop.
  offscreen: Option<Arc<OffscreenWindowHost>>,
}

impl PlatformWindow {
  pub(crate) fn new(window: Window, mouse: MouseUtil, text: TextInputUtil, clipboard: PlatformClipboard) -> Self {
    Self {
      window,
      mouse,
      text,
      clipboard,
      offscreen: None,
    }
  }

  /// Makes its viewports draw offscreen at its size.
  pub(crate) fn with_offscreen(self) -> Self {
    let PlatformSize { width, height } = self.get_size();

    Self {
      offscreen: Some(Arc::new(OffscreenWindowHost::new(width, height))),
      ..self
    }
  }

  /// Returns whether the window is on no screen (`PlatformDisplay::Offscreen`).
  pub fn is_offscreen(&self) -> bool {
    self.offscreen.is_some()
  }

  /// Returns the system clipboard, for use on this thread only.
  pub fn get_clipboard_mut(&mut self) -> &mut PlatformClipboard {
    &mut self.clipboard
  }

  /// Creates the host that renderer viewports attach to; drop it on this thread after they detach.
  ///
  /// # Errors
  ///
  /// Returns an error when the window cannot be drawn in, as `HostedWindow::new` does.
  pub fn create_host(&self) -> Result<PlatformWindowHost, String> {
    match &self.offscreen {
      Some(host) => Ok(PlatformWindowHost::Offscreen(Arc::clone(host))),
      None => HostedWindow::new(PlatformWindowHandle::new(self.window.clone())).map(PlatformWindowHost::Desktop),
    }
  }

  /// Returns the drawable area in device pixels.
  pub fn get_size(&self) -> PlatformSize {
    let (width, height): (u32, u32) = self.window.size_in_pixels();

    PlatformSize { width, height }
  }

  /// Returns device pixels per logical unit on the window's display.
  pub fn get_scale(&self) -> f32 {
    self.window.display_scale()
  }

  /// Returns device pixels per window coordinate unit, which mouse positions use.
  pub fn get_pixel_density(&self) -> f32 {
    self.window.pixel_density()
  }

  /// Returns whether the window has keyboard focus now; `PlatformEventKind::Focused` reports later changes.
  pub fn is_focused(&self) -> bool {
    self.window.has_input_focus()
  }

  /// Returns whether the window is minimised now; `PlatformEventKind::Shown` reports later changes.
  pub fn is_minimized(&self) -> bool {
    self.window.is_minimized()
  }

  /// Hides the window and waits until the system has done it, since macOS does it only as events are handled, which
  /// a program that ends stops doing.
  ///
  /// On macOS the window turns transparent first, as the system closes a window with an animation of its last
  /// picture. A fullscreen one stays so: taken off its space, it would hold up the next frame's drawable for a second.
  fn hide(&mut self) {
    #[cfg(target_os = "macos")]
    let is_transparent: bool = self
      .window
      .set_opacity(0.0)
      .inspect_err(|error| log::warn!("The window did not turn transparent: {error}"))
      .is_ok();
    #[cfg(not(target_os = "macos"))]
    let is_transparent: bool = false;

    if !is_transparent || self.window.fullscreen_state() == FullscreenType::Off {
      self.window.hide();
    }

    self.window.sync();
  }

  /// Applies `command`; an offscreen window ignores a hide and a mode change, being on no screen.
  ///
  /// # Errors
  ///
  /// Returns an error when SDL refuses it.
  pub fn apply(&mut self, command: PlatformWindowCommand) -> Result<(), String> {
    match command {
      PlatformWindowCommand::Show => {
        self.window.show();
        self.window.raise();

        Ok(())
      }
      PlatformWindowCommand::Hide | PlatformWindowCommand::SetMode { .. } if self.is_offscreen() => Ok(()),
      PlatformWindowCommand::Hide => {
        self.hide();

        Ok(())
      }
      PlatformWindowCommand::SetMode { mode } => self
        .window
        .set_fullscreen(mode == PlatformWindowMode::Fullscreen)
        .map_err(|error| format!("The window's mode cannot be set to {mode:?}: {error}")),
      PlatformWindowCommand::SetSize { size } => {
        self
          .window
          .set_size(size.width, size.height)
          .map_err(|error| format!("The window cannot be sized {}x{}: {error}", size.width, size.height))?;

        if let Some(offscreen) = &self.offscreen {
          let PlatformSize { width, height } = self.get_size();

          offscreen.set_size(width, height);
        }

        Ok(())
      }
      PlatformWindowCommand::GrabCursor { is_grabbed } => {
        self.mouse.set_relative_mouse_mode(&self.window, is_grabbed);

        Ok(())
      }
      PlatformWindowCommand::AcceptText { is_accepting } => {
        if is_accepting {
          self.text.start(&self.window);
        } else {
          self.text.stop(&self.window);
        }

        Ok(())
      }
    }
  }
}
