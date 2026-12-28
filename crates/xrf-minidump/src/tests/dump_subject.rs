/// Thread that the dump of the tested program is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DumpSubject {
  /// Thread that crashed.
  Crashed,
  /// Thread that asked for the dump.
  Asking,
  /// Thread that stands still while another asks for its dump.
  Stuck,
}

impl DumpSubject {
  /// Finds the subject that `text` names in its debug format.
  pub(super) fn find(text: &str) -> Self {
    [Self::Crashed, Self::Asking, Self::Stuck]
      .into_iter()
      .find(|subject| format!("{subject:?}") == text)
      .expect("a listed subject")
  }
}
