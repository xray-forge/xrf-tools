use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;

/// Special shading of a deferred surface, which splits its class's draws into batches.
///
/// Each type has its own specialised pipeline, as with HDRP Lit's Material Type, so its shading is compiled out of the
/// others.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticMaterialType {
  /// Any other surface, with textures, bumps and lightmap read by its flags.
  Standard,
  /// Terrain with blended detail layers, always opaque.
  Terrain,
  /// Bumped surface marched by its height: the engines' steep parallax, or parallax occlusion in its place or on a
  /// surface the engines leave flat.
  Parallax,
  /// Cut-out branches and leaves of a swaying tree, lit as foliage; their shadows let some sun through.
  Foliage,
}

impl StaticMaterialType {
  pub(crate) const ALL: [Self; 4] = [Self::Standard, Self::Terrain, Self::Parallax, Self::Foliage];

  /// Returns whether a surface of this type can have `class` on `layout`, which decides the batches in
  /// `StaticBatch::ALL`.
  ///
  /// - Standard fits every combination.
  /// - Terrain is only opaque in the baked layout, since its blenders (`LM_BMM_D`, `BMM_D_OLD`) dress only the level's
  ///   own geometry.
  /// - Parallax is opaque or cut out in every layout, since its classes (`LM`, `LM_AREF`, `V`, `V_AREF`) may dress any
  ///   mesh.
  /// - Foliage is only cut out in the tree layout.
  pub(crate) const fn is_drawn_in(self, layout: StaticLayout, class: StaticClass) -> bool {
    match self {
      Self::Standard => true,
      Self::Terrain => matches!(layout, StaticLayout::Baked) && matches!(class, StaticClass::Opaque),
      Self::Parallax => class.is_deferred(),
      Self::Foliage => matches!(layout, StaticLayout::Tree) && matches!(class, StaticClass::CutOut),
    }
  }

  pub(crate) const fn get_index(self) -> usize {
    match self {
      Self::Standard => 0,
      Self::Terrain => 1,
      Self::Parallax => 2,
      Self::Foliage => 3,
    }
  }
}
