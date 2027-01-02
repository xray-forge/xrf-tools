use xrf_renderer_contract::RenderContentKind;

/// Work left for a level's scene: posted updates not applied yet, posted sectors, their pack bytes, acceleration
/// structures not built yet, and posted content still being built on loader threads.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SceneBacklog {
  pub updates: u32,
  pub sectors: u32,
  pub bytes: u64,
  pub structures: u32,
  pub staged: Vec<RenderContentKind>,
}
