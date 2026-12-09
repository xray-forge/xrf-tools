/// A copy that lost its engine identity to another: the identity, and the copy's position in the project.
pub(crate) struct XrayArchiveLoser {
  pub(crate) logical_path: String,
  pub(crate) position: u32,
}
