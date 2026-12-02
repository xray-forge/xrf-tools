/// Member place in its squad: index (commander first) and member count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameSquadPlace {
  pub index: usize,
  pub count: usize,
}
