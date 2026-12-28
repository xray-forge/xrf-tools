use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::ShaderStruct;
use xrf_visual::{LightDescription, LightKind};

use crate::feature::lighting::lights::asks::light_in_view::LightInView;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::lighting::lamp::light_bulb::get_bulb_radius;
use crate::lighting::lamp::light_shadow_size::get_light_shadow_scale;
use crate::scene::texture::texture_cache::TextureCache;

/// Local light in view this frame, in view space, as `shaders/common/light_clusters.wgsl` declares it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(crate) struct LightRecord {
  /// Position, then `1 / L_R²`, where the falloff reaches zero at 95% of the range; zero for a directional light, which
  /// never falls off.
  pub position: Vec4,
  /// Colour, then the specular weight.
  pub color: Vec4,
  /// Direction, then `cos` of half the cone, or `LightRecord::NO_CONE`.
  pub axis: Vec4,
  /// Right vector, then the projection's scale, `cot` of half the widened cone.
  pub right: Vec4,
  /// Up vector, then the projector's texture slot, or `LightRecord::NO_PROJECTOR`.
  pub up: Vec4,
  /// Bounding sphere the light is binned by.
  pub sphere: Vec4,
  /// Near and far planes and face count, all zero when unshadowed, then the bulb's squared radius (`get_bulb_radius`).
  pub shadow: Vec4,
  /// Each face's square of the shadow atlas in texture coordinates, then its fade factor.
  pub faces: [Vec4; 6],
  /// `x` is the light a metre of air scatters where all of it reaches, as dense as its shafts
  /// (`LightShafts::find_density`); zero without shafts.
  ///
  /// `y` is the share of the light its translucent casters take, zero without any. The rest is unused.
  pub scatter: Vec4,
}

impl LightRecord {
  /// Projector slot of a spot without a projector.
  pub(crate) const NO_PROJECTOR: f32 = -1.0;

  /// Cone cosine of a light without a cone; every point passes its test.
  pub(crate) const NO_CONE: f32 = -2.0;

  /// Creates a light's view-space record, with its projector slot looked up in `projectors`.
  ///
  /// The shadow planes, faces and scattering stay unset until the frame fills them in.
  pub(crate) fn of(
    projectors: &[u32],
    light: &LightDescription,
    it: &LightInView,
    color: Vec3,
    specular: f32,
    range: f32,
    view: Mat4,
  ) -> Self {
    let (basis, bound): (&LightBasis, Vec4) = (&it.basis, it.bound);
    let is_spot: bool = matches!(light.kind, LightKind::Spot);
    let projector: f32 = light
      .projector
      .and_then(|projector| projectors.get(projector as usize))
      .filter(|slot| **slot != TextureCache::MISSING_SLOT)
      .map_or(Self::NO_PROJECTOR, |slot| *slot as f32);

    Self {
      position: view
        .transform_point3(basis.position)
        .extend(if range > 0.0 { 1.0 / (range * range) } else { 0.0 }),
      color: color.extend(specular),
      axis: view.transform_vector3(basis.direction).extend(if is_spot {
        (light.cone / 2.0).cos()
      } else {
        Self::NO_CONE
      }),
      right: view.transform_vector3(basis.right).extend(if is_spot {
        get_light_shadow_scale(light.cone)
      } else {
        0.0
      }),
      up: view
        .transform_vector3(basis.up)
        .extend(if is_spot { projector } else { Self::NO_PROJECTOR }),
      sphere: view.transform_point3(bound.truncate()).extend(bound.w),
      shadow: Vec4::new(0.0, 0.0, 0.0, get_bulb_radius(light).powi(2)),
      faces: [Vec4::ZERO; 6],
      scatter: Vec4::ZERO,
    }
  }
}
