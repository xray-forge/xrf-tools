/// Audio panel request, applied as the console applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum DeveloperAudioRequest {
  /// Sets category `name`'s volume to `value`, from 0 to 1.
  Volume { name: String, value: f32 },
  /// Loops the named level track, or returns music to the level schedule for `None`.
  Track(Option<String>),
}
