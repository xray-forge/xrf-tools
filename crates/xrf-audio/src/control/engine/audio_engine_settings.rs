/// Sizes of an audio engine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AudioEngineSettings {
  /// Voices that can play at once, preallocated as the mixer's pool.
  pub voices_count: usize,
  /// Voices the World and Ambience buses may hold together, at most the pool. The rest is kept for Music and Previews,
  /// so a full scene never refuses a track or a preview.
  pub world_voices_count: usize,
  /// Commands the control side can send before the audio thread takes them.
  pub commands_count: usize,
}

impl Default for AudioEngineSettings {
  /// Returns 1024 voices for the world and ambience, the console maximum of Extended's targets, and 32 kept for music
  /// and previews.
  fn default() -> Self {
    Self {
      voices_count: 1056,
      world_voices_count: 1024,
      commands_count: 4096,
    }
  }
}
