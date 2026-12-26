/// Resting position of an item's model in the world, judged from its shape because the file does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModelRest {
  /// On its back, with the front up.
  #[default]
  Lying,
  /// Upright, with the front to the side.
  Standing,
}
