use xrf_renderer_contract::VertexLayout;
use xrf_renderer_core::{GraphBuffer, StorageArray};

use crate::feature::scene::statics::cull::shadow_cull_uniform::SHADOW_CULL_VIEWS;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;

/// Graph handles of a view's shadow culls (`ShadowCulls::import`): each group's visible lists, and every slot's draw
/// arguments.
#[derive(Clone, Copy)]
pub(crate) struct ShadowCullHandles {
  /// Lists of each group, where this frame reserved any.
  pub lists: [Option<GraphBuffer>; ShadowCulls::GROUPS],
  pub args: GraphBuffer,
  /// Bytes of a slot's visible list and of its draw arguments.
  pub region: u64,
  pub args_stride: u64,
}

impl ShadowCullHandles {
  /// Returns each layout's draws of `slot`'s visible list.
  ///
  /// # Panics
  ///
  /// Panics if this frame reserved no slot of its group (`ShadowCulls::reserve`).
  pub(crate) fn get_layout_draws(
    &self,
    scene: &StaticSceneHandles,
    slot: u32,
  ) -> [StaticDrawParameters; VertexLayout::COUNT] {
    let group: usize = slot as usize / SHADOW_CULL_VIEWS;
    let lists: GraphBuffer = self.lists[group].expect("a shadow view's slot is reserved before it is drawn");
    let offset: u64 = (slot as usize % SHADOW_CULL_VIEWS) as u64 * self.region;

    scene.get_layout_draws(StorageArray::new_range(lists, offset, self.region))
  }

  /// Returns the byte offset of `slot`'s draw arguments in `args`.
  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }
}
