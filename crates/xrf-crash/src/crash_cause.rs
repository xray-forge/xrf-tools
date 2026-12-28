use std::fmt;

use crash_handler::CrashContext;

/// Reason of a native crash, as the system names it: an exception code on Windows, an exception type on macOS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrashCause {
  code: u32,
}

impl CrashCause {
  /// Creates the cause of the system's `code`.
  pub const fn new(code: u32) -> Self {
    Self { code }
  }

  /// Reads the cause in a crashed process, so it allocates nothing.
  pub(crate) fn of_context(context: &CrashContext) -> Self {
    #[cfg(windows)]
    let code: u32 = context.exception_code.cast_unsigned();
    #[cfg(target_os = "macos")]
    let code: u32 = context.exception.map_or(0, |exception| exception.kind);

    Self::new(code)
  }

  pub(crate) const fn to_bytes(self) -> [u8; 4] {
    self.code.to_le_bytes()
  }

  pub(crate) fn from_bytes(bytes: &[u8]) -> Option<Self> {
    bytes.try_into().ok().map(|code| Self::new(u32::from_le_bytes(code)))
  }

  /// Returns the name of the cause, or `None` for one that is not listed.
  #[cfg(windows)]
  const fn find_name(self) -> Option<&'static str> {
    Some(match self.code {
      0x4000_0015 => "abort",
      0x8000_0003 => "breakpoint",
      0xC000_0005 => "access violation",
      0xC000_0006 => "failed read of a mapped file",
      0xC000_000D => "invalid argument to the C runtime",
      0xC000_001D => "illegal instruction",
      0xC000_0025 => "pure virtual call",
      0xC000_0094 => "integer division by zero",
      0xC000_00FD => "stack overflow",
      0xC000_0374 => "heap corruption",
      0xE06D_7363 => "uncaught C++ exception",
      _ => return None,
    })
  }

  /// Returns the name of the cause, or `None` for one that is not listed.
  #[cfg(target_os = "macos")]
  const fn find_name(self) -> Option<&'static str> {
    Some(match self.code {
      1 => "bad memory access",
      2 => "illegal instruction",
      3 => "arithmetic error",
      // The handler reports only an abort's signal this way.
      5 => "abort",
      6 => "breakpoint",
      11 => "resource limit",
      12 => "guarded resource",
      _ => return None,
    })
  }
}

impl fmt::Display for CrashCause {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.find_name() {
      Some(name) => write!(formatter, "{name} ({:#X})", self.code),
      None => write!(formatter, "exception {:#X}", self.code),
    }
  }
}
