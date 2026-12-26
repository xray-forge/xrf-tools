/// Level within reach of the player (`GameLevelDistances`), with the path to its changer in metres.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameLevelDistance {
  pub(crate) name: String,
  pub(crate) distance: f32,
}
