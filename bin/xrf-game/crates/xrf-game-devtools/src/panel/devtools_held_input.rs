/// The input a panel's user is giving, dragged or typed and not entered yet, keyed by the control it is given to, which
/// shows it instead of the host's value. Only a control drawn holding it keeps it for the next build, so it never
/// outlives its control: shut away in a closed section or gone, one is drawn from the host's value again.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsHeldInput<T> {
  /// What the last build held, which this one's controls show.
  last: Option<KeyedInput<T>>,
  /// What this build holds, for the next one's.
  next: Option<KeyedInput<T>>,
}

impl<T> DevtoolsHeldInput<T> {
  /// Begins a panel's build: what the last one held is shown, and dropped unless it is held again.
  pub(crate) fn begin_build(&mut self) {
    self.last = self.next.take();
  }

  /// Returns the input the control of `key` was holding in the last build.
  pub(crate) fn get(&self, key: &str) -> Option<&T> {
    self
      .last
      .as_ref()
      .filter(|held| held.key == key)
      .map(|held| &held.value)
  }

  /// Holds `value` for the control of `key` until the next build.
  pub(crate) fn hold(&mut self, key: &str, value: T) {
    self.next = Some(KeyedInput {
      key: key.to_owned(),
      value,
    });
  }
}

/// An input and the key of the control it is given to.
#[derive(Debug)]
struct KeyedInput<T> {
  key: String,
  value: T,
}
