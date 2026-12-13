use sdl3::keyboard::TextInputUtil;
use sdl3::mouse::MouseUtil;
use sdl3::video::Window;
use xrf_renderer_host::HostedWindow;

use crate::clipboard::platform_clipboard::PlatformClipboard;
use crate::window::platform_size::PlatformSize;
use crate::window::platform_window_command::PlatformWindowCommand;
use crate::window::platform_window_handle::PlatformWindowHandle;
use crate::window::platform_window_mode::PlatformWindowMode;

/// Game window, kept on its opening thread as SDL requires, with the system clipboard SDL also keeps there.
pub struct PlatformWindow {
  window: Window,
  mouse: MouseUtil,
  text: TextInputUtil,
  clipboard: PlatformClipboard,
}

impl PlatformWindow {
  pub(crate) fn new(window: Window, mouse: MouseUtil, text: TextInputUtil, clipboard: PlatformClipboard) -> Self {
    Self {
      window,
      mouse,
      text,
      clipboard,
    }
  }

  /// Returns the system clipboard, used on this thread.
  pub fn get_clipboard_mut(&mut self) -> &mut PlatformClipboard {
    &mut self.clipboard
  }

  /// Creates the hosted window renderer viewports attach to; drop it on this thread after their detach is handled, as
  /// `HostedWindow` requires.
  ///
  /// # Errors
  ///
  /// Returns why the window cannot be drawn in, as `HostedWindow::new` does.
  pub fn create_hosted(&self) -> Result<HostedWindow<PlatformWindowHandle>, String> {
    HostedWindow::new(PlatformWindowHandle::new(self.window.clone()))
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

  /// Returns whether the window has the keyboard's focus now; `PlatformEventKind::Focused` tells each change after.
  pub fn is_focused(&self) -> bool {
    self.window.has_input_focus()
  }

  /// Returns whether the window is minimised now; `PlatformEventKind::Shown` tells each change after.
  pub fn is_minimized(&self) -> bool {
    self.window.is_minimized()
  }

  /// Applies `command`.
  ///
  /// # Errors
  ///
  /// Returns why SDL refused it.
  pub fn apply(&mut self, command: PlatformWindowCommand) -> Result<(), String> {
    match command {
      PlatformWindowCommand::Show => {
        self.window.show();
        self.window.raise();

        Ok(())
      }
      PlatformWindowCommand::SetMode { mode } => self
        .window
        .set_fullscreen(mode == PlatformWindowMode::Fullscreen)
        .map_err(|error| format!("The window's mode cannot be set to {mode:?}: {error}")),
      PlatformWindowCommand::SetSize { size } => self
        .window
        .set_size(size.width, size.height)
        .map_err(|error| format!("The window cannot be sized {}x{}: {error}", size.width, size.height)),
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
