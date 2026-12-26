/// Whether the skies a fade needs are loaded; a fade waits for them before it starts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FadeSkies {
  Up,
  Waited,
}

impl FadeSkies {
  /// Returns the ready state when `is_up` is set, else the waiting one.
  pub(crate) fn of(is_up: bool) -> Self {
    if is_up { Self::Up } else { Self::Waited }
  }
}
