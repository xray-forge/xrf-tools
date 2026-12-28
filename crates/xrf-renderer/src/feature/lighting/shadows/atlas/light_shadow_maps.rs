use xrf_streaming::LoadWorkers;

use crate::feature::lighting::shadows::atlas::light_shadow_map::LightShadowMap;
use crate::feature::lighting::shadows::atlas::light_shadow_needs::LightShadowNeeds;

/// Depth atlases of the local lights' faces; a face has the same square in every one.
///
/// The static and translucent atlases are held once the scene holds casters for them, even with no light in reach.
/// Creating one when a light comes into reach would cost that frame over a millisecond.
pub(crate) struct LightShadowMaps {
  size: u32,
  pub atlas: LightShadowMap,
  /// Still casters of the faces something sways in, which their draws start from.
  pub statics: LightShadowMap,
  /// Drawable kinds' casters, kept apart because they take only a share of the light and an atlas holds depth alone.
  pub translucents: LightShadowMap,
}

impl LightShadowMaps {
  /// Returns the atlases, `size` texels a side, none of them made yet.
  pub(crate) fn new(size: u32) -> Self {
    Self {
      size,
      atlas: LightShadowMap::new("light shadow atlas"),
      statics: LightShadowMap::new("light shadow static atlas"),
      translucents: LightShadowMap::new("light shadow translucent atlas"),
    }
  }

  /// Creates the empty texel bound in place of a missing atlas.
  pub(crate) fn create_none(device: &wgpu::Device) -> wgpu::TextureView {
    LightShadowMap::create(device, "light shadow atlas none", 1)
  }

  /// Makes the atlases a scene with these `needs` will hold ahead on `workers`, each once.
  pub(crate) fn stage(&mut self, device: &wgpu::Device, workers: &LoadWorkers, needs: LightShadowNeeds) {
    self.atlas.stage(device, workers, self.size);

    if needs.is_swaying {
      self.statics.stage(device, workers, self.size);
    }

    if needs.is_casting {
      self.translucents.stage(device, workers, self.size);
    }
  }

  /// Holds the atlas the lights read, the static one when anything in the scene sways and the translucent one when it
  /// has a drawable kind to cast. One held stays, and one made ahead without need is dropped.
  pub(crate) fn hold(&mut self, device: &wgpu::Device, needs: LightShadowNeeds) {
    self.atlas.hold(device, self.size);

    for (map, is_needed) in [
      (&mut self.statics, needs.is_swaying),
      (&mut self.translucents, needs.is_casting),
    ] {
      if is_needed {
        map.hold(device, self.size);
      } else {
        map.unstage();
      }
    }
  }
}
