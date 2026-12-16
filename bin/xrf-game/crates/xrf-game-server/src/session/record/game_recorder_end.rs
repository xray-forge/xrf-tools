/// Where a recording of a replay ends: at `tick` after `loads` loads, where its recording ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameRecorderEnd {
  pub(crate) tick: u64,
  pub(crate) loads: usize,
}
