use xrf_renderer_contract::LevelParts;

/// Work left for a level's scene: posted sectors, their pack bytes, acceleration structures not built yet, and posted
/// parts still being built on loader threads.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct LevelBacklog {
  pub sectors: u32,
  pub bytes: u64,
  pub structures: u32,
  pub staged: LevelParts,
}
