use xrf_renderer_contract::{RenderOverlay, RenderSelection};

use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::scene::level::page::helpers::view::helper_sources::HelperSources;
use crate::scene::level::page::level_overlays::LevelOverlays;
use crate::scene::static_scene::draw::static_selection::StaticSelection;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Rebuilds the overlays drawn over the frame when the page's overlays or the selected spawned object's box changed.
  pub(crate) fn set_overlays(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    overlays: &[RenderOverlay],
    version: u64,
    selection: Option<&RenderSelection>,
  ) {
    self.features.overlays.set(scene, device, overlays, version, selection);
  }

  /// Returns what the selection marks in the scene, resolved again only when the target or the scene changes.
  ///
  /// Returns `None` when nothing is selected or the selected part is not in the scene yet.
  pub(crate) fn resolve_selection(
    &mut self,
    scene: &LevelScene,
    selection: Option<&RenderSelection>,
  ) -> Option<&StaticSelection> {
    self.features.overlays.resolve_selection(scene, selection)
  }

  /// Returns the overlays drawn over the frame, once built.
  pub(crate) fn get_overlays(&self) -> Option<&LevelOverlays> {
    self.features.overlays.get_overlays()
  }

  /// Rebuilds the helpers' wires and marks when the helpers, spawned objects or options in `sources` changed.
  pub(crate) fn set_helpers(&mut self, device: &wgpu::Device, sources: HelperSources<'_>) {
    self.features.helpers.set(device, sources);
  }

  /// Returns the helpers' wires and icons drawn over the frame.
  pub(crate) fn get_helper_draws(&self) -> HelperDraws<'_> {
    self.features.helpers.get_draws()
  }
}
