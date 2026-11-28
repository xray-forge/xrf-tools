/// A member's place in its squad: its index among the members, the commander first, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSquadPlace {
  pub index: usize,
  pub count: usize,
}
