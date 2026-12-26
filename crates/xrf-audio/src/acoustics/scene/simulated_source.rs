/// Spatial sound given to the simulation, which the scene's walls may occlude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SimulatedSource {
  pub(crate) id: u64,
  /// Position in the game's space.
  pub(crate) position: [f32; 3],
}
