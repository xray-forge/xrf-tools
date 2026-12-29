use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// Subset of the static scene's casters a shadow draw takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasters {
  All,
  /// Casters that do not sway in the wind; the cull filling the list keeps movable ones apart.
  Static,
  /// Trees that sway in the wind, whole.
  Swaying,
  Movable,
}

impl ShadowCasters {
  /// Returns the batches it draws, in draw list order.
  pub(crate) fn list_batches(self) -> impl Iterator<Item = StaticBatch> {
    StaticBatch::list_deferred().filter(move |batch| self.has(*batch))
  }

  /// Returns whether the selection draws the casters of a batch.
  pub(crate) fn has(self, batch: StaticBatch) -> bool {
    match self {
      Self::All => true,
      Self::Static => !batch.is_swaying,
      Self::Swaying => batch.is_swaying,
      Self::Movable => batch.layout == StaticLayout::Model,
    }
  }
}
