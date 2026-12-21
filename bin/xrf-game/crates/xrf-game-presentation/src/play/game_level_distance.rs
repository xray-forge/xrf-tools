/// A level in reach of the player (`GameLevelDistances`): its graph name and the path in meters to its changer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameLevelDistance {
  pub(crate) name: String,
  pub(crate) distance: f32,
}
