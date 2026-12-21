/// What a slider was left at: a value, or back at what it resets to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DevtoolsSliderChange {
  Value(f32),
  Reset,
}
