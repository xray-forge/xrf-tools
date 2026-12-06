/// Panel window width since opening: the widest content width with frame, which it never shrinks below until closed so
/// it does not jitter, and the overshoot from scroll bar and spacing, which the next cap subtracts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct DeveloperPanelWidth {
  pub widest: f32,
  pub excess: f32,
}
