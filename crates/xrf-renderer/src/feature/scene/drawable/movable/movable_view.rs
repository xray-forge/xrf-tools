use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageArray, StorageArrayMut};

use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::lighting::shadows::shadow_view::ShadowView;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::movable::movable_cull_key::MovableCullKey;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::static_scene::StaticScene;

/// Movable objects as a view casts them into sun cascades: the cascades' reach while any stands, and one cut per
/// cascade whose lists a cull of the movable rows fills, kept while nothing that cull reads changed. The cascade's own
/// view culls and draws, so a cut's view is unused.
pub(crate) struct MovableView {
  view_layout: wgpu::BindGroupLayout,
  /// The farthest cascade's reach from the eye, while any movable object stands and sun cascades shadow the view.
  reach: Option<f32>,
  cuts: Vec<ShadowView>,
  /// What each cut's lists were last culled by, none where they hold nothing a draw may read.
  culled: [Option<MovableCullKey>; RENDER_MAX_SHADOW_CASCADES],
  /// Cuts readied this frame, by cascade: those this frame draws the movable objects into.
  readied: [bool; RENDER_MAX_SHADOW_CASCADES],
  /// Cuts culled this frame, by cascade: the readied ones whose kept lists no longer hold.
  is_culled: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl MovableView {
  pub(crate) fn new(view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      view_layout: view_layout.clone(),
      reach: None,
      cuts: Vec::new(),
      culled: [None; RENDER_MAX_SHADOW_CASCADES],
      readied: [false; RENDER_MAX_SHADOW_CASCADES],
      is_culled: [false; RENDER_MAX_SHADOW_CASCADES],
    }
  }

  /// Takes the farthest cascade's reach while `statics` holds any movable object and `cascades` shadow the view; `None`
  /// otherwise. Which cascades they land in, the cascades find from their bounds.
  pub(crate) fn prepare(&mut self, statics: &StaticScene, cascades: Option<&RenderShadowSettings>) {
    self.readied = [false; RENDER_MAX_SHADOW_CASCADES];
    self.is_culled = [false; RENDER_MAX_SHADOW_CASCADES];
    self.reach = cascades
      .and_then(|settings| settings.get_reach(RENDER_MAX_SHADOW_CASCADES as u32))
      .filter(|_| statics.get_movable_count() > 0);
  }

  /// Returns the dynamic sun casters out to the reach; `None` when nothing casts.
  pub(crate) fn get_sun_casters(&self) -> Option<DynamicCasters> {
    self.reach.map(MovableShadowCasters::get_sun_casters)
  }

  /// Returns whether any movable object casts into the cascades this frame.
  pub(crate) fn is_casting(&self) -> bool {
    self.reach.is_some()
  }

  /// Whether the cut of `cascade` is culled this frame, rather than its kept lists drawn.
  #[cfg(test)]
  pub(crate) fn is_culled(&self, cascade: usize) -> bool {
    self.is_culled[cascade]
  }

  /// Readies a cut for each cascade in `settings` this frame draws the movable objects into, through the view it draws
  /// at (`drawn`): its kept lists where nothing its last cull read changed, else lists sized like the scene's and reset
  /// arguments, written through `encoder`, for a cull with the view's cull uniform `params`.
  pub(crate) fn commit(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    (statics, params): (&StaticScene, &StaticCullUniform),
    settings: &RenderShadowSettings,
    drawn: &[Option<CameraView>; RENDER_MAX_SHADOW_CASCADES],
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

    for (index, cut) in self.cuts.iter_mut().enumerate().take(count) {
      let Some(view) = drawn[index] else {
        continue;
      };
      let key: MovableCullKey = MovableCullKey::new(&view, params, statics);
      let frustum: CameraFrustum = view.get_frustum();
      let is_made: bool = cut.reserve_lists(device, list_bytes);
      let is_held: bool = !is_made
        && self.culled[index].is_some_and(|culled| {
          key.is_held_by(&culled, |since| {
            statics.is_movable_changed_since(since, |sphere| frustum.reaches(sphere))
          })
        });

      if !is_held {
        statics.cull.reset_args(encoder, &cut.args);
        self.culled[index] = Some(key);
      }

      self.readied[index] = true;
      self.is_culled[index] = !is_held;
    }

    // A cascade they no longer reach keeps no lists.
    for (cut, culled) in self.cuts.iter_mut().zip(&mut self.culled).skip(count) {
      cut.release_lists();
      *culled = None;
    }
  }

  /// Forgets what the cuts were culled by, where the frame was not submitted: a cull it held never ran.
  pub(crate) fn abandon_frame(&mut self) {
    for (culled, is_culled) in self.culled.iter_mut().zip(self.is_culled) {
      if is_culled {
        *culled = None;
      }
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

    for (((cut, readied), _), is_culled) in cuts
      .iter_mut()
      .zip(&self.cuts)
      .zip(self.readied)
      .zip(self.is_culled)
      .filter(|((_, is_readied), _)| *is_readied)
    {
      let args: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow movable arguments", &readied.args);
      let lists: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow movable lists", readied.get_lists());

      *cut = Some(MovableCut {
        args,
        cull: statics.get_cull_parameters(StorageArrayMut::new(lists), StorageArrayMut::new(args)),
        layouts: statics.get_layout_draws(StorageArray::new(lists)),
        is_culled,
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
    self.culled = [None; RENDER_MAX_SHADOW_CASCADES];
    self.readied = [false; RENDER_MAX_SHADOW_CASCADES];
    self.is_culled = [false; RENDER_MAX_SHADOW_CASCADES];
  }
}
