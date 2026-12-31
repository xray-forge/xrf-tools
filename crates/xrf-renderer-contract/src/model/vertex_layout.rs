/// Vertex layout of static geometry in its arena, in words that `shaders/static/vertex.wgsl` reads at the same offsets.
///
/// The order is position, binormal, normal, tangent, base coordinate, and a word whose meaning depends on the layout.
/// The position is three plain floats and comes first, so an acceleration structure can read the arena directly.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VertexLayout {
  /// Baked sector geometry, with the base coordinate as two shorts and a lightmap coordinate.
  Baked,
  /// Tree geometry, with the base coordinate as four shorts, of which the last two hold the sway, and no lightmap.
  Tree,
  /// Spawned model, with the base coordinate as two floats and no lightmap; its hemisphere comes from its place.
  Model,
}

impl VertexLayout {
  pub const ALL: [Self; 3] = [Self::Baked, Self::Tree, Self::Model];

  /// Number of layouts.
  pub const COUNT: usize = Self::ALL.len();

  /// Words of a vertex, the same in every layout.
  pub const STRIDE: u32 = 8;

  /// Offsets of a vertex's words: position (three words), binormal, normal, tangent, base coordinate, and the layout's
  /// own word.
  pub const POSITION: usize = 0;
  pub const BINORMAL: usize = 3;
  pub const NORMAL: usize = 4;
  pub const TANGENT: usize = 5;
  pub const UV: usize = 6;
  pub const EXTRA: usize = 7;

  /// Normal of a geometry without its own: along `z`, packed as by [`Self::pack_direction`].
  pub const NEUTRAL_NORMAL: u32 = 0x0080_80FF;
  /// Tangent of a geometry without its own: along `x`.
  pub const NEUTRAL_TANGENT: u32 = 0x00FF_8080;
  /// Binormal of a geometry without its own: along `y`.
  pub const NEUTRAL_BINORMAL: u32 = 0x0080_FF80;

  pub const fn get_index(self) -> usize {
    match self {
      Self::Baked => 0,
      Self::Tree => 1,
      Self::Model => 2,
    }
  }

  /// Returns the vertex entry point of the static draws that reads the layout.
  pub const fn get_vertex_entry(self) -> &'static str {
    match self {
      Self::Baked => "vs_baked",
      Self::Tree => "vs_tree",
      Self::Model => "vs_model",
    }
  }

  /// Packs a unit direction as a `D3DCOLOR`: `z`, `y` and `x` from `-1..1` to a byte each, with the fourth byte zero.
  pub fn pack_direction([x, y, z]: [f32; 3]) -> u32 {
    let byte = |value: f32| -> u32 { ((value.clamp(-1.0, 1.0) * 0.5 + 0.5) * 255.0).round() as u32 };

    byte(z) | (byte(y) << 8) | (byte(x) << 16)
  }
}
