/// Acoustics parameters of a spatial voice as of the control side's last tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceSpatialParameters {
  /// Unit vector from the listener to the sound in Steam Audio's listener space: `x` right, `y` up, `-z` ahead.
  pub(crate) direction: [f32; 3],
  /// Gain of the distance curve, from 0 to 1.
  pub(crate) attenuation: f32,
  /// Share the air lets through in each band, from 0 to 1.
  pub(crate) air_absorption: [f32; 3],
  /// Share of the sound that reaches the listener unobstructed, from 0 (wholly behind walls) to 1.
  pub(crate) occlusion: f32,
  /// Share the walls in the way let through in each band, from 0 to 1.
  pub(crate) transmission: [f32; 3],
  /// Gain of the send to the listener's reverb, from 0.
  pub(crate) reverb_send: f32,
  /// Whether the voice is rendered through the HRTF rather than panned.
  pub(crate) is_binaural: bool,
}

impl Default for VoiceSpatialParameters {
  /// Returns a sound straight ahead at full volume, unobstructed and without reverb.
  fn default() -> Self {
    Self {
      direction: [0.0, 0.0, -1.0],
      attenuation: 1.0,
      air_absorption: [1.0; 3],
      occlusion: 1.0,
      transmission: [1.0; 3],
      reverb_send: 0.0,
      is_binaural: true,
    }
  }
}
