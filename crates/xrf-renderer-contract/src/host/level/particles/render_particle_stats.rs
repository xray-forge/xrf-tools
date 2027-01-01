/// Counts of one step of a level's particles, drawn or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderParticleStats {
  /// Effects that are playing.
  pub effects: u32,
  /// Living particles of those effects.
  pub particles: u32,
  /// Systems the step moved, each counted once however many effects it plays together.
  pub simulated: u32,
}
