use crate::sound::sound_layer::SoundLayer;

/// Sound that a definition names: its layers, which play together, and what they share.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundDefinition {
  /// Layers, each with a name of its own but one, the sound's own, which comes first when there is one.
  pub layers: Vec<SoundLayer>,
  /// Distance in metres up to which creatures hear the sound, whatever its layers and recordings.
  pub noise_distance: f32,
  /// Largest change of the pitch at each play, up or down, as a part of the recording's own. Below one.
  pub pitch_variation: f32,
  /// Largest change of the volume at each play, up or down, as a part of the layer's own.
  pub volume_variation: f32,
}

impl SoundDefinition {
  /// Kind in the header of the definition.
  pub const KIND: &'static str = "sound";
}
