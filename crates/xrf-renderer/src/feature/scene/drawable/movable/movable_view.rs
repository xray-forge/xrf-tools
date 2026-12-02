use xrf_math::glam::Vec3;
use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageArray, StorageArrayMut};

use crate::contract::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::lighting::shadows::shadow_cut::ShadowCut;
use crate::feature::scene::drawable::casters::per_frame_casters::PerFrameCasters;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::static_scene::StaticScene;

/// The static scene's movable objects as a view casts them into the sun's cascades: how far from the eye the farthest
/// stands, which the cascades they land in are found by, and a cut a cascade, its lists and draw arguments, which each
/// frame's cull of the movable rows alone fills. The cascade's own view culls and draws them, so a cut's view is unused.
pub(crate) struct MovableView {
  view_layout: wgpu::BindGroupLayout,
  /// Metres from the eye the farthest movable object reaches, while any stands and the sun's cascades shadow the view.
  reach: Option<f32>,
  cuts: Vec<ShadowCut>,
  /// The cuts readied this frame, the nearest cascades' first.
  readied: usize,
}

impl MovableView {
  pub(crate) fn new(view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      view_layout: view_layout.clone(),
      reach: None,
      cuts: Vec::new(),
      readied: 0,
    }
  }

  /// Finds how far from the `eye` the movable objects of `statics` reach this frame, where `cascades` shadow the view,
  /// no farther than they reach; none where no movable object stands or no cascade casts.
  pub(crate) fn prepare(&mut self, statics: &StaticScene, eye: Vec3, cascades: Option<&RenderShadowSettings>) {
    self.readied = 0;
    self.reach = cascades
      .and_then(|settings| settings.get_reach(RENDER_MAX_SHADOW_CASCADES as u32))
      .and_then(|farthest| {
        statics
          .list_movable()
          .map(|(_, object)| object.sphere.truncate().distance(eye) + object.sphere.w)
          .reduce(f32::max)
          .map(|reach| reach.min(farthest))
      });
  }

  /// What the movable objects cast into the sun's cascades every frame: out to their reach; none where none casts.
  pub(crate) fn get_sun_casters(&self) -> Option<PerFrameCasters> {
    self.reach.map(MovableShadowCasters::get_sun_casters)
  }

  /// Whether any movable object casts into the cascades this frame.
  pub(crate) fn is_casting(&self) -> bool {
    self.reach.is_some()
  }

  /// Readies a cut for each cascade `settings` draw that the movable objects' reach may land in, while any casts: its
  /// lists as large as the scene's and its arguments reset, which `encoder` takes.
  pub(crate) fn commit(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    statics: &StaticScene,
    settings: &RenderShadowSettings,
  ) {
    let count: usize = self
      .reach
      .map_or(0, |reach| LevelShadows::get_reached_count(settings, reach));
    let list_bytes: u64 = statics.cull.get_list_bytes();

    while self.cuts.len() < count {
      self
        .cuts
        .push(ShadowCut::new(device, &self.view_layout, "sun shadow movable"));
    }

    for cut in &mut self.cuts[..count] {
      cut.reserve_lists(device, list_bytes);
      statics.cull.reset_args(encoder, &cut.args);
    }

    // A cascade they no longer reach keeps no lists.
    for cut in &mut self.cuts[count..] {
      cut.release_lists();
    }

    self.readied = count;
  }

  /// The movable objects as the sun's cascades draw them this frame, through the cuts readied; none where none was.
  pub(crate) fn get_shadow_casters<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      textures,
      statics,
      cull,
      ..
    }: ViewRecord<'a>,
  ) -> Option<MovableShadowCasters<'a>> {
    if self.readied == 0 {
      return None;
    }

    let mut cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

    for (cut, readied) in cuts.iter_mut().zip(&self.cuts[..self.readied]) {
      let args: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow movable arguments", &readied.args);
      let lists: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow movable lists", readied.get_lists());

      *cut = Some(MovableCut {
        args,
        cull: statics.get_cull_parameters(StorageArrayMut::new(lists), StorageArrayMut::new(args)),
        layouts: statics.get_layout_draws(StorageArray::new(lists)),
      });
    }

    Some(MovableShadowCasters {
      passes,
      textures,
      params: cull,
      cuts,
    })
  }
}

impl ViewFeature for MovableView {
  fn release(&mut self) {
    self.reach = None;
    self.cuts.clear();
    self.readied = 0;
  }
}
