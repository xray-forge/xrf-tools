use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_contract::CameraView;

use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::scene::static_scene::static_scene::StaticScene;

/// Inputs of a cascade's cull of the movable rows. Its lists are kept while they stay equal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MovableCullKey {
  /// View and projection of the cascade, whose planes cull a row.
  pub view_projection: Mat4,
  /// Number of rows walked and of draw lists written (`row_count`, `batch_count`).
  pub row_count: u32,
  pub batch_count: u32,
  /// Settings that drop a row or pick its band by its screen area (`glod_start`, `glod_end`, `discard_below`,
  /// `lod_origin`).
  pub glod_start: f32,
  pub glod_end: f32,
  pub discard_below: f32,
  pub lod_origin: Vec4,
  /// Count of items added and removed, which moves rows, slots, clusters and list regions.
  pub contents: usize,
  /// Size of the lists in bytes.
  pub list_bytes: u64,
  /// Generation of the lists it filled (`ShadowCulls::get_generation`).
  pub lists: u64,
  /// Count of the scene's movable changes when it ran.
  pub movable_contents: usize,
}

impl MovableCullKey {
  /// Creates the key of a cull this frame through `view`, with its uniform `params`, over `statics` into the lists of
  /// generation `lists`.
  pub(crate) fn new(view: &CameraView, params: &StaticCullUniform, statics: &StaticScene, lists: u64) -> Self {
    Self {
      view_projection: view.get_view_projection(),
      row_count: params.row_count,
      batch_count: params.batch_count,
      glod_start: params.glod_start,
      glod_end: params.glod_end,
      discard_below: params.discard_below,
      lod_origin: params.lod_origin,
      contents: statics.get_contents(),
      list_bytes: statics.cull.get_list_bytes(),
      lists,
      movable_contents: statics.get_movable_contents(),
    }
  }

  /// Returns whether the lists culled by `culled` still hold for `self`: every input equal, and `is_changed_since`
  /// reporting no movable change within the view since its count.
  pub(crate) fn is_held_by(&self, culled: &Self, is_changed_since: impl Fn(usize) -> bool) -> bool {
    self.view_projection == culled.view_projection
      && self.row_count == culled.row_count
      && self.batch_count == culled.batch_count
      && self.glod_start.to_bits() == culled.glod_start.to_bits()
      && self.glod_end.to_bits() == culled.glod_end.to_bits()
      && self.discard_below.to_bits() == culled.discard_below.to_bits()
      && self.lod_origin == culled.lod_origin
      && self.contents == culled.contents
      && self.list_bytes == culled.list_bytes
      && self.lists == culled.lists
      && !is_changed_since(culled.movable_contents)
  }
}
