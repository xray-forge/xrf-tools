/// One frame of a backtrace as std writes it: its numbered line, a line for each symbol inlined into it, and the place
/// of each, kept as written.
#[derive(Clone, Debug)]
pub(crate) struct LogBacktraceFrame {
  /// The function names it holds, the frame's own last.
  symbols: Vec<String>,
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

  /// What the names of this crate's frames start with: the hook capturing the backtrace.
  const LOGGER_PREFIX: &'static str = "xrf_logging::";

  /// The frame `line` begins, which names `symbol`.
  pub(crate) fn new(line: &str, symbol: &str) -> Self {
    Self {
      symbols: vec![symbol.to_owned()],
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

  pub(crate) fn get_text(&self) -> &str {
    &self.text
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
      .all(|symbol| symbol.starts_with(Self::LOGGER_PREFIX))
  }

  /// Whether the frame is the one std starts a thread's code, or `main`, below.
  pub(crate) fn is_start(&self) -> bool {
    self.has_mark(&[Self::START_MARK])
  }

  /// Whether the frame is the system's, below a program's own: a name with no path, as `main`, `invoke_main` or
  /// `RtlUserThreadStart`, or std's.
  pub(crate) fn is_system(&self) -> bool {
    self.is_std() || self.symbols.iter().all(|symbol| !symbol.contains("::"))
  }

  fn has_mark(&self, marks: &[&str]) -> bool {
    self
      .symbols
      .iter()
      .any(|symbol| marks.iter().any(|mark| symbol.contains(mark)))
  }
}
