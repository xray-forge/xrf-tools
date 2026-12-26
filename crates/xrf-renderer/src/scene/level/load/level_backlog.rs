/// Work left for a level's scene: posted sectors, their pack bytes, and acceleration structures not built yet.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct LevelBacklog {
  pub sectors: u32,
  pub bytes: u64,
  pub structures: u32,
}
