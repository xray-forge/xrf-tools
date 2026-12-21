use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;

/// Which shading a deferred surface takes beyond what every surface takes, which splits its class's draws into batches
/// beside their layout: each type is drawn by a pipeline specialised to it, its shading compiled out of every other
/// type's (HDRP Lit's Material Type).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticMaterialType {
  /// Everything else: its textures, bumps and lightmap read as its flags say.
  Standard,
  /// A terrain, every texel written into the G-buffer by its blended detail layers.
  Terrain,
  /// A bumped surface its height marches: the engines' steep parallax, or the parallax occlusion in its place or on a
  /// bumped surface the engines leave flat.
  Parallax,
  /// A swaying tree's cut-out branches and leaves, lit as foliage, whose shadows let a share of the sun through.
  Foliage,
}

impl StaticMaterialType {
  pub(crate) const ALL: [Self; 4] = [Self::Standard, Self::Terrain, Self::Parallax, Self::Foliage];

  /// Whether a surface of this type can stand in `class` on `layout`, which decides the batches there are
  /// (`StaticBatch::ALL`). Every class takes the standard shading. A terrain stands only opaque in the baked layout:
  /// its blenders (`LM_BMM_D`, `BMM_D_OLD`) are the level compiler's, for the level's own geometry. A parallax
  /// surface's classes (`LM`, `LM_AREF`, `V`, `V_AREF`) may dress any mesh, so it stands in every layout, opaque or cut
  /// out; a translucent surface is never marched. Foliage stands only cut out in the tree layout.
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
