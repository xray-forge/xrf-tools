use xrf_math::glam::Vec3;

/// Distance fog of a weather keyframe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderFog {
  /// Fog colour (`fog_color`).
  pub color: Vec3,
  /// `fog_density`: a higher value starts the fog nearer to the camera, as a share of `distance`.
  pub density: f32,
  /// `fog_distance`: distance at which the fog is total, in metres.
  pub distance: f32,
  /// `far_plane`: distance at which the engine stops drawing, in metres.
  pub far_plane: f32,
  /// Whether the fog fades particles and the distortion of surfaces, by the square of the light it lets through.
  pub is_fading_particles: bool,
}

impl RenderFog {
  /// Returns the distance past which only the sky shows: total fog or the far plane, whichever is nearer, at least one
  /// metre.
  pub fn get_total_distance(&self) -> f32 {
    (0.99 * self.distance).min(self.far_plane).max(1.0)
  }

  /// Returns `fog_params.x` and `.w`, from which fog is `saturate(distance * w + x)`.
  ///
  /// Both follow the near and far distances of `CEnvDescriptorMixer::lerp`.
  pub fn get_params(&self) -> (f32, f32) {
    let near: f32 = (1.0 - self.density) * 0.85 * self.distance;
    let far: f32 = 0.99 * self.distance;
    let range: f32 = 1.0 / (far - near).max(f32::EPSILON);

    (-near * range, range)
  }
}
