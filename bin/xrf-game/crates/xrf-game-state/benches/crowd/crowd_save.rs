/// A crowd's game saved at a tick.
pub(crate) struct CrowdSave {
  pub(crate) tick: u64,
  pub(crate) body: Vec<u8>,
}
