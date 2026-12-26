/// Squad section to create at a new game's start, and the smart terrain it is created at and assigned to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartSquad {
  pub squad: String,
  pub smart: String,
}
