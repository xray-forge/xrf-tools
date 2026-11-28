use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use log::{LevelFilter, Log, Metadata, Record};

use crate::clipboard::platform_clipboard::PlatformClipboard;
use crate::clipboard::platform_clipboard_access::PlatformClipboardAccess;

/// The log's messages, kept for a test to read by a logger the process installs once.
struct KeptLog(Mutex<Vec<String>>);

impl KeptLog {
  /// Installs the logger where none is yet, answering it.
  fn install() -> &'static Self {
    // Another test may have installed it first; either way it is this one.
    let _ = log::set_logger(&KEPT_LOG);
    log::set_max_level(LevelFilter::Info);

    &KEPT_LOG
  }

  /// How many kept messages hold `part`.
  fn count(&self, part: &str) -> usize {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .filter(|message| message.contains(part))
      .count()
  }
}

impl Log for KeptLog {
  fn enabled(&self, _: &Metadata<'_>) -> bool {
    true
  }

  fn log(&self, record: &Record<'_>) {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(record.args().to_string());
  }

  fn flush(&self) {}
}

static KEPT_LOG: KeptLog = KeptLog(Mutex::new(Vec::new()));

/// What the double holds and whether it refuses, shared with the test.
#[derive(Default)]
struct Held {
  text: String,
  reads: usize,
  is_refusing: bool,
}

/// A clipboard in memory, refusing while told to.
struct TestClipboard(Rc<RefCell<Held>>);

impl PlatformClipboardAccess for TestClipboard {
  fn read(&self) -> Result<String, String> {
    let mut held = self.0.borrow_mut();

    held.reads += 1;

    if held.is_refusing {
      return Err(String::from("the test refuses a read"));
    }

    Ok(held.text.clone())
  }

  fn write(&self, text: &str) -> Result<(), String> {
    let mut held = self.0.borrow_mut();

    if held.is_refusing {
      return Err(String::from("the test refuses a write"));
    }

    held.text = text.to_owned();

    Ok(())
  }
}

/// A clipboard over the double, and what the double holds.
struct Tested {
  clipboard: PlatformClipboard,
  held: Rc<RefCell<Held>>,
}

impl Tested {
  fn new() -> Self {
    let held: Rc<RefCell<Held>> = Rc::new(RefCell::new(Held::default()));

    Self {
      clipboard: PlatformClipboard::new(Box::new(TestClipboard(Rc::clone(&held)))),
      held,
    }
  }
}

#[test]
fn writes_text_without_its_nuls_and_reads_it_back_only_when_asked() {
  let Tested { mut clipboard, held } = Tested::new();

  assert_eq!(clipboard.read(), None, "an empty clipboard reads as none");

  clipboard.write("INFO  level\0 opened");

  assert_eq!(held.borrow().text, "INFO  level opened");
  assert_eq!(held.borrow().reads, 1, "writing reads nothing");
  assert_eq!(clipboard.read().as_deref(), Some("INFO  level opened"));
}

#[test]
fn logs_a_refusing_clipboard_once_until_it_answers_again() {
  let log: &KeptLog = KeptLog::install();
  let Tested { mut clipboard, held } = Tested::new();

  held.borrow_mut().is_refusing = true;

  for _ in 0..3 {
    assert_eq!(clipboard.read(), None);
    clipboard.write("text");
  }

  assert_eq!(log.count("the test refuses a read"), 1);
  assert_eq!(log.count("the test refuses a write"), 1);

  // Answering again, a later refusal is told again.
  held.borrow_mut().is_refusing = false;
  clipboard.write("text");
  held.borrow_mut().is_refusing = true;
  clipboard.write("text");

  assert_eq!(log.count("the test refuses a write"), 2);
}
