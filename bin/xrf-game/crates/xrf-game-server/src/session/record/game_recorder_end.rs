/// End of a replay's recording: `tick`, after `loads` loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameRecorderEnd {
  pub(crate) tick: u64,
  pub(crate) loads: usize,
}
