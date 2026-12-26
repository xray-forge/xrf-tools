/// Change made with a slider: a new value, or a reset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DevtoolsSliderChange {
  Value(f32),
  Reset,
}
