use crate::clipboard::platform_clipboard_access::PlatformClipboardAccess;

/// System clipboard on the main thread, read on paste and written on copy. Read and write failures are each logged once
/// until the clipboard works again.
pub struct PlatformClipboard {
  access: Box<dyn PlatformClipboardAccess>,
  /// Whether the last read failed and was logged; `is_write_failing` tracks writes.
  is_read_failing: bool,
  is_write_failing: bool,
}

impl PlatformClipboard {
  /// Creates a clipboard over `access`.
  pub fn new(access: Box<dyn PlatformClipboardAccess>) -> Self {
    Self {
      access,
      is_read_failing: false,
      is_write_failing: false,
    }
  }

  /// Returns the clipboard text; `None` when empty or unreadable.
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

  /// Writes `text` to the clipboard, dropping NULs, which clipboard text cannot carry.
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
