use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_ask::LightShadowAsk;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::static_scene::static_scene::StaticScene;

impl LevelLightShadows {
  /// Settles the asks of every view of the scene for this frame, the driving view's first, whose casters the faces are
  /// drawn with.
  ///
  /// Every casting view's shadowed lights in view are marked seen first, so a full atlas evicts none of them. Each view
  /// then asks for faces for its lights in view, then for those kept ready, cast from the `statics`. A light that is
  /// gone, was replaced with the level's or casts no shadow any more gives its faces back.
  pub(crate) fn settle(&mut self, views: &[&LightAsks], lights: &LevelLights, statics: &StaticScene) {
    self.release_gone(lights);

    for asks in views.iter().filter(|asks| asks.frame.is_shadowing()) {
      for it in &asks.in_view {
        if lights.get_shadowed(it.key).is_some() {
          self.see(it.key);
        }
      }
    }

    for (index, asks) in views.iter().enumerate() {
      let frame: &LightsFrame = &asks.frame;

      if !frame.is_shadowing() {
        continue;
      }

      let sway: ShadowSway<'_> = ShadowSway {
        amplitude: frame.sway_amplitude,
        reach: statics.get_sway_reach(),
        time: frame.time,
        places: statics.list_swaying(),
      };

      self.cast(&sway, frame.casters.as_slice());

      for (it, is_in_view) in asks
        .in_view
        .iter()
        .map(|it| (it, true))
        .chain(asks.ready.iter().map(|it| (it, false)))
      {
        let Some(light) = lights.get_shadowed(it.key) else {
          continue;
        };

        self.ask(&LightShadowAsk {
          key: it.key,
          light,
          basis: &it.basis,
          eye: frame.camera.position,
          forward: asks.forward,
          is_in_view,
          is_driving: index == 0,
          is_cut: frame.is_cut,
          statics,
          sway: &sway,
          casters: frame.casters.as_slice(),
        });
      }
    }
  }
}
