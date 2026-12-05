/// Backtrace frame as std writes it: its numbered line, inlined symbol lines and their locations.
#[derive(Clone, Debug)]
pub(crate) struct LogBacktraceFrame {
  /// Function names in the frame, its own last.
  symbols: Vec<String>,
  /// Lines as std wrote them.
  text: String,
}

impl LogBacktraceFrame {
  /// Path prefixes of std frames.
  const STD_PREFIXES: [&'static str; 6] = [
    "std::",
    "core::",
    "alloc::",
    "__rustc::",
    "rust_begin_unwind",
    "panic_unwind::",
  ];

  /// Name fragments of panic-handling frames, from the panicking call to the hook.
  const HANDLING_MARKS: [&'static str; 7] = [
    "std::panicking::",
    "core::panicking::",
    "rust_begin_unwind",
    "__rust_end_short_backtrace",
    "core::result::unwrap_failed",
    "core::option::unwrap_failed",
    "core::option::expect_failed",
  ];

  /// Frame std puts above a thread's code or `main`.
  const START_MARK: &'static str = "__rust_begin_short_backtrace";

  /// Path prefixes of the logger's own hook frames.
  const LOGGER_PREFIXES: [&'static str; 2] = ["xrf_logging::panic::", "xrf_logging::log_setup::"];

  /// Name std writes for an unnamed function.
  const UNKNOWN: &'static str = "<unknown>";

  /// Separator between address and name in std's full format.
  const ADDRESS_END: &'static str = " - ";

  /// Creates the frame started by `line`, naming `symbol`.
  pub(crate) fn new(line: &str, symbol: &str) -> Self {
    let name: &str = symbol
      .split_once(Self::ADDRESS_END)
      .filter(|(address, _)| address.trim().starts_with("0x"))
      .map_or(symbol, |(_, name)| name.trim());

    Self {
      symbols: vec![name.to_owned()],
      text: line.to_owned(),
    }
  }

  /// Adds a location or inlined symbol line.
  pub(crate) fn push_line(&mut self, line: &str) {
    let trimmed: &str = line.trim_start();

    if !trimmed.starts_with("at ") {
      self.symbols.push(trimmed.to_owned());
    }

    self.text.push('\n');
    self.text.push_str(line);
  }

  /// Returns the frame's text as std wrote it.
  pub(crate) fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns whether the frame is the program's own: a path that is neither std's nor the logger's. Without symbols own
  /// frames read `<unknown>` or a system export name, so none counts.
  pub(crate) fn is_own(&self) -> bool {
    self.symbols.iter().any(|symbol| symbol.contains("::")) && !self.is_std() && !self.is_logger()
  }

  /// Returns whether every function in the frame is std's, its trait impls included.
  pub(crate) fn is_std(&self) -> bool {
    self.is_all_under(&Self::STD_PREFIXES)
  }

  /// Returns whether the frame handles the panic rather than causing it.
  pub(crate) fn is_handling(&self) -> bool {
    self.has_mark(&Self::HANDLING_MARKS)
  }

  /// Returns whether the frame is the logger's own.
  pub(crate) fn is_logger(&self) -> bool {
    self.is_all_under(&Self::LOGGER_PREFIXES)
  }

  /// Returns whether std starts a thread's code or `main` below this frame.
  pub(crate) fn is_start(&self) -> bool {
    self.has_mark(&[Self::START_MARK])
  }

  /// Returns whether the frame is a system frame: a pathless name such as `main` or `RtlUserThreadStart`, or std's.
  /// Unnamed frames never count.
  pub(crate) fn is_system(&self) -> bool {
    self.is_std()
      || self
        .symbols
        .iter()
        .all(|symbol| !symbol.contains("::") && symbol != Self::UNKNOWN)
  }

  /// Returns whether every function in the frame lies under one of `prefixes`, read off its path: a method's
  /// qualifying type (`<xrf_logging::log_setup::LogSetup>::log_panics`) or trait impl (`<alloc::boxed::Box<..> as
  /// ..>::call`) is under the path the `<` opens, as Unix toolchains name them.
  fn is_all_under(&self, prefixes: &[&str]) -> bool {
    self.symbols.iter().all(|symbol| {
      let path: &str = symbol.strip_prefix('<').unwrap_or(symbol);

      prefixes.iter().any(|prefix| path.starts_with(prefix))
    })
  }

  /// Returns whether a function in the frame contains any of `marks`.
  fn has_mark(&self, marks: &[&str]) -> bool {
    self
      .symbols
      .iter()
      .any(|symbol| marks.iter().any(|mark| symbol.contains(mark)))
  }
}
