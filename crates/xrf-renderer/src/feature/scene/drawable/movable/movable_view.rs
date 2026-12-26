use xrf_renderer_contract::{CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};

use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::movable::movable_cull_key::MovableCullKey;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::static_scene::static_scene::StaticScene;

/// View's casting of movable objects into the sun cascades. Each cascade has a slot at the start of the view's shadow
/// culls, whose lists are kept while their cull's inputs stay the same.
#[derive(Default)]
pub(crate) struct MovableView {
  /// Farthest cascade's reach from the eye, `None` without a movable object or a sun cascade.
  reach: Option<f32>,
  /// Number of cascades reached this frame, each using the slot of its index (`add_slots`).
  count: usize,
  /// Key of each slot's last cull, `None` where its lists hold nothing a draw may read.
  culled: [Option<MovableCullKey>; RENDER_MAX_SHADOW_CASCADES],
  /// Cascades this frame draws the movable objects into.
  readied: [bool; RENDER_MAX_SHADOW_CASCADES],
  /// Readied cascades culled this frame, since their kept lists no longer hold.
  is_culled: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl MovableView {
  /// Takes the farthest cascade's reach while `statics` holds a movable object and `cascades` shadow the view, else
  /// `None`.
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

  /// Returns whether the slot of `cascade` is culled this frame instead of drawing its kept lists.
  #[cfg(test)]
  pub(crate) fn is_culled(&self, cascade: usize) -> bool {
    self.is_culled[cascade]
  }

  /// Claims a slot of `culls` for each cascade in `settings` they reach, at the cascade's own index, where its last
  /// cull left its lists.
  ///
  /// # Panics
  ///
  /// Panics if `culls` gave out a slot earlier this frame.
  pub(crate) fn add_slots(&mut self, culls: &mut ShadowCulls, settings: &RenderShadowSettings) {
    self.count = self
      .reach
      .map_or(0, |reach| LevelShadows::get_reached_count(settings, reach));

    // A cascade no longer reached keeps no lists.
    for culled in self.culled.iter_mut().skip(self.count) {
      *culled = None;
    }

    for index in 0..self.count {
      assert_eq!(
        culls.claim_slot(),
        Some(index as u32),
        "the movable objects claim the shadow culls' first slots"
      );
    }
  }

  /// Readies the slot of each cascade drawn this frame, through the view it draws at (`drawn`), after `culls` were
  /// reserved. A slot keeps its lists while their key holds, and is otherwise culled with `params`, its arguments reset
  /// through `encoder`.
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
      let key: MovableCullKey = MovableCullKey::new(view, params, statics, culls.get_generation(slot));
      let frustum: CameraFrustum = MovableShadowCasters::get_frustum(view);
      let is_held: bool = self.culled[index].is_some_and(|culled| {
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

  /// Returns the movable sun casters of the readied slots, or `None` when none was readied.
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
  /// Forgets every slot's key, since the abandoned frame's culls never ran.
  fn abandon_frame(&mut self) {
    for (culled, is_culled) in self.culled.iter_mut().zip(self.is_culled) {
      if is_culled {
        *culled = None;
      }
    }
  }
}
