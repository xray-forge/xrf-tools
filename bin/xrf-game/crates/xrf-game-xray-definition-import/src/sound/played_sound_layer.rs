/// Layer of a sound that a section plays: recordings of which each play takes one.
pub(crate) struct PlayedSoundLayer<'a> {
  /// Recordings as the section names them, at least one.
  pub(crate) files: Vec<&'a str>,
  /// Factor of the section on the volume of the recordings.
  pub(crate) volume: f32,
  /// Whether X-Ray plays the layer by a type of its own in place of the recordings'. Only the ambient type, which a
  /// recording alone has, passes through walls (`CSoundRender_Emitter::update_culling`).
  pub(crate) is_typed: bool,
}
