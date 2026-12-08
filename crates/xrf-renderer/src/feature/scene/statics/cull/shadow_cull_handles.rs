use xrf_renderer_core::{GraphBuffer, StorageArray};

use crate::feature::scene::statics::cull::shadow_cull_uniform::SHADOW_CULL_VIEWS;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// A view's shadow culls as its frame graph knows them (`ShadowCulls::import`): each group's visible lists, every
/// slot's draw arguments, and where a slot's range of each starts, which a shadow view's draws read.
#[derive(Clone, Copy)]
pub(crate) struct ShadowCullHandles {
  /// Each group's lists, where this frame reserved any.
  pub lists: [Option<GraphBuffer>; ShadowCulls::GROUPS],
  pub args: GraphBuffer,
  /// Bytes a slot's visible list takes, and its draw arguments.
  pub region: u64,
  pub args_stride: u64,
}

impl ShadowCullHandles {
  /// Each layout's draws of `slot`'s visible list.
  ///
  /// # Panics
  ///
  /// Where this frame reserved no slot of its group (`ShadowCulls::reserve`).
  pub(crate) fn get_layout_draws(
    &self,
    scene: &StaticSceneHandles,
    slot: u32,
  ) -> [StaticDrawParameters; StaticLayout::COUNT] {
    let group: usize = slot as usize / SHADOW_CULL_VIEWS;
    let lists: GraphBuffer = self.lists[group].expect("a shadow view's slot is reserved before it is drawn");
    let offset: u64 = (slot as usize % SHADOW_CULL_VIEWS) as u64 * self.region;

    scene.get_layout_draws(StorageArray::new_range(lists, offset, self.region))
  }

  /// Where `slot`'s draw arguments start in `args`.
  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }
}
