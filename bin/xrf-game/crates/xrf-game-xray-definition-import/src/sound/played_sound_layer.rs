/// Layer of a sound that a section plays: recordings of which each play takes one.
pub(crate) struct PlayedSoundLayer<'a> {
  /// Recordings as the section names them, at least one.
  pub(crate) files: Vec<&'a str>,
  /// Factor of the section on the volume of the recordings.
  pub(crate) volume: f32,
}
