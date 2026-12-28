/// Playback mode of an animation, the engine animators' `bLoop` and `m_bCyclic`. Each format applies it to its own
/// time, as `AnmFile::get_played_time` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationPlayback {
  /// Played once, as a non-cyclic camera or post-process effect.
  Once,
  /// Repeated, as a torrid zone's motion or a cyclic effect.
  Looped,
}
