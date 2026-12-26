use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// Subset of the static scene's casters a shadow draw takes.
///
/// `Solid`, `SwayingSolid` and `Foliage` serve maps that keep foliage in a layer of its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasters {
  All,
  /// Casters that do not sway in the wind; the cull filling the list keeps movable ones apart.
  Static,
  Swaying,
  Movable,
  /// Every caster but foliage.
  Solid,
  /// Trunks and still parts of the trees.
  SwayingSolid,
  /// Swaying branches and leaves of the trees (`StaticMaterialType::Foliage`).
  Foliage,
}

impl ShadowCasters {
  /// Returns the batches it draws, in draw list order.
  pub(crate) fn list_batches(self) -> impl Iterator<Item = StaticBatch> {
    StaticBatch::list_deferred().filter(move |batch| self.has(*batch))
  }

  /// Returns whether the selection draws the casters of a batch.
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
