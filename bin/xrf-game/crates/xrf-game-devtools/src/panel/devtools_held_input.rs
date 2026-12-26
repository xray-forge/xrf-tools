/// Input being dragged or typed but not entered yet, by the key of its control, which shows it instead of the game's
/// value.
///
/// A control must hold it again in each build. One that is not drawn, as in a closed section, loses it and later shows
/// the game's value again.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsHeldInput<T> {
  /// Input held in the last build, which this build's controls show.
  last: Option<KeyedInput<T>>,
  /// Input held in this build, for the next one.
  next: Option<KeyedInput<T>>,
}

impl<T> DevtoolsHeldInput<T> {
  /// Begins a panel's build: the last build's input is shown, and dropped unless a control holds it again.
  pub(crate) fn begin_build(&mut self) {
    self.last = self.next.take();
  }

  /// Returns the input that the control of `key` held in the last build.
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

/// Input with the key of its control.
#[derive(Debug)]
struct KeyedInput<T> {
  key: String,
  value: T,
}
