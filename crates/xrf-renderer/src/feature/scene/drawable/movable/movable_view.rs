use xrf_math::glam::Vec3;
use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageArray, StorageArrayMut};

use crate::contract::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::lighting::shadows::shadow_view::ShadowView;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::static_scene::StaticScene;

/// Movable objects as a view casts them into sun cascades: the farthest reach from the eye, which picks cascades, and
/// one cut per cascade filled by each frame's movable cull. The cascade's own view culls and draws, so a cut's view is
/// unused.
pub(crate) struct MovableView {
  view_layout: wgpu::BindGroupLayout,
  /// Farthest movable object reach from the eye, while any exists and sun cascades shadow the view.
  reach: Option<f32>,
  cuts: Vec<ShadowView>,
  /// Cuts readied this frame, by cascade: those this frame draws the movable objects into.
  readied: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl MovableView {
  pub(crate) fn new(view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      view_layout: view_layout.clone(),
      reach: None,
      cuts: Vec::new(),
      readied: [false; RENDER_MAX_SHADOW_CASCADES],
    }
  }

  /// Computes how far from `eye` the movable objects of `statics` reach, when `cascades` shadow the view; `None`
  /// without movable objects or cascades.
  pub(crate) fn prepare(&mut self, statics: &StaticScene, eye: Vec3, cascades: Option<&RenderShadowSettings>) {
    self.readied = [false; RENDER_MAX_SHADOW_CASCADES];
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

  /// Returns the dynamic sun casters out to the reach; `None` when nothing casts.
  pub(crate) fn get_sun_casters(&self) -> Option<DynamicCasters> {
    self.reach.map(MovableShadowCasters::get_sun_casters)
  }

  /// Returns whether any movable object casts into the cascades this frame.
  pub(crate) fn is_casting(&self) -> bool {
    self.reach.is_some()
  }

  /// Readies a cut for each cascade in `settings` the reach may land in that this frame draws them into (`drawn`):
  /// lists sized like the scene's and reset arguments, written through `encoder`.
  pub(crate) fn commit(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    statics: &StaticScene,
    settings: &RenderShadowSettings,
    drawn: [bool; RENDER_MAX_SHADOW_CASCADES],
  ) {
    let count: usize = self
      .reach
      .map_or(0, |reach| LevelShadows::get_reached_count(settings, reach));
    let list_bytes: u64 = statics.cull.get_list_bytes();

    while self.cuts.len() < count {
      self
        .cuts
        .push(ShadowView::new(device, &self.view_layout, "sun shadow movable"));
    }

    self.readied = std::array::from_fn(|index| index < count && drawn[index]);

    for (cut, _) in self.cuts.iter_mut().zip(self.readied).filter(|(_, readied)| *readied) {
      cut.reserve_lists(device, list_bytes);
      statics.cull.reset_args(encoder, &cut.args);
    }

    // A cascade they no longer reach keeps no lists.
    for cut in &mut self.cuts[count..] {
      cut.release_lists();
    }
  }

  /// Returns this frame's movable sun casters through the readied cuts; `None` when none was readied.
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
    if !self.readied.contains(&true) {
      return None;
    }

    let mut cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

    for ((cut, readied), _) in cuts
      .iter_mut()
      .zip(&self.cuts)
      .zip(self.readied)
      .filter(|(_, is_readied)| *is_readied)
    {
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
    self.readied = [false; RENDER_MAX_SHADOW_CASCADES];
  }
}
