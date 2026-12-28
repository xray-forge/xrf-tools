use serde::Serialize;
use xray_sound::SoundEnvironment;

/// One reverb preset.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSoundEnvironment {
  /// Name that a level's sound environments refer to the preset by.
  pub name: String,
  pub version: u32,
  /// Decay time of the reverb, in seconds.
  pub decay_time: f32,
  /// Room effect level at low and at high frequencies, in hundredths of a decibel.
  pub room: f32,
  pub room_hf: f32,
  /// Apparent size of the space, in metres.
  pub environment_size: f32,
  /// EAX preset it was made from, stored only since version 4.
  pub environment: Option<u32>,
}

impl ArchiveSoundEnvironment {
  /// Describes every preset of a library, in file order, by which a level refers to them.
  pub fn of_all(environments: &[SoundEnvironment]) -> Vec<Self> {
    environments.iter().map(Self::of).collect()
  }

  /// Describes one preset.
  fn of(environment: &SoundEnvironment) -> Self {
    Self {
      name: environment.name.clone(),
      version: environment.get_version(),
      decay_time: environment.decay_time,
      room: environment.room,
      room_hf: environment.room_hf,
      environment_size: environment.environment_size,
      environment: environment.environment.map(u32::from),
    }
  }
}
