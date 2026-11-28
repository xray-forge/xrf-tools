use sdl3::clipboard::ClipboardUtil;

use crate::clipboard::platform_clipboard_access::PlatformClipboardAccess;

/// SDL's clipboard, which its video subsystem gives, read and written on the main thread.
pub(crate) struct PlatformSdlClipboard {
  clipboard: ClipboardUtil,
}

impl PlatformSdlClipboard {
  pub(crate) fn new(clipboard: ClipboardUtil) -> Self {
    Self { clipboard }
  }
}

impl PlatformClipboardAccess for PlatformSdlClipboard {
  fn read(&self) -> Result<String, String> {
    if !self.clipboard.has_clipboard_text() {
      return Ok(String::new());
    }

    self.clipboard.clipboard_text().map_err(|error| error.to_string())
  }

  fn write(&self, text: &str) -> Result<(), String> {
    self
      .clipboard
      .set_clipboard_text(text)
      .map_err(|error| error.to_string())
  }
}
