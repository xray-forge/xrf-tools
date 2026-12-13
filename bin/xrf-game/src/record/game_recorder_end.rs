/// Where a recording of a replay ends: at `tick` after `loads` loads, where its recording ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameRecorderEnd {
  pub tick: u64,
  pub loads: usize,
}
