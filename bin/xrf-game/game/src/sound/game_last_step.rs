/// Ground and sound of the last player step, not repeated by the next step on the same ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameLastStep {
  /// Ground game material id.
  pub ground: u16,
  /// Index of the ground step sound played.
  pub sound: usize,
}
