/// What a level's scene still has to take in or make of what it was given: the sectors posted it has not taken in and
/// their pack bytes, and the acceleration structures of its static scene not built yet.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct LevelBacklog {
  pub sectors: u32,
  pub bytes: u64,
  pub structures: u32,
}
