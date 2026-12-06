/// New game start result: squad and member counts, and one line per failure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimulationStartReport {
  pub squads: usize,
  pub members: usize,
  pub issues: Vec<String>,
}
