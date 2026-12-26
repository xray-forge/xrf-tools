/// Whether the lights' contact shadows were marched this frame, for their visibility and draw to read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LightContact {
  Marched,
  Unmarched,
}

impl LightContact {
  /// Returns the state for contact shadows marched or not.
  pub(crate) fn of(is_marched: bool) -> Self {
    if is_marched { Self::Marched } else { Self::Unmarched }
  }
}
