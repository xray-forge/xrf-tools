/// Audio panel request, applied as the console applies it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DevtoolsAudioRequest {
  /// Sets the setting at dotted `path` to `value`, as the console line writes both.
  Setting { path: String, value: String },
  /// Loops the named level track, or returns music to the level schedule for `None`.
  Track(Option<String>),
}
