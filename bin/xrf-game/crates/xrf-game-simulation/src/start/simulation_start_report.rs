/// Result of a new game's start: the number of squads and members, and one line for each failure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimulationStartReport {
  pub squads: usize,
  pub members: usize,
  pub issues: Vec<String>,
}
