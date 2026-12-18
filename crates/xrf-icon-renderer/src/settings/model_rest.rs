/// How an item's model rests where the item lies in the world, which its shape tells: nothing in its file does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModelRest {
  /// On its back, its front up.
  #[default]
  Lying,
  /// Upright, its front to the side.
  Standing,
}
