/// Load of the mixer, as last reported by the audio thread.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AudioMixerLoad {
  /// Frames rendered since the mixer was created. This is the mixer's clock and runs on through a device loss.
  pub frames: u64,
  /// Render time of the last buffer divided by its playing time; 1 means it took as long as it lasts.
  pub load: f32,
  /// Highest load since the previous read.
  pub peak_load: f32,
  /// Buffers that took longer to render than to play, since the mixer was created.
  pub overruns: u64,
  /// Voices the mixer held after the last buffer.
  pub voices: u32,
}
