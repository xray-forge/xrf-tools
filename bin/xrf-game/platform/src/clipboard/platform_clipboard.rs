use crate::clipboard::platform_clipboard_access::PlatformClipboardAccess;

/// The system's clipboard as the game uses it, on the main thread: read only when a paste asks, written when a copy
/// does. A failure is logged once and not again until the clipboard answers again, so a clipboard that keeps refusing
/// fills no log, reading and writing apart.
pub struct PlatformClipboard {
  access: Box<dyn PlatformClipboardAccess>,
  /// Whether the last read, and the last write, failed and was logged.
  is_read_failing: bool,
  is_write_failing: bool,
}

impl PlatformClipboard {
  /// The clipboard `access` reads and writes.
  pub fn new(access: Box<dyn PlatformClipboardAccess>) -> Self {
    Self {
      access,
      is_read_failing: false,
      is_write_failing: false,
    }
  }

  /// The clipboard's text, none where it holds none or cannot be read.
  pub fn read(&mut self) -> Option<String> {
    match self.access.read() {
      Ok(text) => {
        self.is_read_failing = false;

        (!text.is_empty()).then_some(text)
      }
      Err(error) => {
        if !std::mem::replace(&mut self.is_read_failing, true) {
          log::warn!("The clipboard cannot be read: {error}");
        }

        None
      }
    }
  }

  /// Puts `text` on the clipboard, any NUL in it left out, as the clipboard's text cannot carry one.
  pub fn write(&mut self, text: &str) {
    let text: String = text.replace('\0', "");

    match self.access.write(&text) {
      Ok(()) => self.is_write_failing = false,
      Err(error) => {
        if !std::mem::replace(&mut self.is_write_failing, true) {
          log::warn!("The clipboard cannot be written: {error}");
        }
      }
    }
  }
}
