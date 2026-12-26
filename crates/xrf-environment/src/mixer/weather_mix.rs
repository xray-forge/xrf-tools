use crate::weather::WeatherDescriptor;

/// A cycle mixed at one time of day, `CEnvDescriptorMixer` after `lerp`.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherMix {
  /// Seconds since midnight.
  pub time: f32,
  /// Times of day of the two keyframes mixed, in seconds.
  pub between: [f32; 2],
  /// Position between the two keyframes, from 0 at the first to 1 at the second.
  pub weight: f32,
  /// Number of the level's modifiers that reach the view.
  pub modifiers: u32,
  pub sky_color: [f32; 3],
  /// Radians.
  pub sky_rotation: f32,
  pub clouds_color: [f32; 4],
  /// Radians.
  pub clouds_rotation: f32,
  pub far_plane: f32,
  pub fog_color: [f32; 3],
  pub fog_density: f32,
  pub fog_distance: f32,
  pub fog_near: f32,
  pub fog_far: f32,
  pub hemi_color: [f32; 4],
  pub sun_color: [f32; 3],
  pub ambient_color: [f32; 3],
  /// The direction sunlight travels in engine space, at unit length.
  pub sun_direction: [f32; 3],
  pub water_intensity: f32,
  /// `sun_shafts_intensity`: density of the light shafts through the sun's shadow.
  pub sun_shafts_intensity: f32,
  pub rain_density: f32,
  pub rain_color: [f32; 3],
  /// Metres a second.
  pub wind_speed: f32,
  /// Radians.
  pub wind_direction: f32,
  pub tree_amplitude: f32,
  pub tree_speed: f32,
  pub tree_rotation: f32,
  pub tree_wave: [f32; 3],
  /// The collection bolts come from: the first keyframe's before halfway, the second's from there on.
  pub thunderbolt_collection: Option<String>,
  /// Seconds.
  pub thunderbolt_period: f32,
  /// Seconds.
  pub thunderbolt_duration: f32,
}

impl WeatherMix {
  /// Returns the mix as one keyframe, a start for one set by hand. The textures and other values that are not mixed
  /// come from `heavier`, the keyframe of the greater weight.
  pub fn to_descriptor(&self, heavier: &WeatherDescriptor) -> WeatherDescriptor {
    WeatherDescriptor {
      ambient_color: self.ambient_color,
      clouds_color: self.clouds_color,
      clouds_rotation: self.clouds_rotation,
      far_plane: self.far_plane,
      fog_color: self.fog_color,
      fog_density: self.fog_density,
      fog_distance: self.fog_distance,
      hemi_color: self.hemi_color,
      rain_color: self.rain_color,
      rain_density: self.rain_density,
      sky_color: self.sky_color,
      sky_rotation: self.sky_rotation,
      sun_color: self.sun_color,
      sun_direction: Some(self.sun_direction),
      thunderbolt_collection: self.thunderbolt_collection.clone(),
      thunderbolt_duration: self.thunderbolt_duration,
      thunderbolt_period: self.thunderbolt_period,
      time: self.time.round() as u32 % crate::weather::WeatherTime::DAY,
      tree_amplitude: self.tree_amplitude,
      tree_rotation: self.tree_rotation,
      tree_speed: self.tree_speed,
      tree_wave: self.tree_wave,
      water_intensity: self.water_intensity,
      sun_shafts_intensity: self.sun_shafts_intensity,
      wind_direction: self.wind_direction,
      wind_speed: self.wind_speed,
      ..heavier.clone()
    }
  }
}
