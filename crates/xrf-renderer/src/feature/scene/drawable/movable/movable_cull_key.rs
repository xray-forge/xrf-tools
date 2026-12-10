use xrf_math::glam::{Mat4, Vec4};

use crate::camera::camera_view::CameraView;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::scene::static_scene::static_scene::StaticScene;

/// Everything a cascade's cull of the movable rows reads, which its lists are kept by: the cascade's view, what of the
/// view's cull uniform the movable rows are tested by, how the scene's rows and lists are laid out, which lists it
/// filled, and the movable changes logged when it ran.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MovableCullKey {
  /// The cascade's view and projection, whose planes keep a row.
  pub view_projection: Mat4,
  /// The rows walked and the draw lists written (`row_count`, `batch_count`).
  pub row_count: u32,
  pub batch_count: u32,
  /// What drops or picks a row's band by its screen area from the eye (`glod_start`, `glod_end`, `discard_below`,
  /// `lod_origin`).
  pub glod_start: f32,
  pub glod_end: f32,
  pub discard_below: f32,
  pub lod_origin: Vec4,
  /// Items added and removed, which move rows, slots, clusters and the lists' regions.
  pub contents: usize,
  /// Bytes of the lists, which the cut's are made as large as.
  pub list_bytes: u64,
  /// The lists it filled (`ShadowCulls::get_generation`).
  pub lists: u64,
  /// The scene's movable changes when it ran, asked since.
  pub movable_contents: usize,
}

impl MovableCullKey {
  /// The key of a cull this frame through `view`, with the view's cull uniform `params`, over `statics` and into the
  /// lists numbered `lists`.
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

  /// Whether lists culled by `culled` still hold for a cull keyed `self`: every input read equal, and no movable change
  /// since that cull where the view reaches, as `is_changed_since` answers from its count of movable changes.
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
