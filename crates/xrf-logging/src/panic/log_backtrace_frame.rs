/// One frame of a backtrace as std writes it: its numbered line, a line for each symbol inlined into it, and the place
/// of each, kept as written.
#[derive(Clone, Debug)]
pub(crate) struct LogBacktraceFrame {
  /// The function names it holds, the frame's own last.
  symbols: Vec<String>,
  /// Its lines as std wrote them.
  text: String,
}

impl LogBacktraceFrame {
  /// What the names of std's own frames start with, an impl of one of its traits among them.
  const STD_PREFIXES: [&'static str; 9] = [
    "std::",
    "core::",
    "alloc::",
    "<std::",
    "<core::",
    "<alloc::",
    "__rustc::",
    "rust_begin_unwind",
    "panic_unwind::",
  ];

  /// What the names of the frames that handle a panic, from the panicking call to the hook, hold.
  const HANDLING_MARKS: [&'static str; 7] = [
    "std::panicking::",
    "core::panicking::",
    "rust_begin_unwind",
    "__rust_end_short_backtrace",
    "core::result::unwrap_failed",
    "core::option::unwrap_failed",
    "core::option::expect_failed",
  ];

  /// What std names the frame a thread's own code, or a program's `main`, starts below.
  const START_MARK: &'static str = "__rust_begin_short_backtrace";

  /// What the names of the logger's own frames start with: the hook capturing the backtrace.
  const LOGGER_PREFIXES: [&'static str; 2] = ["xrf_logging::panic::", "xrf_logging::log_setup::"];

  /// What std writes for a function it found no name of, as in a build without symbols.
  const UNKNOWN: &'static str = "<unknown>";

  /// What parts a frame's address from the function's name, where std writes the address (its full format).
  const ADDRESS_END: &'static str = " - ";

  /// The frame `line` begins, which names `symbol`, written after the frame's address where std writes one.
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

  /// Adds `line` to the frame: the place of a symbol, or a symbol inlined into it.
  pub(crate) fn push_line(&mut self, line: &str) {
    let trimmed: &str = line.trim_start();

    if !trimmed.starts_with("at ") {
      self.symbols.push(trimmed.to_owned());
    }

    self.text.push('\n');
    self.text.push_str(line);
  }

  /// The frame as std wrote it, every line of it.
  pub(crate) fn get_text(&self) -> &str {
    &self.text
  }

  /// Whether it is the program's own code, named so: a function named by a path that is neither std's nor the
  /// logger's. A build without symbols names none so: its own frames read `<unknown>` or the nearest name the system
  /// exports, as `_guard_xfg_dispatch_icall_nop`, while std's, built with symbols, still read as std's.
  pub(crate) fn is_own(&self) -> bool {
    self.symbols.iter().any(|symbol| symbol.contains("::")) && !self.is_std() && !self.is_logger()
  }

  /// Whether every function the frame holds is std's.
  pub(crate) fn is_std(&self) -> bool {
    self
      .symbols
      .iter()
      .all(|symbol| Self::STD_PREFIXES.iter().any(|prefix| symbol.starts_with(prefix)))
  }

  /// Whether the frame is part of handling the panic rather than the code that panicked.
  pub(crate) fn is_handling(&self) -> bool {
    self.has_mark(&Self::HANDLING_MARKS)
  }

  /// Whether the frame is the logger's own.
  pub(crate) fn is_logger(&self) -> bool {
    self
      .symbols
      .iter()
      .all(|symbol| Self::LOGGER_PREFIXES.iter().any(|prefix| symbol.starts_with(prefix)))
  }

  /// Whether the frame is the one std starts a thread's code, or `main`, below.
  pub(crate) fn is_start(&self) -> bool {
    self.has_mark(&[Self::START_MARK])
  }

  /// Whether the frame is the system's, below a program's own: a name with no path, as `main`, `invoke_main` or
  /// `RtlUserThreadStart`, or std's. A frame std found no name of is nobody's known, so never the system's.
  pub(crate) fn is_system(&self) -> bool {
    self.is_std()
      || self
        .symbols
        .iter()
        .all(|symbol| !symbol.contains("::") && symbol != Self::UNKNOWN)
  }

  /// Whether a function it holds names any of `marks`.
  fn has_mark(&self, marks: &[&str]) -> bool {
    self
      .symbols
      .iter()
      .any(|symbol| marks.iter().any(|mark| symbol.contains(mark)))
  }
}
