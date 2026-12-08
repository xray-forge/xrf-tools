use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
use crate::contract::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::movable::movable_cull_key::MovableCullKey;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::static_scene::StaticScene;

/// Movable objects as a view casts them into sun cascades: the cascades' reach while any stands, and a slot of the
/// view's shadow culls per cascade, the culls' first, whose lists a cull of the movable rows fills, kept while nothing
/// that cull reads changed. The cascade's own view draws them.
#[derive(Default)]
pub(crate) struct MovableView {
  /// The farthest cascade's reach from the eye, while any movable object stands and sun cascades shadow the view.
  reach: Option<f32>,
  /// Cascades they reach this frame, each the slot of its index (`add_slots`).
  count: usize,
  /// What each slot's lists were last culled by, none where they hold nothing a draw may read.
  culled: [Option<MovableCullKey>; RENDER_MAX_SHADOW_CASCADES],
  /// Slots readied this frame, by cascade: those this frame draws the movable objects into.
  readied: [bool; RENDER_MAX_SHADOW_CASCADES],
  /// Slots culled this frame, by cascade: the readied ones whose kept lists no longer hold.
  is_culled: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl MovableView {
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

  /// Whether the slot of `cascade` is culled this frame, rather than its kept lists drawn.
  #[cfg(test)]
  pub(crate) fn is_culled(&self, cascade: usize) -> bool {
    self.is_culled[cascade]
  }

  /// Adds a slot of `culls` for each cascade in `settings` they reach, its index, before any other view of the frame
  /// takes one: so a slot stands where the lists its last cull left are.
  ///
  /// # Panics
  ///
  /// Where `culls` was given a slot this frame before.
  pub(crate) fn add_slots(&mut self, culls: &mut ShadowCulls, settings: &RenderShadowSettings) {
    self.count = self
      .reach
      .map_or(0, |reach| LevelShadows::get_reached_count(settings, reach));

    // A cascade they no longer reach keeps no lists.
    for culled in self.culled.iter_mut().skip(self.count) {
      *culled = None;
    }

    for index in 0..self.count {
      assert_eq!(
        culls.add_slot() as usize,
        index,
        "the movable objects take the shadow culls' first slots"
      );
    }
  }

  /// Readies the slot of each cascade this frame draws the movable objects into, through the view it draws at (`drawn`)
  /// once `culls` were reserved: its kept lists where nothing its last cull read changed and `culls` kept the slot, else
  /// a cull into it with the view's cull uniform `params`, its arguments reset through `encoder`.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    culls: &mut ShadowCulls,
    (statics, params): (&StaticScene, &StaticCullUniform),
    drawn: &[Option<CameraView>; RENDER_MAX_SHADOW_CASCADES],
  ) {
    for (index, view) in drawn.iter().enumerate().take(self.count) {
      let Some(view) = view else {
        continue;
      };
      let slot: u32 = index as u32;
      let key: MovableCullKey = MovableCullKey::new(view, params, statics);
      let frustum: CameraFrustum = view.get_frustum();
      let is_held: bool = culls.is_kept(slot)
        && self.culled[index].is_some_and(|culled| {
          key.is_held_by(&culled, |since| {
            statics.is_movable_changed_since(since, |sphere| frustum.reaches(sphere))
          })
        });

      if !is_held {
        culls.cull(encoder, &statics.cull, slot, &frustum.planes, ShadowCull::Movable);
        self.culled[index] = Some(key);
      }

      self.readied[index] = true;
      self.is_culled[index] = !is_held;
    }
  }

  /// Forgets what the slots were culled by, where the frame was not submitted: a cull it held never ran.
  pub(crate) fn abandon_frame(&mut self) {
    for (culled, is_culled) in self.culled.iter_mut().zip(self.is_culled) {
      if is_culled {
        *culled = None;
      }
    }
  }

  /// Returns the movable sun casters through the readied slots of the view's shadow culls; `None` when none was
  /// readied.
  pub(crate) fn get_shadow_casters<'a>(
    &'a self,
    ViewRecord {
      passes,
      textures,
      statics,
      shadow_culls: culled,
      ..
    }: ViewRecord<'a>,
  ) -> Option<MovableShadowCasters<'a>> {
    if !self.readied.contains(&true) {
      return None;
    }

    let mut cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

    for (slot, (cut, _)) in (0_u32..)
      .zip(cuts.iter_mut().zip(self.readied))
      .filter(|(_, (_, is_readied))| *is_readied)
    {
      *cut = Some(MovableCut {
        args: culled.args,
        offset: culled.get_args_offset(slot),
        layouts: culled.get_layout_draws(&statics, slot),
      });
    }

    Some(MovableShadowCasters { passes, textures, cuts })
  }
}

impl ViewFeature for MovableView {
  fn release(&mut self) {
    self.reach = None;
    self.count = 0;
    self.culled = [None; RENDER_MAX_SHADOW_CASCADES];
    self.readied = [false; RENDER_MAX_SHADOW_CASCADES];
    self.is_culled = [false; RENDER_MAX_SHADOW_CASCADES];
  }
}
