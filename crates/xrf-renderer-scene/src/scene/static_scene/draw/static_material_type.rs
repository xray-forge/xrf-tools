use xrf_renderer_contract::VertexLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;

/// Special shading of a deferred surface, which splits its class's draws into batches.
///
/// Each type has its own specialised pipeline, as with HDRP Lit's Material Type, so its shading is compiled out of the
/// others.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StaticMaterialType {
  /// Any other surface, with textures, normal maps and lightmap read by its flags.
  Standard,
  /// Terrain with blended detail layers, always opaque.
  Terrain,
  /// Surface marched by its height: by steep parallax where its material asks for it, or by parallax occlusion, which
  /// also takes surfaces whose material does not.
  Parallax,
  /// Cut-out branches and leaves of a swaying tree, lit as foliage.
  Foliage,
}

impl StaticMaterialType {
  pub const ALL: [Self; 4] = [Self::Standard, Self::Terrain, Self::Parallax, Self::Foliage];

  /// Returns whether a surface of this type can have `class` on `layout`, which with its mobility decides the batches
  /// in `StaticBatch::ALL`.
  ///
  /// - Standard fits every combination.
  /// - Terrain is only opaque in the baked layout, since it covers only the level's own geometry.
  /// - Parallax is opaque or cut out in every layout, since any mesh may have it.
  /// - Foliage is only cut out in the tree layout.
  pub const fn is_drawn_in(self, layout: VertexLayout, class: StaticClass) -> bool {
    match self {
      Self::Standard => true,
      Self::Terrain => matches!(layout, VertexLayout::Baked) && matches!(class, StaticClass::Opaque),
      Self::Parallax => class.is_deferred(),
      Self::Foliage => matches!(layout, VertexLayout::Tree) && matches!(class, StaticClass::CutOut),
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
