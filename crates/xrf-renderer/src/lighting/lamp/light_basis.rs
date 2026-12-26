use xrf_math::EPS;
use xrf_math::glam::{Vec3, Vec4};
use xrf_visual::{LightDescription, LightKind};

/// Cosine to the world's up from which `compute_xf_spot` builds a spot's axes on the world's forward instead.
const PARALLEL: f32 = 0.99;

/// `ps_r2_slight_fade`: factor on the screen area of a shadowed light before it fades (`xrRender_console.cpp`).
const SHADOWED_FADE: f32 = 0.5;

/// Position and axes of a light: the `compute_xf_spot` basis for a spot, and `-z` forward for a point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightBasis {
  pub position: Vec3,
  pub direction: Vec3,
  pub right: Vec3,
  pub up: Vec3,
}

impl LightBasis {
  /// Creates the basis from the light's direction and right, made perpendicular, or from the world's up without a
  /// right.
  ///
  /// The renderer's space is mirrored, so the engine's cross products change sign.
  pub(crate) fn of(light: &LightDescription) -> Self {
    let position: Vec3 = Vec3::from(&light.position);

    if !matches!(light.kind, LightKind::Spot) {
      return Self {
        position,
        direction: Vec3::NEG_Z,
        right: Vec3::X,
        up: Vec3::Y,
      };
    }

    let direction: Vec3 = Vec3::from(&light.direction).normalize_or(Vec3::NEG_Z);
    let given: Vec3 = Vec3::from(&light.right);
    let (right, up): (Vec3, Vec3) = if given.length_squared() > EPS {
      let up: Vec3 = -direction.cross(given.normalize()).normalize_or(Vec3::Y);

      (-up.cross(direction).normalize_or(Vec3::X), up)
    } else {
      // The engine's world forward `+z` is the renderer's `-z`.
      let world_up: Vec3 = if Vec3::Y.dot(direction).abs() > PARALLEL {
        Vec3::NEG_Z
      } else {
        Vec3::Y
      };
      let right: Vec3 = -world_up.cross(direction).normalize_or(Vec3::X);

      (right, -direction.cross(right).normalize_or(Vec3::Y))
    };

    Self {
      position,
      direction,
      right,
      up,
    }
  }

  /// Returns the smallest sphere around the light's reach, range jitter included, by which it is culled and binned.
  ///
  /// For a point it is the range. For a narrow spot it goes through the apex and the rim, and for a wide one through
  /// the rim alone.
  pub(crate) fn get_bound(&self, light: &LightDescription) -> Vec4 {
    let reach: f32 = light.range + light.range_jitter;

    if !matches!(light.kind, LightKind::Spot) || light.cone >= std::f32::consts::PI {
      return self.position.extend(reach);
    }

    let half: f32 = light.cone / 2.0;
    let is_narrow: bool = half <= std::f32::consts::FRAC_PI_4;
    // Both cases agree at a cone of a quarter turn, where centre and radius are `reach / sqrt(2)`.
    let along: f32 = if is_narrow {
      reach / (2.0 * half.cos())
    } else {
      reach * half.cos()
    };
    let radius: f32 = if is_narrow { along } else { reach * half.sin() };

    (self.position + self.direction * along).extend(radius)
  }

  /// Returns the sphere of `light::spatial_move`, by which the engine fades a shadowed light and sizes its maps.
  ///
  /// For a point it is the range. For a spot it extends past the cone and is larger than the light's reach.
  pub(crate) fn get_spatial_sphere(&self, light: &LightDescription) -> Vec4 {
    if !matches!(light.kind, LightKind::Spot) {
      return self.position.extend(light.range);
    }

    let half: f32 = light.cone / 2.0;
    let is_wide: bool = light.cone >= std::f32::consts::FRAC_PI_2;
    let radius: f32 = if is_wide {
      light.range * half.tan()
    } else {
      light.range / (2.0 * half.cos() * half.cos())
    };
    let along: f32 = if is_wide { light.range } else { radius };

    (self.position + self.direction * along).extend(radius)
  }

  /// Returns the sphere of `light::spatial_move` for an `OMNIPART`, one face of a shadowed point: its radius, and its
  /// distance along the face, are the range over the square root of two.
  pub(crate) fn get_face_sphere(&self, light: &LightDescription, direction: Vec3) -> Vec4 {
    let radius: f32 = light.range * std::f32::consts::FRAC_1_SQRT_2;

    (self.position + direction * radius).extend(radius)
  }

  /// `light::get_LOD`: returns the fade of a shadowed light by the screen share of its sphere, from zero (gone) to one,
  /// between the `start` and `end` thresholds of the progressive meshes.
  pub(crate) fn get_light_lod(sphere: Vec4, eye: Vec3, start: f32, end: f32) -> f32 {
    // `EPS` avoids a division by zero when the camera is at the centre of the sphere.
    let area: f32 = SHADOWED_FADE * sphere.w / (eye.distance_squared(sphere.truncate()) + EPS);

    if start > end {
      ((area - end) / (start - end)).clamp(0.0, 1.0).sqrt()
    } else {
      1.0
    }
  }

  /// Returns `(mean + luminance) / 2`, by which `compute_xf_spot` enlarges the maps of brighter lights.
  pub(crate) fn get_light_intensity(color: Vec3) -> f32 {
    f32::midpoint(color.element_sum() / 3.0, color.dot(Vec3::new(0.2125, 0.7154, 0.0721)))
  }
}
