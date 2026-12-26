use std::fmt::Display;

use xrf_collections::HashMap;

/// Log of failures that repeat every frame: each is logged when it starts or changes and once when it ends.
#[derive(Default)]
pub(crate) struct FrameFailureLog {
  /// Last logged message per kind of failure.
  failing: HashMap<&'static str, String>,
}

impl FrameFailureLog {
  /// Logs `error` for `what`, unless it repeats the last one logged for it.
  pub(crate) fn fail(&mut self, what: &'static str, error: &impl Display) {
    let text: String = error.to_string();

    if self.failing.get(what) != Some(&text) {
      log::error!("{what}: {text}");
      self.failing.insert(what, text);
    }
  }

  /// Marks `what` as working again, logging the recovery if it was failing.
  pub(crate) fn succeed(&mut self, what: &'static str) {
    if self.failing.remove(what).is_some() {
      log::info!("{what}: recovered");
    }
  }
}
