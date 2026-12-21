use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// Subset of static scene casters a shadow draw takes: all, the static ones (all but trees), the swaying ones (trees),
/// or the movable models drawn every frame; and, for a map keeping foliage in a layer of its own, all or the swaying
/// ones without it, and it alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasters {
  All,
  /// Casters that do not sway in the wind; the cull filling the list separates movable ones.
  Static,
  Swaying,
  Movable,
  /// Every caster but foliage.
  Solid,
  /// The trees' trunks and still parts.
  SwayingSolid,
  /// The trees' swaying branches and leaves (`StaticMaterialType::Foliage`).
  Foliage,
}

impl ShadowCasters {
  /// Whether it draws the casters of a batch.
  pub(crate) fn has(self, batch: StaticBatch) -> bool {
    let is_tree: bool = batch.layout == StaticLayout::Tree;
    let is_foliage: bool = batch.material_type == StaticMaterialType::Foliage;

    match self {
      Self::All => true,
      Self::Static => !is_tree,
      Self::Swaying => is_tree,
      Self::Movable => batch.layout == StaticLayout::Model,
      Self::Solid => !is_foliage,
      Self::SwayingSolid => is_tree && !is_foliage,
      Self::Foliage => is_foliage,
    }
  }
}
