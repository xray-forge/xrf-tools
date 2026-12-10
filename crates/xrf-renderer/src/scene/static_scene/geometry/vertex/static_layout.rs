/// How a static geometry's vertices are laid out in their arena, as words in this order: position (three plain floats,
/// first, so an acceleration structure reads the arena in place), binormal, normal, tangent, base coordinate, and a
/// word the layout gives the meaning of. `shaders/static/vertex.wgsl` reads them by the same offsets.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticLayout {
  /// A sector's baked geometry: the base coordinate as two shorts, and a lightmap coordinate.
  Baked,
  /// A tree's: the base coordinate as four shorts (the last two its sway), and no lightmap.
  Tree,
  /// A spawned model's: the base coordinate as two floats, and no lightmap, its hemisphere from its place.
  Model,
}

impl StaticLayout {
  pub(crate) const ALL: [Self; 3] = [Self::Baked, Self::Tree, Self::Model];

  /// Layouts there are, which every per-layout array is sized by.
  pub(crate) const COUNT: usize = Self::ALL.len();

  /// Words a vertex takes: every layout comes to eight.
  pub(crate) const STRIDE: u32 = 8;

  /// Where each of a vertex's words stands: its position's three, then its binormal, normal and tangent, its base
  /// coordinate, and its layout's own word.
  pub(crate) const POSITION: usize = 0;
  pub(crate) const BINORMAL: usize = 3;
  pub(crate) const NORMAL: usize = 4;
  pub(crate) const TANGENT: usize = 5;
  pub(crate) const UV: usize = 6;
  pub(crate) const EXTRA: usize = 7;

  pub(crate) const fn get_index(self) -> usize {
    match self {
      Self::Baked => 0,
      Self::Tree => 1,
      Self::Model => 2,
    }
  }

  /// The static draws' vertex entry point that reads it.
  pub(crate) const fn get_vertex_entry(self) -> &'static str {
    match self {
      Self::Baked => "vs_baked",
      Self::Tree => "vs_tree",
      Self::Model => "vs_model",
    }
  }
}
